/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{params, Connection, TransactionBehavior};
use sha2::{Digest, Sha256};

/// Maximum size of one managed attachment (aligned with the approved 100 MiB local-input ceiling).
pub const MAX_ATTACHMENT_BYTES: u64 = 100 * 1024 * 1024;

use crate::{encode_id, verify_connection, BackupBarrier, PersistenceError};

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
/// or garbage-collection operation. The same `BackupBarrier` must be shared with
/// the unit-of-work factory and backup manager for one profile.
#[derive(Debug, Clone)]
pub struct AttachmentStore {
    root: PathBuf,
    barrier: BackupBarrier,
}

impl AttachmentStore {
    /// Create the store directory with a private barrier for standalone use.
    /// Applications coordinating snapshots should use [`Self::new_with_barrier`].
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, PersistenceError> {
        Self::new_with_barrier(root, BackupBarrier::new())
    }

    /// Create the store using the profile's shared backup barrier.
    pub fn new_with_barrier(
        root: impl Into<PathBuf>,
        barrier: BackupBarrier,
    ) -> Result<Self, PersistenceError> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        ensure_real_directory(&root)?;
        let parent = root
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        sync_directory(parent)?;
        sync_directory(&root)?;
        Ok(Self { root, barrier })
    }

    /// Return the storage root for diagnostics and profile wiring.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Clone the shared profile barrier for coordinated persistence components.
    pub fn backup_barrier(&self) -> BackupBarrier {
        self.barrier.clone()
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
        let _mutation = self.barrier.read_guard()?;
        validate_media_type(media_type)?;
        let sequence = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
        let staging = self
            .root
            .join(format!(".stage-{}-{sequence}", std::process::id()));
        let mut staging_created = false;
        let result =
            self.stage_reader_and_publish(&mut reader, &staging, media_type, &mut staging_created);
        if result.is_err() && staging_created {
            match fs::remove_file(&staging) {
                Ok(()) => sync_directory(&self.root)?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(PersistenceError::Io(error)),
            }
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
        let _mutation = self.barrier.read_guard()?;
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
        staging_created: &mut bool,
    ) -> Result<AttachmentDescriptor, PersistenceError> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(staging)?;
        *staging_created = true;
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
            byte_length = next_attachment_length(byte_length, read)?;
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
        return Err(PersistenceError::Integrity(
            "attachment storage directory must not be a symlink or non-directory".into(),
        ));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        let checked = fs::symlink_metadata(path)?;
        if checked.permissions().mode() & 0o077 != 0 {
            return Err(PersistenceError::Integrity(
                "attachment directory permissions are not private".into(),
            ));
        }
    }
    Ok(())
}

fn next_attachment_length(current: u64, read: usize) -> Result<u64, PersistenceError> {
    let chunk_length = u64::try_from(read)
        .map_err(|_| PersistenceError::InvalidValue("attachment length overflow"))?;
    let next = current
        .checked_add(chunk_length)
        .ok_or(PersistenceError::InvalidValue("attachment length overflow"))?;
    if next > MAX_ATTACHMENT_BYTES {
        return Err(PersistenceError::InvalidValue(
            "attachment exceeds the 100 MiB local-file limit",
        ));
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::{next_attachment_length, MAX_ATTACHMENT_BYTES};

    #[test]
    fn attachment_size_limit_is_checked_before_writing_the_next_chunk() {
        assert_eq!(
            next_attachment_length(MAX_ATTACHMENT_BYTES - 1, 1).unwrap(),
            MAX_ATTACHMENT_BYTES
        );
        assert!(next_attachment_length(MAX_ATTACHMENT_BYTES, 1).is_err());
        assert!(next_attachment_length(u64::MAX, 1).is_err());
    }

    #[test]
    fn exclusive_staging_collision_preserves_the_preexisting_file() {
        use super::AttachmentStore;
        use std::fs;
        use std::io::Cursor;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let parent = std::env::temp_dir().join(format!(
            "krecipes-staging-collision-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&parent).expect("create synthetic parent");
        let store = AttachmentStore::new(parent.join("objects")).expect("create store");
        let staging = store.root().join(".stage-preexisting");
        fs::write(&staging, b"pre-existing synthetic sentinel").expect("create sentinel");

        let mut created = false;
        let mut reader = Cursor::new(b"replacement payload");
        let result = store.stage_reader_and_publish(
            &mut reader,
            &staging,
            "application/octet-stream",
            &mut created,
        );

        assert!(result.is_err());
        assert!(!created);
        assert_eq!(
            fs::read(&staging).expect("preserved sentinel"),
            b"pre-existing synthetic sentinel"
        );
        fs::remove_dir_all(parent).expect("remove synthetic test directory");
    }
}

fn sync_directory(path: &Path) -> Result<(), PersistenceError> {
    File::open(path)?.sync_all()?;
    Ok(())
}
