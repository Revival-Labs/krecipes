// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::backup::Backup;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    verify_connection, AttachmentStore, BackupBarrier, PersistenceError, SqliteUnitOfWorkFactory,
    SCHEMA_VERSION,
};

pub const BACKUP_FORMAT_VERSION: u32 = 1;
pub const ACTIVE_POINTER_FORMAT_VERSION: u32 = 1;
const MAX_MANIFEST_BYTES: u64 = 16 * 1024 * 1024;
const MAX_CHECKSUMS_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ATTACHMENT_COUNT: usize = 100_000;
const MAX_ATTACHMENT_BYTES: u64 = 100 * 1024 * 1024;
const IO_BUFFER_BYTES: usize = 64 * 1024;

/// Errors are intentionally content- and path-neutral. Callers may display the
/// fixed message without exposing recipe text, attachment names or local paths.
#[derive(Debug)]
pub enum BackupError {
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
    Json(serde_json::Error),
    Persistence(PersistenceError),
    Invalid(&'static str),
    Integrity(&'static str),
    NoActiveGeneration,
    NoPreviousGeneration,
}

impl fmt::Display for BackupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Io(_) => "backup filesystem operation failed",
            Self::Sqlite(_) => "SQLite backup or verification failed",
            Self::Json(_) => "backup metadata is invalid",
            Self::Persistence(_) => "persistence policy rejected the operation",
            Self::Invalid(message) => message,
            Self::Integrity(message) => message,
            Self::NoActiveGeneration => "no active profile generation is initialized",
            Self::NoPreviousGeneration => "no verified previous profile generation is available",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for BackupError {}

impl From<std::io::Error> for BackupError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<rusqlite::Error> for BackupError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<serde_json::Error> for BackupError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl From<PersistenceError> for BackupError {
    fn from(value: PersistenceError) -> Self {
        Self::Persistence(value)
    }
}

/// Hash and size of one regular file in a backup generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupFileRecord {
    pub byte_length: u64,
    pub sha256: String,
}

/// One database-referenced immutable attachment in a backup generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupAttachmentRecord {
    pub sha256: String,
    pub byte_length: u64,
    pub media_type: String,
}

/// Versioned, path-free backup metadata. User content and absolute paths are not
/// represented in this structure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupManifest {
    pub format_version: u32,
    pub application_version: String,
    pub schema_version: u32,
    pub generation_id: String,
    pub created_at_unix_seconds: u64,
    pub database: BackupFileRecord,
    pub attachments: Vec<BackupAttachmentRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupSummary {
    pub manifest: BackupManifest,
    pub total_bytes: u64,
    pub location: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePreview {
    pub manifest: BackupManifest,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveGeneration {
    pub sequence: u64,
    pub generation_id: String,
    pub location: PathBuf,
}

/// A point at which tests can inject deterministic failures. It is not a
/// production configuration surface; normal APIs always use the no-op hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackupStage {
    SnapshotComplete,
    AttachmentsComplete,
    MetadataComplete,
    BeforePublish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RestoreStage {
    GenerationVerified,
    ProtectiveBackupComplete,
    BeforePointerPublish,
}

/// Creates and validates A1 generation-directory backups.
pub struct BackupManager<'a> {
    barrier: &'a BackupBarrier,
    attachments: &'a AttachmentStore,
}

impl<'a> BackupManager<'a> {
    pub fn new(barrier: &'a BackupBarrier, attachments: &'a AttachmentStore) -> Self {
        Self {
            barrier,
            attachments,
        }
    }

    /// Create a journal-aware snapshot and atomically publish a complete A1
    /// generation below an existing destination directory on the same filesystem.
    pub fn create_backup(
        &self,
        source: &Connection,
        destination_parent: &Path,
    ) -> Result<BackupSummary, BackupError> {
        self.require_shared_barrier()?;
        let _exclusive = self.barrier.write_guard()?;
        self.create_backup_unlocked(source, destination_parent, |_| Ok(()))
    }

    /// Snapshot the database owned by the unit-of-work factory. The shared
    /// barrier is acquired before the connection mutex, so all in-process
    /// transactions and attachment mutations have completed at the boundary.
    pub fn create_backup_from_unit_of_work(
        &self,
        unit_of_work: &SqliteUnitOfWorkFactory,
        destination_parent: &Path,
    ) -> Result<BackupSummary, BackupError> {
        self.require_shared_barrier()?;
        self.require_shared_barrier_instance(unit_of_work.backup_barrier())?;
        let _exclusive = self.barrier.write_guard()?;
        let connection = unit_of_work.connection_guard_unlocked()?;
        self.create_backup_unlocked(&connection, destination_parent, |_| Ok(()))
    }

    /// Validate a completed backup without modifying its files or the active profile.
    pub fn preview_restore(&self, backup_directory: &Path) -> Result<RestorePreview, BackupError> {
        verify_backup_directory(backup_directory)
    }

    /// Restore a verified backup into a new, independent directory. This does not
    /// alter an active-generation pointer or delete any existing directory.
    pub fn restore_to_copy(
        &self,
        backup_directory: &Path,
        destination_parent: &Path,
    ) -> Result<BackupSummary, BackupError> {
        self.require_shared_barrier()?;
        let _exclusive = self.barrier.write_guard()?;
        let preview = verify_backup_directory(backup_directory)?;
        let (location, manifest) = materialize_generation(
            backup_directory,
            &preview,
            destination_parent,
            "krecipes-restore",
        )?;
        let total_bytes = manifest_total_bytes(&manifest)?;
        Ok(BackupSummary {
            manifest,
            total_bytes,
            location,
        })
    }

    fn require_shared_barrier_instance(&self, other: BackupBarrier) -> Result<(), BackupError> {
        if !self.barrier.is_same_instance(&other) {
            return Err(BackupError::Invalid(
                "backup manager and unit of work must share one profile barrier",
            ));
        }
        Ok(())
    }

    fn require_shared_barrier(&self) -> Result<(), BackupError> {
        if !self
            .barrier
            .is_same_instance(&self.attachments.backup_barrier())
        {
            return Err(BackupError::Invalid(
                "backup manager and attachment store must share one profile barrier",
            ));
        }
        Ok(())
    }

    fn create_backup_unlocked<F>(
        &self,
        source: &Connection,
        destination_parent: &Path,
        mut hook: F,
    ) -> Result<BackupSummary, BackupError>
    where
        F: FnMut(BackupStage) -> Result<(), BackupError>,
    {
        verify_connection(source)?;
        ensure_existing_directory(destination_parent)?;
        ensure_real_directory(self.attachments.root())?;

        let generation_id = random_id()?;
        let now = unix_time_seconds()?;
        let staging_name = format!(".krecipes-backup-stage-{generation_id}");
        let staging = destination_parent.join(&staging_name);
        create_private_directory(&staging)?;
        let mut staging_owned = true;

        let result = (|| {
            let database_path = staging.join("database.sqlite");
            create_empty_private_file(&database_path)?;
            {
                let mut destination = Connection::open(&database_path)?;
                let backup = Backup::new(source, &mut destination)?;
                backup.run_to_completion(128, Duration::from_millis(100), None)?;
                drop(backup);
                let mode: String =
                    destination.query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))?;
                if !mode.eq_ignore_ascii_case("delete") {
                    return Err(BackupError::Integrity(
                        "backup snapshot journal mode could not be finalized",
                    ));
                }
            }
            sync_file(&database_path)?;
            verify_database(&database_path)?;
            let (database_length, database_sha) = hash_file(&database_path)?;
            hook(BackupStage::SnapshotComplete)?;

            let snapshot =
                Connection::open_with_flags(&database_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            let attachments = referenced_attachments(&snapshot)?;
            if attachments.len() > MAX_ATTACHMENT_COUNT {
                return Err(BackupError::Invalid("backup contains too many attachments"));
            }
            let attachment_directory = staging.join("attachments");
            create_private_directory(&attachment_directory)?;
            let mut manifest_attachments = Vec::with_capacity(attachments.len());
            for attachment in attachments {
                let digest = parse_sha256(&attachment.sha256)?;
                let source_path = attachment_path(self.attachments.root(), &digest);
                let source_shard = source_path
                    .parent()
                    .ok_or(BackupError::Invalid("attachment shard path is invalid"))?;
                ensure_real_directory(source_shard)?;
                let destination_path = attachment_directory.join(&attachment.sha256);
                copy_verified_file(
                    &source_path,
                    &destination_path,
                    attachment.byte_length,
                    &attachment.sha256,
                    true,
                    Some(MAX_ATTACHMENT_BYTES),
                )?;
                manifest_attachments.push(attachment);
            }
            drop(snapshot);
            hook(BackupStage::AttachmentsComplete)?;

            let manifest = BackupManifest {
                format_version: BACKUP_FORMAT_VERSION,
                application_version: env!("CARGO_PKG_VERSION").to_owned(),
                schema_version: SCHEMA_VERSION,
                generation_id: generation_id.clone(),
                created_at_unix_seconds: now,
                database: BackupFileRecord {
                    byte_length: database_length,
                    sha256: database_sha,
                },
                attachments: manifest_attachments,
            };
            set_file_read_only(&database_path)?;
            write_manifest_and_checksums(&staging, &manifest)?;
            sync_directory(&attachment_directory)?;
            sync_directory(&staging)?;
            let verified = verify_backup_directory(&staging)?;
            hook(BackupStage::MetadataComplete)?;
            hook(BackupStage::BeforePublish)?;

            let final_name = format!("krecipes-backup-{now}-{generation_id}");
            let final_path = destination_parent.join(final_name);
            ensure_new_destination(&final_path)?;
            fs::rename(&staging, &final_path)?;
            staging_owned = false;
            sync_directory(destination_parent)?;
            Ok(BackupSummary {
                manifest: verified.manifest,
                total_bytes: verified.total_bytes,
                location: final_path,
            })
        })();

        if staging_owned {
            cleanup_owned_directory(&staging, destination_parent)?;
        }
        result
    }
}

