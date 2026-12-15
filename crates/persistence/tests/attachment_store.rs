/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
mod common;

use common::{id, migrated_database, TempDirectory};
use krecipes_persistence::{AttachmentStore, PersistenceError, MAX_ATTACHMENT_BYTES};
use std::fs;

#[test]
fn attachment_content_is_immutable_deduplicated_and_linked_in_sqlite() {
    let (_database_directory, mut connection) = migrated_database("attachment-db");
    let store_directory = TempDirectory::new("attachment-files");
    let store = AttachmentStore::new(store_directory.path().join("objects"))
        .expect("create attachment store");
    let content = b"synthetic attachment bytes";
    let first = store
        .put_bytes(content, "image/png")
        .expect("publish attachment");
    let duplicate = store
        .put_bytes(content, "image/png")
        .expect("deduplicate identical content");
    assert_eq!(first, duplicate);

    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, 'attachment test')",
            [id(77).as_slice()],
        )
        .expect("insert synthetic recipe");
    store
        .register_for_recipe(
            &mut connection,
            std::num::NonZeroU64::new(77).expect("non-zero ID"),
            &first,
            0,
            "image",
            Some("synthetic image"),
        )
        .expect("register recipe attachment");

    let metadata: (i64, String) = connection
        .query_row(
            "SELECT byte_length, media_type FROM attachments WHERE sha256 = ?1",
            [first.sha256.as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read attachment metadata");
    assert_eq!(metadata.0, content.len() as i64);
    assert_eq!(metadata.1, "image/png");

    connection
        .execute("DELETE FROM recipes WHERE id = ?1", [id(77).as_slice()])
        .expect("delete recipe aggregate");
    let payload_count: i64 = connection
        .query_row("SELECT COUNT(*) FROM attachments", [], |row| row.get(0))
        .expect("count attachment metadata");
    assert_eq!(
        payload_count, 1,
        "recipe deletion never garbage-collects shared bytes"
    );
}

#[test]
fn attachment_path_is_digest_derived_and_tampering_is_detected() {
    let store_directory = TempDirectory::new("attachment-integrity");
    let store = AttachmentStore::new(store_directory.path().join("objects"))
        .expect("create attachment store");
    let descriptor = store
        .put_bytes(b"first synthetic payload", "application/octet-stream")
        .expect("publish attachment");
    let root = store.root();
    let mut hex = String::new();
    for byte in descriptor.sha256 {
        use std::fmt::Write as _;
        write!(hex, "{byte:02x}").expect("format digest");
    }
    let path = root.join(&hex[..2]).join(&hex[2..]);
    assert!(path.exists());

    let mut permissions = fs::metadata(&path).expect("read metadata").permissions();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let mode = permissions.mode();
        permissions.set_mode(mode | 0o200);
    }

    #[cfg(not(unix))]
    permissions.set_readonly(false);

    fs::set_permissions(&path, permissions).expect("make test payload writable");

    let result = store.put_bytes(b"first synthetic payload", "application/octet-stream");
    assert!(matches!(result, Err(PersistenceError::Integrity(_))));
    fs::write(&path, b"tampered synthetic payload").expect("tamper synthetic payload");
    let tampered = store.put_bytes(b"first synthetic payload", "application/octet-stream");
    assert!(matches!(tampered, Err(PersistenceError::Integrity(_))));
}

#[test]
fn media_type_is_validated_before_writing() {
    let store_directory = TempDirectory::new("attachment-media-type");
    let store = AttachmentStore::new(store_directory.path().join("objects"))
        .expect("create attachment store");
    assert!(store.put_bytes(b"payload", "../etc/passwd").is_err());
}

#[test]
fn large_attachment_reader_is_streamed_into_the_content_addressed_store() {
    let store_directory = TempDirectory::new("attachment-stream");
    let store = AttachmentStore::new(store_directory.path().join("objects"))
        .expect("create attachment store");
    let payload = vec![0x5a_u8; 2 * 1024 * 1024 + 17];
    let descriptor = store
        .put_reader(
            std::io::Cursor::new(payload.as_slice()),
            "application/octet-stream",
        )
        .expect("stream synthetic large attachment");
    assert_eq!(descriptor.byte_length, payload.len() as u64);
    let mut hex = String::new();
    for byte in descriptor.sha256 {
        use std::fmt::Write as _;
        write!(hex, "{byte:02x}").expect("format digest");
    }
    let stored = fs::read(store.root().join(&hex[..2]).join(&hex[2..]))
        .expect("read content-addressed payload");
    assert_eq!(stored, payload);
}

#[cfg(unix)]
#[test]
fn attachment_store_uses_private_directory_and_read_only_owner_file_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let parent = TempDirectory::new("attachment-private-permissions");
    let store = AttachmentStore::new(parent.path().join("objects")).expect("create private store");
    let descriptor = store
        .put_bytes(b"synthetic private bytes", "application/octet-stream")
        .expect("publish synthetic attachment");
    let root_mode = fs::metadata(store.root())
        .expect("root metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(root_mode, 0o700);

    let mut hex = String::new();
    for byte in descriptor.sha256 {
        use std::fmt::Write as _;
        write!(hex, "{byte:02x}").expect("format digest");
    }
    let payload = store.root().join(&hex[..2]).join(&hex[2..]);
    let payload_mode = fs::metadata(payload)
        .expect("payload metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(payload_mode, 0o400);
}

#[test]
fn failed_attachment_stream_removes_its_staging_file() {
    use std::io::{self, Read};

    struct FailingReader(bool);
    impl Read for FailingReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.0 {
                return Err(io::Error::other("synthetic read failure"));
            }
            self.0 = true;
            let bytes = b"synthetic";
            buffer[..bytes.len()].copy_from_slice(bytes);
            Ok(bytes.len())
        }
    }

    let parent = TempDirectory::new("attachment-stage-cleanup");
    let store = AttachmentStore::new(parent.path().join("objects")).expect("create private store");
    let result = store.put_reader(FailingReader(false), "application/octet-stream");
    assert!(result.is_err());
    assert_eq!(
        fs::read_dir(store.root())
            .expect("list staging root")
            .count(),
        0
    );
}

#[test]
fn attachment_size_ceiling_is_exported_and_stable() {
    assert_eq!(MAX_ATTACHMENT_BYTES, 100 * 1024 * 1024);
}

#[cfg(unix)]
#[test]
fn attachment_store_rejects_symlinked_root_and_digest_shard_directories() {
    use std::os::unix::fs::symlink;

    let parent = TempDirectory::new("attachment-symlink");
    let real_root = parent.path().join("real-objects");
    fs::create_dir_all(&real_root).expect("create real store directory");
    let linked_root = parent.path().join("linked-objects");
    symlink(&real_root, &linked_root).expect("create synthetic symlinked root");
    assert!(AttachmentStore::new(&linked_root).is_err());

    let store_root = parent.path().join("store");
    let store = AttachmentStore::new(&store_root).expect("create normal store");
    let digest = {
        use sha2::{Digest, Sha256};
        let bytes = b"payload for symlink shard test";
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        digest
    };
    let mut hex = String::new();
    for byte in digest {
        use std::fmt::Write as _;
        write!(hex, "{byte:02x}").expect("format digest");
    }
    let outside = parent.path().join("outside");
    fs::create_dir_all(&outside).expect("create outside directory");
    symlink(&outside, store_root.join(&hex[..2])).expect("create synthetic shard symlink");
    assert!(store
        .put_bytes(
            b"payload for symlink shard test",
            "application/octet-stream"
        )
        .is_err());
}
