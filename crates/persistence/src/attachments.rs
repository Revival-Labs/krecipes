/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{params, Connection, TransactionBehavior};
use sha2::{Digest, Sha256};

use crate::{encode_id, verify_connection, PersistenceError};

static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Verified metadata for one immutable, content-addressed attachment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentDescriptor {
    /// SHA-256 digest of the complete payload.
    pub sha256: [u8; 32],
    /// Exact payload length in bytes.
    pub byte_length: u64,
    /// Validated media type recorded alongside the content digest.
    pub media_type: String,
}

/// Stores immutable payloads outside SQLite and registers recipe references.
///
/// File paths are derived only from SHA-256; user-supplied names are never
/// interpreted as path components. The store intentionally exposes no delete
/// or garbage-collection operation.
#[derive(Debug, Clone)]
pub struct AttachmentStore {
    root: PathBuf,
}

impl AttachmentStore {
    /// Create the store directory if it does not exist.
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, PersistenceError> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        ensure_real_directory(&root)?;
        let parent = root
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        sync_directory(parent)?;
        sync_directory(&root)?;
        Ok(Self { root })
    }

    /// Return the storage root for diagnostics and profile wiring.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Atomically publish verified bytes under their immutable SHA-256 path.
    pub fn put_bytes(
        &self,
        bytes: &[u8],
        media_type: &str,
    ) -> Result<AttachmentDescriptor, PersistenceError> {
        self.put_reader(std::io::Cursor::new(bytes), media_type)
    }

    /// Stream a large attachment to a staging file, hash it incrementally and
    /// publish it without holding the entire payload in memory.
    pub fn put_reader<R: Read>(
        &self,
        mut reader: R,
        media_type: &str,
    ) -> Result<AttachmentDescriptor, PersistenceError> {
        validate_media_type(media_type)?;
        let sequence = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
        let staging = self
            .root
            .join(format!(".stage-{}-{sequence}", std::process::id()));
        let result = self.stage_reader_and_publish(&mut reader, &staging, media_type);
        if result.is_err() {
            let _ = fs::remove_file(&staging);
        }
        result
    }

    /// Register a previously published file and link it to a recipe in one
    /// SQLite transaction. A DB failure leaves the immutable file untouched.
    pub fn register_for_recipe(
        &self,
        connection: &mut Connection,
        recipe_id: std::num::NonZeroU64,
        descriptor: &AttachmentDescriptor,
        position: u32,
        role: &str,
        alt_text: Option<&str>,
    ) -> Result<(), PersistenceError> {
        validate_media_type(&descriptor.media_type)?;
        if !matches!(role, "image" | "document" | "other") {
            return Err(PersistenceError::InvalidValue(
                "unsupported attachment role",
            ));
        }
        let byte_length = i64::try_from(descriptor.byte_length).map_err(|_| {
            PersistenceError::InvalidValue("attachment length exceeds SQLite range")
        })?;
        let path = self.path_for_digest(&descriptor.sha256);
        verify_file(&path, &descriptor.sha256, descriptor.byte_length)?;
        verify_connection(connection)?;

        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute(
            "INSERT INTO attachments (sha256, byte_length, media_type) \
             VALUES (?1, ?2, ?3) ON CONFLICT(sha256) DO NOTHING",
            params![
                descriptor.sha256.as_slice(),
                byte_length,
                descriptor.media_type
            ],
        )?;

        let stored: (i64, String) = transaction.query_row(
            "SELECT byte_length, media_type FROM attachments WHERE sha256 = ?1",
            [descriptor.sha256.as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if stored.0 != byte_length || stored.1 != descriptor.media_type {
            return Err(PersistenceError::Integrity(
                "existing attachment metadata conflicts with the verified content digest".into(),
            ));
        }

        transaction.execute(
            "INSERT INTO recipe_attachments \
             (recipe_id, attachment_sha256, position, role, alt_text) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                encode_id(recipe_id).as_slice(),
                descriptor.sha256.as_slice(),
                i64::from(position),
                role,
                alt_text
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }

    fn stage_reader_and_publish<R: Read>(
        &self,
        reader: &mut R,
        staging: &Path,
        media_type: &str,
    ) -> Result<AttachmentDescriptor, PersistenceError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(staging)?;
        let mut hasher = Sha256::new();
        let mut byte_length = 0_u64;
        let mut buffer = [0_u8; 64 * 1024];
        loop {
            let read = match reader.read(&mut buffer) {
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                result => result?,
            };
            if read == 0 {
                break;
            }
            byte_length = byte_length
                .checked_add(read as u64)
                .ok_or(PersistenceError::InvalidValue("attachment length overflow"))?;
            if byte_length > i64::MAX as u64 {
                return Err(PersistenceError::InvalidValue(
                    "attachment exceeds SQLite's signed length range",
                ));
            }
            file.write_all(&buffer[..read])?;
            hasher.update(&buffer[..read]);
        }
        file.sync_all()?;
        let mut permissions = file.metadata()?.permissions();
        permissions.set_readonly(true);
        file.set_permissions(permissions)?;
        file.sync_all()?;
        drop(file);

        let digest: [u8; 32] = hasher.finalize().into();
        let descriptor = AttachmentDescriptor {
            sha256: digest,
            byte_length,
            media_type: media_type.to_owned(),
        };
        verify_file(staging, &digest, byte_length)?;

        let destination = self.path_for_digest(&digest);
        let parent = destination.parent().ok_or(PersistenceError::InvalidValue(
            "content-addressed path has no parent directory",
        ))?;
        fs::create_dir_all(parent)?;
        ensure_real_directory(&self.root)?;
        ensure_real_directory(parent)?;
        // Persist both the newly created shard directory entry and the object
        // link. If either sync fails, the operation reports failure and never
        // registers a database reference.
        sync_directory(&self.root)?;
        sync_directory(parent)?;

        match fs::hard_link(staging, &destination) {
            Ok(()) => {
                fs::remove_file(staging)?;
                sync_directory(parent)?;
                sync_directory(&self.root)?;
                Ok(descriptor)
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                verify_file(&destination, &digest, byte_length)?;
                fs::remove_file(staging)?;
                sync_directory(parent)?;
                sync_directory(&self.root)?;
                Ok(descriptor)
            }
            Err(error) => Err(PersistenceError::Io(error)),
        }
    }

    fn path_for_digest(&self, digest: &[u8; 32]) -> PathBuf {
        let hex = hex_digest(digest);
        self.root.join(&hex[..2]).join(&hex[2..])
    }
}

fn validate_media_type(media_type: &str) -> Result<(), PersistenceError> {
    let mut parts = media_type.split('/');
    let valid = match (parts.next(), parts.next(), parts.next()) {
        (Some(top), Some(sub), None) => {
            !top.is_empty()
                && !sub.is_empty()
                && top.bytes().all(is_media_token)
                && sub.bytes().all(is_media_token)
        }
        _ => false,
    };
    if !valid {
        return Err(PersistenceError::InvalidValue(
            "media type must be a simple type/subtype token",
        ));
    }
    Ok(())
}

fn is_media_token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'!' | b'#' | b'$' | b'&' | b'^' | b'_' | b'.' | b'+' | b'-'
        )
}