fn verify_backup_directory(directory: &Path) -> Result<RestorePreview, BackupError> {
    ensure_real_directory(directory)?;
    let manifest_path = directory.join("manifest.json");
    ensure_regular_file(&manifest_path)?;
    let manifest_length = fs::metadata(&manifest_path)?.len();
    if manifest_length == 0 || manifest_length > MAX_MANIFEST_BYTES {
        return Err(BackupError::Invalid(
            "backup manifest size is outside the permitted range",
        ));
    }
    let manifest_bytes = fs::read(&manifest_path)?;
    let manifest: BackupManifest = serde_json::from_slice(&manifest_bytes)?;
    validate_manifest(&manifest)?;

    let database_path = directory.join("database.sqlite");
    verify_file_record(&database_path, &manifest.database, None)?;
    verify_database(&database_path)?;

    let referenced = {
        let snapshot =
            Connection::open_with_flags(&database_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        referenced_attachments(&snapshot)?
    };
    if referenced != manifest.attachments {
        return Err(BackupError::Integrity(
            "backup attachment inventory does not match the database snapshot",
        ));
    }

    let attachment_directory = directory.join("attachments");
    ensure_real_directory(&attachment_directory)?;
    let expected_attachment_names: BTreeSet<String> = manifest
        .attachments
        .iter()
        .map(|attachment| attachment.sha256.clone())
        .collect();
    let mut actual_attachment_names = BTreeSet::new();
    for entry in fs::read_dir(&attachment_directory)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| BackupError::Invalid("backup contains a non-UTF-8 file name"))?;
        ensure_regular_file(&entry.path())?;
        actual_attachment_names.insert(name);
    }
    if actual_attachment_names != expected_attachment_names {
        return Err(BackupError::Integrity(
            "backup attachment directory has missing or unexpected entries",
        ));
    }
    for attachment in &manifest.attachments {
        let path = attachment_directory.join(&attachment.sha256);
        verify_file_record(
            &path,
            &BackupFileRecord {
                byte_length: attachment.byte_length,
                sha256: attachment.sha256.clone(),
            },
            Some(MAX_ATTACHMENT_BYTES),
        )?;
    }

    let expected_root_entries: BTreeSet<&str> = [
        "manifest.json",
        "database.sqlite",
        "attachments",
        "checksums.sha256",
    ]
    .into_iter()
    .collect();
    let mut actual_root_entries = BTreeSet::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| BackupError::Invalid("backup contains a non-UTF-8 entry"))?;
        let metadata = fs::symlink_metadata(entry.path())?;
        if metadata.file_type().is_symlink() {
            return Err(BackupError::Integrity("backup contains a symbolic link"));
        }
        if name == "attachments" {
            if !metadata.is_dir() {
                return Err(BackupError::Integrity(
                    "backup attachment entry is not a directory",
                ));
            }
        } else if !metadata.is_file() {
            return Err(BackupError::Integrity(
                "backup contains a non-regular entry",
            ));
        }
        actual_root_entries.insert(name);
    }
    let expected_root_entries: BTreeSet<String> = expected_root_entries
        .into_iter()
        .map(str::to_owned)
        .collect();
    if actual_root_entries != expected_root_entries {
        return Err(BackupError::Integrity(
            "backup generation has missing or unexpected entries",
        ));
    }

    verify_checksum_list(directory, &manifest)?;
    let total_bytes = manifest_total_bytes(&manifest)?;
    Ok(RestorePreview {
        manifest,
        total_bytes,
    })
}

fn validate_manifest(manifest: &BackupManifest) -> Result<(), BackupError> {
    if manifest.format_version != BACKUP_FORMAT_VERSION {
        return Err(BackupError::Invalid("unsupported backup format version"));
    }
    if manifest.schema_version != SCHEMA_VERSION {
        return Err(BackupError::Invalid(
            "backup database schema is not supported by this application",
        ));
    }
    if !is_hex_id(&manifest.generation_id) || manifest.application_version.trim().is_empty() {
        return Err(BackupError::Invalid("backup metadata fields are invalid"));
    }
    if manifest.database.byte_length == 0
        || manifest.database.byte_length > i64::MAX as u64
        || !is_sha256(&manifest.database.sha256)
    {
        return Err(BackupError::Invalid("backup database metadata is invalid"));
    }
    if manifest.attachments.len() > MAX_ATTACHMENT_COUNT {
        return Err(BackupError::Invalid("backup contains too many attachments"));
    }
    let mut previous: Option<&str> = None;
    for attachment in &manifest.attachments {
        if !is_sha256(&attachment.sha256)
            || attachment.byte_length > MAX_ATTACHMENT_BYTES
            || !valid_media_type(&attachment.media_type)
        {
            return Err(BackupError::Invalid(
                "backup attachment metadata is invalid",
            ));
        }
        if previous.is_some_and(|value| value >= attachment.sha256.as_str()) {
            return Err(BackupError::Invalid(
                "backup attachment inventory is not uniquely sorted",
            ));
        }
        previous = Some(&attachment.sha256);
    }
    Ok(())
}

fn verify_checksum_list(directory: &Path, manifest: &BackupManifest) -> Result<(), BackupError> {
    let checksum_path = directory.join("checksums.sha256");
    ensure_regular_file(&checksum_path)?;
    let checksum_length = fs::metadata(&checksum_path)?.len();
    if checksum_length > MAX_CHECKSUMS_BYTES {
        return Err(BackupError::Invalid("backup checksum list is too large"));
    }
    let content = fs::read_to_string(checksum_path)?;
    let mut actual = BTreeMap::new();
    for line in content.lines() {
        let (digest, name) = line
            .split_once("  ")
            .ok_or(BackupError::Invalid("backup checksum list is malformed"))?;
        if !is_sha256(digest)
            || name.is_empty()
            || actual.insert(name.to_owned(), digest.to_owned()).is_some()
        {
            return Err(BackupError::Invalid(
                "backup checksum list contains invalid or duplicate entries",
            ));
        }
    }

    let mut expected = BTreeMap::new();
    for relative in backup_payload_paths(manifest) {
        let path = directory.join(&relative);
        let (length, digest) = hash_file(&path)?;
        let expected_length = if relative == "manifest.json" {
            fs::metadata(path)?.len()
        } else if relative == "database.sqlite" {
            manifest.database.byte_length
        } else {
            let name = relative
                .strip_prefix("attachments/")
                .ok_or(BackupError::Invalid("backup path is invalid"))?;
            manifest
                .attachments
                .iter()
                .find(|attachment| attachment.sha256 == name)
                .map(|attachment| attachment.byte_length)
                .ok_or(BackupError::Invalid(
                    "backup attachment path is not in the manifest",
                ))?
        };
        if length != expected_length {
            return Err(BackupError::Integrity(
                "backup payload length does not match its manifest",
            ));
        }
        expected.insert(relative, digest);
    }
    if actual != expected {
        return Err(BackupError::Integrity(
            "backup checksum list does not match its payload files",
        ));
    }
    Ok(())
}

fn backup_payload_paths(manifest: &BackupManifest) -> Vec<String> {
    let mut paths = vec!["manifest.json".to_owned(), "database.sqlite".to_owned()];
    paths.extend(
        manifest
            .attachments
            .iter()
            .map(|attachment| format!("attachments/{}", attachment.sha256)),
    );
    paths.sort();
    paths
}

fn referenced_attachments(
    connection: &Connection,
) -> Result<Vec<BackupAttachmentRecord>, BackupError> {
    let mut statement = connection.prepare(
        "SELECT a.sha256, a.byte_length, a.media_type \
         FROM attachments AS a \
         WHERE EXISTS ( \
             SELECT 1 FROM recipe_attachments AS ra \
             WHERE ra.attachment_sha256 = a.sha256 \
         ) \
         ORDER BY a.sha256",
    )?;
    let rows = statement.query_map([], |row| {
        let digest: Vec<u8> = row.get(0)?;
        let length: i64 = row.get(1)?;
        let media_type: String = row.get(2)?;
        Ok((digest, length, media_type))
    })?;
    let mut attachments = Vec::new();
    for row in rows {
        let (digest, length, media_type) = row?;
        if digest.len() != 32 || length < 0 {
            return Err(BackupError::Integrity(
                "database attachment metadata is invalid",
            ));
        }
        let mut digest_array = [0_u8; 32];
        digest_array.copy_from_slice(&digest);
        attachments.push(BackupAttachmentRecord {
            sha256: hex_encode(&digest_array),
            byte_length: length as u64,
            media_type,
        });
    }
    Ok(attachments)
}

fn verify_database(path: &Path) -> Result<(), BackupError> {
    ensure_regular_file(path)?;
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let integrity: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if !integrity.eq_ignore_ascii_case("ok") {
        return Err(BackupError::Integrity(
            "SQLite integrity_check did not pass",
        ));
    }
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    // Managed profile generations may contain a schema from an earlier
    // supported application release; the Unit of Work applies pending migrations.
    if version <= 0 || version > i64::from(SCHEMA_VERSION) {
        return Err(BackupError::Invalid(
            "database schema is not supported by this application",
        ));
    }
    let mut statement = connection.prepare("PRAGMA foreign_key_check")?;
    let mut rows = statement.query([])?;
    if rows.next()?.is_some() {
        return Err(BackupError::Integrity(
            "SQLite foreign_key_check did not pass",
        ));
    }
    Ok(())
}

fn write_manifest_and_checksums(
    directory: &Path,
    manifest: &BackupManifest,
) -> Result<(), BackupError> {
    let bytes = serde_json::to_vec_pretty(manifest)?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(BackupError::Invalid(
            "backup manifest exceeds its size limit",
        ));
    }
    let manifest_path = directory.join("manifest.json");
    write_private_file(&manifest_path, &bytes, true)?;

    let mut lines = Vec::new();
    for relative in backup_payload_paths(manifest) {
        let (length, digest) = hash_file(&directory.join(&relative))?;
        let expected_length = if relative == "manifest.json" {
            bytes.len() as u64
        } else if relative == "database.sqlite" {
            manifest.database.byte_length
        } else {
            let name = relative.strip_prefix("attachments/").unwrap_or_default();
            manifest
                .attachments
                .iter()
                .find(|attachment| attachment.sha256 == name)
                .map(|attachment| attachment.byte_length)
                .ok_or(BackupError::Invalid(
                    "backup attachment path is not in the manifest",
                ))?
        };
        if length != expected_length {
            return Err(BackupError::Integrity(
                "backup payload length changed while checksums were written",
            ));
        }
        lines.push(format!("{digest}  {relative}\n"));
    }
    let checksums = lines.concat();
    write_private_file(
        &directory.join("checksums.sha256"),
        checksums.as_bytes(),
        true,
    )?;
    sync_file(&manifest_path)?;
    sync_file(&directory.join("checksums.sha256"))?;
    Ok(())
}

fn manifest_total_bytes(manifest: &BackupManifest) -> Result<u64, BackupError> {
    manifest
        .attachments
        .iter()
        .try_fold(manifest.database.byte_length, |total, attachment| {
            total
                .checked_add(attachment.byte_length)
                .ok_or(BackupError::Invalid("backup payload size overflow"))
        })
}

fn materialize_generation(
    backup_directory: &Path,
    preview: &RestorePreview,
    destination_parent: &Path,
    prefix: &str,
) -> Result<(PathBuf, BackupManifest), BackupError> {
    ensure_existing_directory(destination_parent)?;
    let generation_id = random_id()?;
    let staging = destination_parent.join(format!(".{prefix}-stage-{generation_id}"));
    create_private_directory(&staging)?;
    let mut staging_owned = true;
    let result = (|| {
        let database_source = backup_directory.join("database.sqlite");
        let database_destination = staging.join("database.sqlite");
        copy_verified_file(
            &database_source,
            &database_destination,
            preview.manifest.database.byte_length,
            &preview.manifest.database.sha256,
            false,
            None,
        )?;
        let attachments_destination = staging.join("attachments");
        create_private_directory(&attachments_destination)?;
        for attachment in &preview.manifest.attachments {
            let source = backup_directory
                .join("attachments")
                .join(&attachment.sha256);
            let destination = attachments_destination.join(&attachment.sha256);
            copy_verified_file(
                &source,
                &destination,
                attachment.byte_length,
                &attachment.sha256,
                true,
                Some(MAX_ATTACHMENT_BYTES),
            )?;
        }

        let mut manifest = preview.manifest.clone();
        manifest.generation_id = generation_id.clone();
        manifest.created_at_unix_seconds = unix_time_seconds()?;
        write_manifest_and_checksums(&staging, &manifest)?;
        sync_directory(&attachments_destination)?;
        sync_directory(&staging)?;
        verify_backup_directory(&staging)?;

        let final_name = format!("{prefix}-{generation_id}");
        let final_path = destination_parent.join(final_name);
        ensure_new_destination(&final_path)?;
        fs::rename(&staging, &final_path)?;
        staging_owned = false;
        sync_directory(destination_parent)?;
        Ok((final_path, manifest))
    })();
    if staging_owned {
        cleanup_owned_directory(&staging, destination_parent)?;
    }
    result
}

/// Owns versioned profile generations and their append-only B1 active pointers.
/// The generation selected by the pointer is the writable profile; retired
/// generations remain available as rollback targets and are not pruned.
pub struct ProfileGenerationStore {
    root: PathBuf,
    generations: PathBuf,
    pointers: PathBuf,
    recovery_backups: PathBuf,
    barrier: BackupBarrier,
}