fn hex_digest(digest: &[u8; 32]) -> String {
    let mut output = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn verify_file(
    path: &Path,
    expected_digest: &[u8; 32],
    expected_length: u64,
) -> Result<(), PersistenceError> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_file() {
        return Err(PersistenceError::Integrity(
            "content-addressed path is not a regular file".into(),
        ));
    }
    if !metadata.permissions().readonly() {
        return Err(PersistenceError::Integrity(
            "content-addressed attachment permissions are not immutable/read-only".into(),
        ));
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut length = 0_u64;
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = match file.read(&mut buffer) {
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if read == 0 {
            break;
        }
        length = length
            .checked_add(read as u64)
            .ok_or(PersistenceError::InvalidValue("attachment length overflow"))?;
        hasher.update(&buffer[..read]);
    }
    let actual_digest: [u8; 32] = hasher.finalize().into();
    if length != expected_length || &actual_digest != expected_digest {
        return Err(PersistenceError::Integrity(
            "content-addressed attachment failed length or SHA-256 verification".into(),
        ));
    }
    Ok(())
}

fn ensure_real_directory(path: &Path) -> Result<(), PersistenceError> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_dir() {
        return Err(PersistenceError::Integrity(format!(
            "attachment storage directory {} must not be a symlink or non-directory",
            path.display()
        )));
    }
    Ok(())
}

fn sync_directory(path: &Path) -> Result<(), PersistenceError> {
    File::open(path)?.sync_all()?;
    Ok(())
}