impl ProfileGenerationStore {
    pub fn new(root: impl Into<PathBuf>, barrier: BackupBarrier) -> Result<Self, BackupError> {
        let root = root.into();
        ensure_private_directory_path(&root)?;
        let generations = root.join("generations");
        let pointers = root.join("active-generation");
        let recovery_backups = root.join("recovery-backups");
        ensure_private_directory_path(&generations)?;
        ensure_private_directory_path(&pointers)?;
        ensure_private_directory_path(&recovery_backups)?;
        Ok(Self {
            root,
            generations,
            pointers,
            recovery_backups,
            barrier,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Clone the barrier used by all profile-generation operations.
    pub fn backup_barrier(&self) -> BackupBarrier {
        self.barrier.clone()
    }

    /// Return the highest valid pointer whose target generation passes full
    /// manifest, checksum, SQLite and attachment verification.
    pub fn active_generation(&self) -> Result<Option<ActiveGeneration>, BackupError> {
        // Profile verification inspects attachment directory entries. An
        // exclusive guard avoids mistaking an in-progress private staging file
        // for an invalid generation while AttachmentStore writes concurrently.
        let _exclusive = self.barrier.write_guard()?;
        self.active_generation_unlocked()
    }

    /// Adopt an already-open current profile as the first immutable generation.
    /// A protective Online Backup API copy is completed before pointer sequence 1.
    pub fn adopt_current_profile(
        &self,
        source: &Connection,
        attachments: &AttachmentStore,
    ) -> Result<ActiveGeneration, BackupError> {
        let _exclusive = self.barrier.write_guard()?;
        self.adopt_current_profile_unlocked(source, attachments)
    }

    fn adopt_current_profile_unlocked(
        &self,
        source: &Connection,
        attachments: &AttachmentStore,
    ) -> Result<ActiveGeneration, BackupError> {
        self.require_shared_barrier(attachments.backup_barrier())?;
        if let Some(active) = self.active_generation_unlocked()? {
            return Ok(active);
        }
        let backup = BackupManager::new(&self.barrier, attachments).create_backup_unlocked(
            source,
            &self.recovery_backups,
            |_| Ok(()),
        )?;
        let preview = verify_backup_directory(&backup.location)?;
        let (_generation_path, generation_id) =
            materialize_profile_generation(&backup.location, &preview, &self.generations)?;
        self.publish_pointer_unlocked(1, &generation_id)?;
        self.active_generation_unlocked()?
            .ok_or(BackupError::Integrity(
                "initial active-generation pointer did not resolve to a verified generation",
            ))
    }

    /// Adopt the unit-of-work database as the initial managed profile generation
    /// and retarget its connection before releasing the exclusive barrier.
    pub fn adopt_current_profile_from_unit_of_work(
        &self,
        unit_of_work: &SqliteUnitOfWorkFactory,
        attachments: &AttachmentStore,
    ) -> Result<ActiveGeneration, BackupError> {
        self.require_shared_barrier(attachments.backup_barrier())?;
        self.require_shared_barrier(unit_of_work.backup_barrier())?;
        let _exclusive = self.barrier.write_guard()?;
        let connection = unit_of_work.connection_guard_unlocked()?;
        let active = self.adopt_current_profile_unlocked(&connection, attachments)?;
        drop(connection);
        unit_of_work.reopen_database_unlocked(active.location.join("database.sqlite"))?;
        Ok(active)
    }

    /// Restore a backup as a new immutable generation. The old active generation
    /// is protected by a fresh verified backup before the new pointer is published.
    pub fn activate_restore(
        &self,
        backup_directory: &Path,
    ) -> Result<ActiveGeneration, BackupError> {
        let _exclusive = self.barrier.write_guard()?;
        self.activate_restore_unlocked(backup_directory)
    }

    fn activate_restore_unlocked(
        &self,
        backup_directory: &Path,
    ) -> Result<ActiveGeneration, BackupError> {
        self.activate_restore_unlocked_with_hook(backup_directory, |_| Ok(()))
    }

    fn activate_restore_unlocked_with_hook<F>(
        &self,
        backup_directory: &Path,
        mut hook: F,
    ) -> Result<ActiveGeneration, BackupError>
    where
        F: FnMut(RestoreStage) -> Result<(), BackupError>,
    {
        let preview = verify_backup_directory(backup_directory)?;
        let current = self
            .active_generation_unlocked()?
            .ok_or(BackupError::NoActiveGeneration)?;

        let generation_id = random_id()?;
        let staging = self
            .generations
            .join(format!(".generation-stage-{generation_id}"));
        create_private_directory(&staging)?;
        let operation = (|| {
            copy_backup_payload_to_profile_generation(
                backup_directory,
                &preview,
                &staging,
                &generation_id,
            )?;
            verify_profile_generation(&staging, &generation_id)?;
            hook(RestoreStage::GenerationVerified)?;

            let current_database = current.location.join("database.sqlite");
            let current_connection = crate::open_database(&current_database)?;
            let current_attachments = AttachmentStore::new_with_barrier(
                current.location.join("attachments"),
                self.barrier.clone(),
            )?;
            BackupManager::new(&self.barrier, &current_attachments).create_backup_unlocked(
                &current_connection,
                &self.recovery_backups,
                |_| Ok(()),
            )?;
            drop(current_connection);
            hook(RestoreStage::ProtectiveBackupComplete)?;

            let final_path = self.generations.join(format!("generation-{generation_id}"));
            ensure_new_destination(&final_path)?;
            fs::rename(&staging, &final_path)?;
            sync_directory(&self.generations)?;
            let next_sequence =
                self.next_sequence_unlocked()?
                    .checked_add(1)
                    .ok_or(BackupError::Invalid(
                        "active-generation sequence is exhausted",
                    ))?;
            hook(RestoreStage::BeforePointerPublish)?;
            self.publish_pointer_unlocked(next_sequence, &generation_id)?;
            self.active_generation_unlocked()?
                .ok_or(BackupError::Integrity(
                    "new active-generation pointer did not resolve to a verified generation",
                ))
        })();
        if staging.exists() {
            cleanup_owned_directory(&staging, &self.generations)?;
        }
        operation
    }

    /// Publish a higher-sequence pointer to the most recent distinct prior
    /// generation. No generation or pointer record is removed.
    pub fn rollback(&self) -> Result<ActiveGeneration, BackupError> {
        let _exclusive = self.barrier.write_guard()?;
        self.rollback_unlocked()
    }

    fn rollback_unlocked(&self) -> Result<ActiveGeneration, BackupError> {
        let current = self
            .active_generation_unlocked()?
            .ok_or(BackupError::NoActiveGeneration)?;
        let (records, _) = self.read_pointer_records_unlocked()?;
        let mut previous = None;
        for record in records.iter().rev() {
            if record.generation_id != current.generation_id {
                let path = self.generation_path(&record.generation_id)?;
                if verify_profile_generation(&path, &record.generation_id).is_ok() {
                    previous = Some((record.sequence, record.generation_id.clone(), path));
                    break;
                }
            }
        }
        let (_, previous_id, _) = previous.ok_or(BackupError::NoPreviousGeneration)?;

        let current_connection = crate::open_database(current.location.join("database.sqlite"))?;
        let current_attachments = AttachmentStore::new_with_barrier(
            current.location.join("attachments"),
            self.barrier.clone(),
        )?;
        BackupManager::new(&self.barrier, &current_attachments).create_backup_unlocked(
            &current_connection,
            &self.recovery_backups,
            |_| Ok(()),
        )?;
        drop(current_connection);

        let sequence =
            self.next_sequence_unlocked()?
                .checked_add(1)
                .ok_or(BackupError::Invalid(
                    "active-generation sequence is exhausted",
                ))?;
        self.publish_pointer_unlocked(sequence, &previous_id)?;
        self.active_generation_unlocked()?
            .ok_or(BackupError::Integrity(
                "rollback pointer did not resolve to a verified generation",
            ))
    }

    /// Activate a restore and retarget the unit-of-work connection under one
    /// exclusive barrier. The UOW and this store must share the same barrier.
    /// If reopening the new generation fails, publish a rollback pointer before
    /// returning so the previous active generation remains selected.
    pub fn activate_restore_with_unit_of_work(
        &self,
        backup_directory: &Path,
        unit_of_work: &SqliteUnitOfWorkFactory,
    ) -> Result<ActiveGeneration, BackupError> {
        self.require_shared_barrier(unit_of_work.backup_barrier())?;
        let _exclusive = self.barrier.write_guard()?;
        let previous = self
            .active_generation_unlocked()?
            .ok_or(BackupError::NoActiveGeneration)?;
        let active = self.activate_restore_unlocked(backup_directory)?;
        if let Err(open_error) =
            unit_of_work.reopen_database_unlocked(active.location.join("database.sqlite"))
        {
            // The old generation was protected before the new pointer was
            // published. Compensate with a later pointer directly: trying to
            // make another backup of a generation that failed to open could
            // prevent rollback precisely when storage/opening is failing.
            let compensation = self
                .publish_next_pointer_unlocked(&previous.generation_id)
                .and_then(|_| {
                    unit_of_work
                        .reopen_database_unlocked(previous.location.join("database.sqlite"))
                        .map_err(BackupError::from)
                });
            if compensation.is_err() {
                return Err(BackupError::Integrity(
                    "restore activation failed and the prior profile could not be reselected and reopened",
                ));
            }
            return Err(open_error.into());
        }
        Ok(active)
    }

    /// Roll back the active pointer and retarget the unit-of-work connection
    /// before releasing the profile barrier.
    pub fn rollback_with_unit_of_work(
        &self,
        unit_of_work: &SqliteUnitOfWorkFactory,
    ) -> Result<ActiveGeneration, BackupError> {
        self.require_shared_barrier(unit_of_work.backup_barrier())?;
        let _exclusive = self.barrier.write_guard()?;
        let current = self
            .active_generation_unlocked()?
            .ok_or(BackupError::NoActiveGeneration)?;
        let restored = self.rollback_unlocked()?;
        if let Err(open_error) =
            unit_of_work.reopen_database_unlocked(restored.location.join("database.sqlite"))
        {
            // Preserve append-only pointer history while compensating to the
            // generation that was active before the attempted rollback.
            let compensation = self
                .publish_next_pointer_unlocked(&current.generation_id)
                .and_then(|_| {
                    unit_of_work
                        .reopen_database_unlocked(current.location.join("database.sqlite"))
                        .map_err(BackupError::from)
                });
            if compensation.is_err() {
                return Err(BackupError::Integrity(
                    "rollback failed and the prior active profile could not be reselected and reopened",
                ));
            }
            return Err(open_error.into());
        }
        Ok(restored)
    }

    fn publish_next_pointer_unlocked(&self, generation_id: &str) -> Result<(), BackupError> {
        let sequence =
            self.next_sequence_unlocked()?
                .checked_add(1)
                .ok_or(BackupError::Invalid(
                    "active-generation sequence is exhausted",
                ))?;
        self.publish_pointer_unlocked(sequence, generation_id)
    }

    fn require_shared_barrier(&self, other: BackupBarrier) -> Result<(), BackupError> {
        if !self.barrier.is_same_instance(&other) {
            return Err(BackupError::Invalid(
                "profile generations, unit of work and attachments must share one backup barrier",
            ));
        }
        Ok(())
    }

    fn generation_path(&self, generation_id: &str) -> Result<PathBuf, BackupError> {
        if !is_hex_id(generation_id) {
            return Err(BackupError::Invalid(
                "active-generation identifier is invalid",
            ));
        }
        Ok(self.generations.join(format!("generation-{generation_id}")))
    }

    fn active_generation_unlocked(&self) -> Result<Option<ActiveGeneration>, BackupError> {
        let (records, _) = self.read_pointer_records_unlocked()?;
        for record in records.iter().rev() {
            let path = self.generation_path(&record.generation_id)?;
            if verify_profile_generation(&path, &record.generation_id).is_ok() {
                return Ok(Some(ActiveGeneration {
                    sequence: record.sequence,
                    generation_id: record.generation_id.clone(),
                    location: path,
                }));
            }
        }
        Ok(None)
    }

    fn read_pointer_records_unlocked(&self) -> Result<(Vec<PointerRecord>, u64), BackupError> {
        ensure_real_directory(&self.pointers)?;
        let mut records = Vec::new();
        let mut maximum_seen = 0_u64;
        for entry in fs::read_dir(&self.pointers)? {
            let entry = entry?;
            let name = match entry.file_name().into_string() {
                Ok(value) => value,
                Err(_) => continue,
            };
            let Some(sequence) = parse_pointer_filename(&name) else {
                continue;
            };
            maximum_seen = maximum_seen.max(sequence);
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)?;
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                continue;
            }
            if metadata.len() > 4096 {
                continue;
            }
            let bytes = fs::read(&path)?;
            let record: PointerRecord = match serde_json::from_slice(&bytes) {
                Ok(value) => value,
                Err(_) => continue,
            };
            if !record.is_valid(sequence) {
                continue;
            }
            let target = match self.generation_path(&record.generation_id) {
                Ok(path) => path,
                Err(_) => continue,
            };
            if ensure_real_directory(&target).is_err() {
                continue;
            }
            records.push(record);
        }
        records.sort_by_key(|record| record.sequence);
        Ok((records, maximum_seen))
    }

    fn next_sequence_unlocked(&self) -> Result<u64, BackupError> {
        let (_, maximum_seen) = self.read_pointer_records_unlocked()?;
        Ok(maximum_seen)
    }

    fn publish_pointer_unlocked(
        &self,
        sequence: u64,
        generation_id: &str,
    ) -> Result<(), BackupError> {
        if sequence == 0 || !is_hex_id(generation_id) {
            return Err(BackupError::Invalid(
                "active-generation pointer fields are invalid",
            ));
        }
        let target = self.generation_path(generation_id)?;
        verify_profile_generation(&target, generation_id)?;
        let body = PointerBody {
            format_version: ACTIVE_POINTER_FORMAT_VERSION,
            sequence,
            generation_id: generation_id.to_owned(),
        };
        let record = PointerRecord {
            format_version: body.format_version,
            sequence: body.sequence,
            generation_id: body.generation_id.clone(),
            checksum_sha256: pointer_checksum(&body)?,
        };
        let bytes = serde_json::to_vec_pretty(&record)?;
        let temporary =
            self.pointers
                .join(format!(".pointer-stage-{}-{}.tmp", sequence, random_id()?));
        let final_path = self.pointers.join(pointer_filename(sequence));
        let mut final_created = false;
        let mut committed = false;
        let result = (|| {
            write_private_file(&temporary, &bytes, false)?;
            ensure_new_destination(&final_path)?;
            // Hard-link creation atomically publishes a complete file and, unlike
            // rename on POSIX, cannot replace a concurrently-created sequence file.
            fs::hard_link(&temporary, &final_path)?;
            final_created = true;
            sync_directory(&self.pointers)?;
            committed = true;
            // A stale hidden temporary alias is not a pointer and cannot alter the
            // selected generation. Do not report a post-commit cleanup failure as
            // a failed activation after the durable pointer already exists.
            let _ = fs::remove_file(&temporary);
            let _ = sync_directory(&self.pointers);
            Ok(())
        })();
        if !committed {
            if final_created {
                match fs::remove_file(&final_path) {
                    Ok(()) => {
                        let _ = sync_directory(&self.pointers);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(BackupError::Io(error)),
                }
            }
            if temporary.exists() {
                match fs::remove_file(&temporary) {
                    Ok(()) => {
                        let _ = sync_directory(&self.pointers);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(BackupError::Io(error)),
                }
            }
        }
        result
    }
}

/// Concrete application port that binds backup use cases to one managed
/// profile, its unit-of-work connection and the active generation's attachments.
pub struct SqliteBackupPort {
    unit_of_work: std::sync::Arc<SqliteUnitOfWorkFactory>,
    profile: ProfileGenerationStore,
    barrier: BackupBarrier,
}

impl SqliteBackupPort {
    /// Open the profile selected by its persisted B1 pointer, or bootstrap from
    /// the supplied initial database/attachment locations when no pointer exists.
    /// This permits restart after restore even when the original database path
    /// is no longer the active generation.
    pub fn open(
        profile: ProfileGenerationStore,
        initial_database_path: impl AsRef<Path>,
        initial_attachments_root: impl Into<PathBuf>,
    ) -> Result<Self, BackupError> {
        let barrier = profile.backup_barrier();
        let initial_attachments_root = initial_attachments_root.into();
        let (database_path, attachments_root) = match profile.active_generation()? {
            Some(active) => (
                active.location.join("database.sqlite"),
                active.location.join("attachments"),
            ),
            None => (
                initial_database_path.as_ref().to_path_buf(),
                initial_attachments_root,
            ),
        };
        let unit_of_work = std::sync::Arc::new(SqliteUnitOfWorkFactory::open_with_barrier(
            database_path,
            barrier.clone(),
        )?);
        let attachments = AttachmentStore::new_with_barrier(attachments_root, barrier)?;
        Self::new(unit_of_work, profile, &attachments)
    }

    /// Initialize or adopt the current profile generation and retarget the UOW
    /// connection. All three components must share the same in-process barrier.
    pub fn new(
        unit_of_work: std::sync::Arc<SqliteUnitOfWorkFactory>,
        profile: ProfileGenerationStore,
        initial_attachments: &AttachmentStore,
    ) -> Result<Self, BackupError> {
        let barrier = unit_of_work.backup_barrier();
        if !barrier.is_same_instance(&profile.backup_barrier())
            || !barrier.is_same_instance(&initial_attachments.backup_barrier())
        {
            return Err(BackupError::Invalid(
                "profile, unit of work and attachments must share one backup barrier",
            ));
        }
        profile.adopt_current_profile_from_unit_of_work(&unit_of_work, initial_attachments)?;
        Ok(Self {
            unit_of_work,
            profile,
            barrier,
        })
    }

    /// Clone the transaction-scoped repository factory for application query
    /// services while this port retains ownership of the active profile.
    pub fn unit_of_work(&self) -> std::sync::Arc<SqliteUnitOfWorkFactory> {
        std::sync::Arc::clone(&self.unit_of_work)
    }
}

impl krecipes_application::backup::BackupPort for SqliteBackupPort {
    type Error = BackupError;

    fn create_backup(
        &mut self,
        destination_parent: &Path,
    ) -> Result<krecipes_application::backup::BackupSummary, Self::Error> {
        let _exclusive = self.barrier.write_guard()?;
        let active = self
            .profile
            .active_generation_unlocked()?
            .ok_or(BackupError::NoActiveGeneration)?;
        let attachments = AttachmentStore::new_with_barrier(
            active.location.join("attachments"),
            self.barrier.clone(),
        )?;
        let connection = self.unit_of_work.connection_guard_unlocked()?;
        let summary = BackupManager::new(&self.barrier, &attachments).create_backup_unlocked(
            &connection,
            destination_parent,
            |_| Ok(()),
        )?;
        Ok(to_application_summary(summary))
    }

    fn preview_restore(
        &self,
        backup: &Path,
    ) -> Result<krecipes_application::backup::RestorePreview, Self::Error> {
        let preview = verify_backup_directory(backup)?;
        Ok(to_application_preview(preview))
    }

    fn restore_to_copy(
        &mut self,
        backup: &Path,
        destination_parent: &Path,
    ) -> Result<krecipes_application::backup::BackupSummary, Self::Error> {
        let _exclusive = self.barrier.write_guard()?;
        let preview = verify_backup_directory(backup)?;
        let (location, manifest) =
            materialize_generation(backup, &preview, destination_parent, "krecipes-restore")?;
        let summary = BackupSummary {
            total_bytes: manifest_total_bytes(&manifest)?,
            manifest,
            location,
        };
        Ok(to_application_summary(summary))
    }

    fn activate_restore(
        &mut self,
        backup: &Path,
    ) -> Result<krecipes_application::backup::ActiveGeneration, Self::Error> {
        let active = self
            .profile
            .activate_restore_with_unit_of_work(backup, &self.unit_of_work)?;
        Ok(to_application_active(active))
    }

    fn rollback(&mut self) -> Result<krecipes_application::backup::ActiveGeneration, Self::Error> {
        let active = self
            .profile
            .rollback_with_unit_of_work(&self.unit_of_work)?;
        Ok(to_application_active(active))
    }
}

fn to_application_summary(summary: BackupSummary) -> krecipes_application::backup::BackupSummary {
    krecipes_application::backup::BackupSummary {
        generation_id: summary.manifest.generation_id,
        format_version: summary.manifest.format_version,
        schema_version: summary.manifest.schema_version,
        created_at_unix_seconds: summary.manifest.created_at_unix_seconds,
        attachment_count: summary.manifest.attachments.len(),
        total_bytes: summary.total_bytes,
        location: summary.location,
    }
}

fn to_application_preview(preview: RestorePreview) -> krecipes_application::backup::RestorePreview {
    krecipes_application::backup::RestorePreview {
        generation_id: preview.manifest.generation_id,
        format_version: preview.manifest.format_version,
        schema_version: preview.manifest.schema_version,
        created_at_unix_seconds: preview.manifest.created_at_unix_seconds,
        attachment_count: preview.manifest.attachments.len(),
        total_bytes: preview.total_bytes,
    }
}

fn to_application_active(
    active: ActiveGeneration,
) -> krecipes_application::backup::ActiveGeneration {
    krecipes_application::backup::ActiveGeneration {
        sequence: active.sequence,
        generation_id: active.generation_id,
        location: active.location,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PointerRecord {
    format_version: u32,
    sequence: u64,
    generation_id: String,
    checksum_sha256: String,
}

#[derive(Debug, Serialize)]
struct PointerBody {
    format_version: u32,
    sequence: u64,
    generation_id: String,
}

impl PointerRecord {
    fn is_valid(&self, filename_sequence: u64) -> bool {
        if self.format_version != ACTIVE_POINTER_FORMAT_VERSION
            || self.sequence != filename_sequence
            || !is_hex_id(&self.generation_id)
        {
            return false;
        }
        let body = PointerBody {
            format_version: self.format_version,
            sequence: self.sequence,
            generation_id: self.generation_id.clone(),
        };
        pointer_checksum(&body)
            .map(|checksum| checksum == self.checksum_sha256)
            .unwrap_or(false)
    }
}

fn pointer_checksum(body: &PointerBody) -> Result<String, BackupError> {
    Ok(hex_encode(&Sha256::digest(serde_json::to_vec(body)?)))
}

fn pointer_filename(sequence: u64) -> String {
    format!("pointer-{sequence:020}.json")
}

fn parse_pointer_filename(name: &str) -> Option<u64> {
    let digits = name.strip_prefix("pointer-")?.strip_suffix(".json")?;
    if digits.len() != 20 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn copy_backup_payload_to_profile_generation(
    backup_directory: &Path,
    preview: &RestorePreview,
    staging: &Path,
    generation_id: &str,
) -> Result<(), BackupError> {
    let database_path = staging.join("database.sqlite");
    copy_verified_file(
        &backup_directory.join("database.sqlite"),
        &database_path,
        preview.manifest.database.byte_length,
        &preview.manifest.database.sha256,
        false,
        None,
    )?;
    let attachments = staging.join("attachments");
    create_private_directory(&attachments)?;
    let mut created_shards = BTreeSet::new();
    for attachment in &preview.manifest.attachments {
        let shard_name = &attachment.sha256[..2];
        let shard = attachments.join(shard_name);
        if created_shards.insert(shard_name.to_owned()) {
            create_private_directory(&shard)?;
        }
        copy_verified_file(
            &backup_directory
                .join("attachments")
                .join(&attachment.sha256),
            &shard.join(&attachment.sha256[2..]),
            attachment.byte_length,
            &attachment.sha256,
            true,
            Some(MAX_ATTACHMENT_BYTES),
        )?;
    }
    write_generation_record(
        staging,
        generation_id,
        &preview.manifest.generation_id,
        preview.manifest.schema_version,
    )?;
    for shard in &created_shards {
        sync_directory(&attachments.join(shard))?;
    }
    sync_directory(&attachments)?;
    sync_directory(staging)?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct GenerationRecord {
    format_version: u32,
    generation_id: String,
    source_backup_id: String,
    created_at_unix_seconds: u64,
    schema_version: u32,
    checksum_sha256: String,
}

#[derive(Debug, Serialize)]
struct GenerationBody {
    format_version: u32,
    generation_id: String,
    source_backup_id: String,
    created_at_unix_seconds: u64,
    schema_version: u32,
}

fn write_generation_record(
    directory: &Path,
    generation_id: &str,
    source_backup_id: &str,
    schema_version: u32,
) -> Result<(), BackupError> {
    let body = GenerationBody {
        format_version: 1,
        generation_id: generation_id.to_owned(),
        source_backup_id: source_backup_id.to_owned(),
        created_at_unix_seconds: unix_time_seconds()?,
        schema_version,
    };
    let record = GenerationRecord {
        format_version: body.format_version,
        generation_id: body.generation_id.clone(),
        source_backup_id: body.source_backup_id.clone(),
        created_at_unix_seconds: body.created_at_unix_seconds,
        schema_version: body.schema_version,
        checksum_sha256: hex_encode(&Sha256::digest(serde_json::to_vec(&body)?)),
    };
    write_private_file(
        &directory.join("generation.json"),
        &serde_json::to_vec_pretty(&record)?,
        true,
    )
}

fn verify_profile_generation(directory: &Path, expected_id: &str) -> Result<(), BackupError> {
    ensure_private_real_directory(directory)?;
    let record_path = directory.join("generation.json");
    ensure_private_regular_file(&record_path)?;
    if fs::metadata(&record_path)?.len() > 4096 {
        return Err(BackupError::Invalid(
            "profile generation metadata is too large",
        ));
    }
    let record: GenerationRecord = serde_json::from_slice(&fs::read(&record_path)?)?;
    let body = GenerationBody {
        format_version: record.format_version,
        generation_id: record.generation_id.clone(),
        source_backup_id: record.source_backup_id.clone(),
        created_at_unix_seconds: record.created_at_unix_seconds,
        schema_version: record.schema_version,
    };
    let checksum = hex_encode(&Sha256::digest(serde_json::to_vec(&body)?));
    if record.format_version != 1
        || record.generation_id != expected_id
        || !is_hex_id(&record.generation_id)
        || !is_hex_id(&record.source_backup_id)
        || record.schema_version == 0
        || record.schema_version > SCHEMA_VERSION
        || checksum != record.checksum_sha256
    {
        return Err(BackupError::Integrity(
            "profile generation metadata is invalid",
        ));
    }

    let database = directory.join("database.sqlite");
    ensure_private_regular_file(&database)?;
    verify_database(&database)?;
    let attachment_directory = directory.join("attachments");
    ensure_private_real_directory(&attachment_directory)?;
    let connection = Connection::open_with_flags(&database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    for attachment in referenced_attachments(&connection)? {
        let digest = parse_sha256(&attachment.sha256)?;
        let path = attachment_path(&attachment_directory, &digest);
        verify_file_record(
            &path,
            &BackupFileRecord {
                byte_length: attachment.byte_length,
                sha256: attachment.sha256,
            },
            Some(MAX_ATTACHMENT_BYTES),
        )?;
    }
    for shard_entry in fs::read_dir(&attachment_directory)? {
        let shard_entry = shard_entry?;
        let shard_name = shard_entry
            .file_name()
            .into_string()
            .map_err(|_| BackupError::Invalid("profile contains a non-UTF-8 attachment shard"))?;
        if shard_name.len() != 2
            || !shard_name
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(BackupError::Integrity(
                "profile contains an unsafe attachment shard",
            ));
        }
        ensure_private_real_directory(&shard_entry.path())?;
        for file_entry in fs::read_dir(shard_entry.path())? {
            let file_entry = file_entry?;
            let file_name = file_entry.file_name().into_string().map_err(|_| {
                BackupError::Invalid("profile contains a non-UTF-8 attachment file")
            })?;
            if file_name.len() != 62
                || !file_name
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            {
                return Err(BackupError::Integrity(
                    "profile contains an unsafe attachment file name",
                ));
            }
            let path = file_entry.path();
            ensure_private_regular_file(&path)?;
            let (length, digest) = hash_file(&path)?;
            if length > MAX_ATTACHMENT_BYTES || digest != format!("{shard_name}{file_name}") {
                return Err(BackupError::Integrity(
                    "profile attachment is not content-addressed",
                ));
            }
        }
    }
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| BackupError::Invalid("profile generation has a non-UTF-8 entry"))?;
        if name == "generation.json" || name == "database.sqlite" || name == "attachments" {
            continue;
        }
        if name == "database.sqlite-wal" || name == "database.sqlite-shm" {
            ensure_private_regular_file(&entry.path())?;
            continue;
        }
        return Err(BackupError::Integrity(
            "profile generation contains an unexpected entry",
        ));
    }
    Ok(())
}

fn materialize_profile_generation(
    backup_directory: &Path,
    preview: &RestorePreview,
    destination_parent: &Path,
) -> Result<(PathBuf, String), BackupError> {
    ensure_existing_directory(destination_parent)?;
    let generation_id = random_id()?;
    let staging = destination_parent.join(format!(".generation-stage-{generation_id}"));
    create_private_directory(&staging)?;
    let operation = (|| {
        copy_backup_payload_to_profile_generation(
            backup_directory,
            preview,
            &staging,
            &generation_id,
        )?;
        verify_profile_generation(&staging, &generation_id)?;
        let final_path = destination_parent.join(format!("generation-{generation_id}"));
        ensure_new_destination(&final_path)?;
        fs::rename(&staging, &final_path)?;
        sync_directory(destination_parent)?;
        Ok((final_path, generation_id.clone()))
    })();
    if staging.exists() {
        cleanup_owned_directory(&staging, destination_parent)?;
    }
    operation
}

fn attachment_path(root: &Path, digest: &[u8; 32]) -> PathBuf {
    let hex = hex_encode(digest);
    root.join(&hex[..2]).join(&hex[2..])
}

fn copy_verified_file(
    source: &Path,
    destination: &Path,
    expected_length: u64,
    expected_sha256: &str,
    read_only: bool,
    maximum_length: Option<u64>,
) -> Result<(), BackupError> {
    ensure_regular_file(source)?;
    let source_length = fs::metadata(source)?.len();
    if source_length != expected_length || maximum_length.is_some_and(|limit| source_length > limit)
    {
        return Err(BackupError::Integrity(
            "backup input file length is invalid",
        ));
    }
    let mut reader = File::open(source)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut writer = options.open(destination)?;
    let mut hasher = Sha256::new();
    let mut copied = 0_u64;
    let mut buffer = [0_u8; IO_BUFFER_BYTES];
    let copy_result = (|| {
        loop {
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            copied = copied
                .checked_add(count as u64)
                .ok_or(BackupError::Invalid("backup file length overflow"))?;
            if copied > expected_length || maximum_length.is_some_and(|limit| copied > limit) {
                return Err(BackupError::Integrity(
                    "backup input exceeded its declared size",
                ));
            }
            writer.write_all(&buffer[..count])?;
            hasher.update(&buffer[..count]);
        }
        if copied != expected_length || hex_encode(&hasher.finalize()) != expected_sha256 {
            return Err(BackupError::Integrity(
                "backup input failed SHA-256 or length verification",
            ));
        }
        writer.sync_all()?;
        set_file_read_only_or_private(destination, read_only)?;
        writer.sync_all()?;
        Ok(())
    })();
    drop(writer);
    if copy_result.is_err() {
        let _ = fs::remove_file(destination);
    }
    copy_result
}

fn verify_file_record(
    path: &Path,
    expected: &BackupFileRecord,
    maximum_length: Option<u64>,
) -> Result<(), BackupError> {
    ensure_regular_file(path)?;
    let metadata = fs::metadata(path)?;
    if metadata.len() != expected.byte_length
        || maximum_length.is_some_and(|limit| metadata.len() > limit)
    {
        return Err(BackupError::Integrity(
            "backup file length does not match its manifest",
        ));
    }
    let (length, digest) = hash_file(path)?;
    if length != expected.byte_length || digest != expected.sha256 {
        return Err(BackupError::Integrity(
            "backup file failed SHA-256 verification",
        ));
    }
    Ok(())
}

fn hash_file(path: &Path) -> Result<(u64, String), BackupError> {
    ensure_regular_file(path)?;
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut length = 0_u64;
    let mut buffer = [0_u8; IO_BUFFER_BYTES];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        length = length
            .checked_add(count as u64)
            .ok_or(BackupError::Invalid("backup file length overflow"))?;
        hasher.update(&buffer[..count]);
    }
    Ok((length, hex_encode(&hasher.finalize())))
}

fn write_private_file(path: &Path, contents: &[u8], read_only: bool) -> Result<(), BackupError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    let result = (|| {
        file.write_all(contents)?;
        file.sync_all()?;
        set_file_read_only_or_private(path, read_only)?;
        file.sync_all()?;
        Ok(())
    })();
    drop(file);
    if let Err(error) = result {
        match fs::remove_file(path) {
            Ok(()) => {
                if let Some(parent) = path.parent() {
                    let _ = sync_directory(parent);
                }
            }
            Err(cleanup) if cleanup.kind() == std::io::ErrorKind::NotFound => {}
            Err(cleanup) => return Err(BackupError::Io(cleanup)),
        }
        return Err(error);
    }
    Ok(())
}

fn create_empty_private_file(path: &Path) -> Result<(), BackupError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(path)?;
    file.sync_all()?;
    Ok(())
}

fn set_file_read_only(path: &Path) -> Result<(), BackupError> {
    set_file_read_only_or_private(path, true)
}

fn set_file_read_only_or_private(path: &Path, read_only: bool) -> Result<(), BackupError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if read_only { 0o400 } else { 0o600 };
        fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    {
        let mut permissions = fs::metadata(path)?.permissions();
        permissions.set_readonly(read_only);
        fs::set_permissions(path, permissions)?;
    }
    Ok(())
}

fn create_private_directory(path: &Path) -> Result<(), BackupError> {
    fs::create_dir(path)?;
    if let Err(error) = set_directory_private(path).and_then(|()| ensure_real_directory(path)) {
        match fs::remove_dir(path) {
            Ok(()) => {}
            Err(cleanup) if cleanup.kind() == std::io::ErrorKind::NotFound => {}
            Err(cleanup) => return Err(BackupError::Io(cleanup)),
        }
        return Err(error);
    }
    Ok(())
}

fn ensure_private_directory_path(path: &Path) -> Result<(), BackupError> {
    let mut created = false;
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err(BackupError::Integrity(
                    "backup storage directory is not a real directory",
                ));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(path)?;
            created = true;
        }
        Err(error) => return Err(error.into()),
    }
    if let Err(error) = set_directory_private(path).and_then(|()| ensure_real_directory(path)) {
        if created {
            match fs::remove_dir(path) {
                Ok(()) => {}
                Err(cleanup) if cleanup.kind() == std::io::ErrorKind::NotFound => {}
                Err(cleanup) => return Err(BackupError::Io(cleanup)),
            }
        }
        return Err(error);
    }
    Ok(())
}

fn set_directory_private(path: &Path) -> Result<(), BackupError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        let mode = fs::symlink_metadata(path)?.permissions().mode() & 0o777;
        if mode != 0o700 {
            return Err(BackupError::Integrity(
                "backup staging directory is not private",
            ));
        }
    }
    Ok(())
}

fn ensure_existing_directory(path: &Path) -> Result<(), BackupError> {
    ensure_real_directory(path)
}

fn ensure_private_real_directory(path: &Path) -> Result<(), BackupError> {
    ensure_real_directory(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::symlink_metadata(path)?;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err(BackupError::Integrity(
                "profile directory permissions are not private",
            ));
        }
    }
    Ok(())
}

fn ensure_private_regular_file(path: &Path) -> Result<(), BackupError> {
    ensure_regular_file(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::symlink_metadata(path)?;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err(BackupError::Integrity(
                "profile file permissions are not private",
            ));
        }
    }
    Ok(())
}

fn ensure_real_directory(path: &Path) -> Result<(), BackupError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(BackupError::Integrity(
            "backup path is not a real directory",
        ));
    }
    Ok(())
}

fn ensure_regular_file(path: &Path) -> Result<(), BackupError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(BackupError::Integrity("backup path is not a regular file"));
    }
    Ok(())
}

fn cleanup_owned_directory(path: &Path, parent: &Path) -> Result<(), BackupError> {
    match fs::remove_dir_all(path) {
        Ok(()) => sync_directory(parent),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(BackupError::Io(error)),
    }
}

fn ensure_new_destination(path: &Path) -> Result<(), BackupError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(BackupError::Integrity("backup destination already exists")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn sync_file(path: &Path) -> Result<(), BackupError> {
    File::open(path)?.sync_all()?;
    Ok(())
}

fn sync_directory(path: &Path) -> Result<(), BackupError> {
    File::open(path)?.sync_all()?;
    Ok(())
}

fn valid_media_type(value: &str) -> bool {
    let mut parts = value.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(top), Some(sub), None) => {
            !top.is_empty()
                && !sub.is_empty()
                && top
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&byte))
                && sub
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&byte))
        }
        _ => false,
    }
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_hex_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn parse_sha256(value: &str) -> Result<[u8; 32], BackupError> {
    if !is_sha256(value) {
        return Err(BackupError::Invalid("attachment digest is invalid"));
    }
    let mut digest = [0_u8; 32];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        let high =
            hex_nibble(pair[0]).ok_or(BackupError::Invalid("attachment digest is invalid"))?;
        let low =
            hex_nibble(pair[1]).ok_or(BackupError::Invalid("attachment digest is invalid"))?;
        digest[index] = (high << 4) | low;
    }
    Ok(digest)
}

fn hex_nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        _ => None,
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut value = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(value, "{byte:02x}");
    }
    value
}

fn random_id() -> Result<String, BackupError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|_| BackupError::Invalid("operating-system random source failed"))?;
    Ok(hex_encode(&bytes))
}

fn unix_time_seconds() -> Result<u64, BackupError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|_| BackupError::Invalid("system clock is before the Unix epoch"))
}

#[cfg(test)]
mod tests {
    use super::{BackupError, BackupManager, BackupStage, ProfileGenerationStore, RestoreStage};
    use crate::{migrate_to_latest, open_database, AttachmentStore, BackupBarrier};
    use rusqlite::Connection;
    use std::fs;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory(label: &str) -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "krecipes-backup-unit-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temp directory");
        path
    }

    fn migrated_database(path: &Path) -> Connection {
        let mut connection = open_database(path).expect("open database");
        migrate_to_latest(&mut connection).expect("migrate database");
        connection
    }

    #[test]
    fn application_backup_port_adopts_profile_and_runs_backup_use_cases() {
        use super::SqliteBackupPort;
        use crate::SqliteUnitOfWorkFactory;
        use std::sync::Arc;

        let root = temporary_directory("application-port");
        let source_path = root.join("source.sqlite");
        let source = migrated_database(&source_path);
        drop(source);
        let barrier = BackupBarrier::new();
        let unit_of_work = Arc::new(
            SqliteUnitOfWorkFactory::open_with_barrier(&source_path, barrier.clone())
                .expect("open unit of work"),
        );
        let initial_attachments =
            AttachmentStore::new_with_barrier(root.join("initial-attachments"), barrier.clone())
                .expect("initial attachments");
        let profile = ProfileGenerationStore::new(root.join("profile"), barrier.clone())
            .expect("profile store");
        let port = SqliteBackupPort::new(unit_of_work, profile, &initial_attachments)
            .expect("initialize application backup port");

        let backup_parent = root.join("backups");
        fs::create_dir(&backup_parent).expect("backup parent");
        let mut use_cases = krecipes_application::backup::BackupUseCases::new(port);
        let summary = use_cases
            .create_backup(&backup_parent)
            .expect("application backup use case");
        let preview = use_cases
            .preview_restore(&summary.location)
            .expect("application restore preview use case");
        assert_eq!(summary.generation_id, preview.generation_id);
        assert_eq!(preview.schema_version, crate::SCHEMA_VERSION);

        let copy_parent = root.join("restore-copies");
        fs::create_dir(&copy_parent).expect("create restore-to-copy parent");
        let copy = use_cases
            .restore_to_copy(&summary.location, &copy_parent)
            .expect("application restore-to-copy use case");
        assert!(copy.location.is_dir());
        assert_eq!(
            fs::read_dir(root.join("profile/active-generation"))
                .expect("read pointer history after copy")
                .count(),
            1,
            "restore-to-copy must not activate a generation",
        );

        let activated = use_cases
            .activate_restore(&summary.location)
            .expect("application restore activation use case");
        assert_eq!(
            fs::read_dir(root.join("profile/active-generation"))
                .expect("read pointer history after activation")
                .count(),
            2,
        );
        let rolled_back = use_cases.rollback().expect("application rollback use case");
        assert_ne!(rolled_back.generation_id, activated.generation_id);
        assert_eq!(
            fs::read_dir(root.join("profile/active-generation"))
                .expect("read pointer history after rollback")
                .count(),
            3,
        );
        drop(use_cases);
        fs::remove_dir_all(root).expect("remove test directory");
    }

    #[test]
    fn application_backup_port_reopens_the_persisted_active_generation() {
        use super::SqliteBackupPort;

        let root = temporary_directory("application-port-restart");
        let source_path = root.join("initial.sqlite");
        let source = migrated_database(&source_path);
        // Reuse a migrated table: adding a test-only table here would change
        // sqlite_schema and correctly invalidate the migration fingerprint.
        let recipe_id =
            crate::encode_id(std::num::NonZeroU64::new(1).expect("nonzero synthetic recipe ID"));
        source
            .execute(
                "INSERT INTO recipes (id, title) VALUES (?1, 'persisted')",
                [recipe_id.as_slice()],
            )
            .expect("insert synthetic restart marker");
        let first_barrier = BackupBarrier::new();
        let initial_attachments = AttachmentStore::new_with_barrier(
            root.join("initial-attachments"),
            first_barrier.clone(),
        )
        .expect("initial attachments");
        let first_profile =
            ProfileGenerationStore::new(root.join("profile"), first_barrier.clone())
                .expect("initial profile");
        let unit_of_work = std::sync::Arc::new(
            crate::SqliteUnitOfWorkFactory::from_connection_with_barrier(source, first_barrier)
                .expect("create initial UOW"),
        );
        let port = SqliteBackupPort::new(unit_of_work, first_profile, &initial_attachments)
            .expect("adopt first profile generation");
        drop(port);
        drop(initial_attachments);

        // Simulate a restart with a fresh process-local barrier. The bootstrap
        // database path intentionally does not exist; the persisted pointer
        // must select the already active generation instead.
        let second_barrier = BackupBarrier::new();
        let second_profile = ProfileGenerationStore::new(root.join("profile"), second_barrier)
            .expect("reopen profile store");
        let restarted = SqliteBackupPort::open(
            second_profile,
            root.join("missing-initial.sqlite"),
            root.join("missing-initial-attachments"),
        )
        .expect("open persisted active generation after restart");
        let backup_parent = root.join("restart-backups");
        fs::create_dir(&backup_parent).expect("create restart backup parent");
        let mut use_cases = krecipes_application::backup::BackupUseCases::new(restarted);
        let summary = use_cases
            .create_backup(&backup_parent)
            .expect("backup after restart");
        let snapshot = Connection::open_with_flags(
            summary.location.join("database.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("open restarted profile snapshot");
        let marker: String = snapshot
            .query_row(
                "SELECT title FROM recipes WHERE id = ?1",
                [recipe_id.as_slice()],
                |row| row.get(0),
            )
            .expect("verify persisted active generation");
        assert_eq!(marker, "persisted");
        drop(snapshot);
        drop(use_cases);
        fs::remove_dir_all(root).expect("remove test directory");
    }

    #[test]
    fn pointer_publication_never_replaces_an_existing_sequence_record() {
        let root = temporary_directory("pointer-no-replace");
        let source = migrated_database(&root.join("source.sqlite"));
        let barrier = BackupBarrier::new();
        let attachments =
            AttachmentStore::new_with_barrier(root.join("attachments"), barrier.clone())
                .expect("attachment store");
        let profile = ProfileGenerationStore::new(root.join("profile"), barrier.clone())
            .expect("profile store");
        let active = profile
            .adopt_current_profile(&source, &attachments)
            .expect("adopt profile");
        let pointer_path = root.join("profile/active-generation/pointer-00000000000000000001.json");
        let before = fs::read(&pointer_path).expect("read original pointer");

        let result = profile.publish_pointer_unlocked(1, &active.generation_id);
        assert!(
            result.is_err(),
            "an existing sequence must never be replaced"
        );
        assert_eq!(
            fs::read(&pointer_path).expect("re-read original pointer"),
            before
        );
        drop(source);
        fs::remove_dir_all(root).expect("remove test directory");
    }

    #[test]
    fn injected_failure_before_restore_pointer_keeps_previous_generation_active() {
        let root = temporary_directory("restore-pointer-failure");
        let source = migrated_database(&root.join("source.sqlite"));
        source
            .execute_batch("CREATE TABLE recovery_probe(value TEXT NOT NULL);")
            .expect("probe table");
        source
            .execute("INSERT INTO recovery_probe(value) VALUES ('before')", [])
            .expect("initial row");
        let barrier = BackupBarrier::new();
        let attachments =
            AttachmentStore::new_with_barrier(root.join("attachments"), barrier.clone())
                .expect("attachment store");
        let profile = ProfileGenerationStore::new(root.join("profile"), barrier.clone())
            .expect("profile store");
        let first = profile
            .adopt_current_profile(&source, &attachments)
            .expect("adopt profile");
        let backup_parent = root.join("backups");
        fs::create_dir(&backup_parent).expect("backup parent");
        let backup = BackupManager::new(&barrier, &attachments)
            .create_backup(&source, &backup_parent)
            .expect("create second generation source");

        let result = profile.activate_restore_unlocked_with_hook(&backup.location, |stage| {
            if stage == RestoreStage::BeforePointerPublish {
                return Err(BackupError::Invalid(
                    "synthetic pointer publication failure",
                ));
            }
            Ok(())
        });
        assert!(result.is_err());
        let after = profile
            .active_generation_unlocked()
            .expect("read active generation")
            .expect("prior active generation remains selected");
        assert_eq!(after.generation_id, first.generation_id);
        let pointer_directory = root.join("profile/active-generation");
        assert_eq!(
            fs::read_dir(pointer_directory)
                .expect("list pointer records")
                .count(),
            1
        );
        drop(source);
        fs::remove_dir_all(root).expect("remove test directory");
    }

    #[test]
    fn compensation_publishes_a_later_pointer_without_rewriting_history() {
        let root = temporary_directory("pointer-compensation");
        let source = migrated_database(&root.join("source.sqlite"));
        let barrier = BackupBarrier::new();
        let attachments =
            AttachmentStore::new_with_barrier(root.join("attachments"), barrier.clone())
                .expect("attachment store");
        let profile = ProfileGenerationStore::new(root.join("profile"), barrier.clone())
            .expect("profile store");
        let first = profile
            .adopt_current_profile(&source, &attachments)
            .expect("adopt first generation");
        let backup_parent = root.join("backups");
        fs::create_dir(&backup_parent).expect("backup parent");
        let backup = BackupManager::new(&barrier, &attachments)
            .create_backup(&source, &backup_parent)
            .expect("create second generation source");
        let second = profile
            .activate_restore(&backup.location)
            .expect("activate second generation");

        profile
            .publish_next_pointer_unlocked(&first.generation_id)
            .expect("append compensating pointer");
        let selected = profile
            .active_generation_unlocked()
            .expect("read active generation")
            .expect("compensating pointer resolves");
        assert_eq!(selected.generation_id, first.generation_id);
        assert!(selected.sequence > second.sequence);
        assert_eq!(
            fs::read_dir(root.join("profile/active-generation"))
                .expect("list pointer records")
                .count(),
            3
        );
        drop(source);
        fs::remove_dir_all(root).expect("remove test directory");
    }

    #[test]
    fn injected_failure_before_publish_removes_only_owned_staging_directory() {
        let root = temporary_directory("failure");
        let db_path = root.join("source.sqlite");
        let connection = migrated_database(&db_path);
        let barrier = BackupBarrier::new();
        let attachment_store =
            AttachmentStore::new_with_barrier(root.join("objects"), barrier.clone())
                .expect("attachment store");
        let destination = root.join("backups");
        fs::create_dir(&destination).expect("destination");
        let manager = BackupManager::new(&barrier, &attachment_store);
        for failure_stage in [
            BackupStage::SnapshotComplete,
            BackupStage::AttachmentsComplete,
            BackupStage::MetadataComplete,
            BackupStage::BeforePublish,
        ] {
            let result = manager.create_backup_unlocked(&connection, &destination, |stage| {
                if stage == failure_stage {
                    return Err(BackupError::Invalid("synthetic injected failure"));
                }
                Ok(())
            });
            assert!(result.is_err());
            assert_eq!(
                fs::read_dir(&destination)
                    .expect("list destination")
                    .count(),
                0,
                "failed staging must not publish a completed generation"
            );
        }
        drop(connection);
        fs::remove_dir_all(root).expect("remove test directory");
    }
}
