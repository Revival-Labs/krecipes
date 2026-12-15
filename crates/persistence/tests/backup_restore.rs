// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::{id, migrated_database, TempDirectory};
use krecipes_persistence::{
    open_database, AttachmentStore, BackupBarrier, BackupManager, ProfileGenerationStore,
};
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::fs;

fn backup_manager<'a>(
    barrier: &'a BackupBarrier,
    attachments: &'a AttachmentStore,
) -> BackupManager<'a> {
    BackupManager::new(barrier, attachments)
}

fn create_probe_table(connection: &Connection) {
    connection
        .execute_batch("CREATE TABLE backup_probe (value TEXT NOT NULL PRIMARY KEY);")
        .expect("create synthetic backup probe table");
}

#[test]
fn online_backup_of_open_wal_database_contains_only_committed_rows() {
    let (database_directory, source) = migrated_database("online-backup-consistency");
    let database_path = database_directory.path().join("test.sqlite");
    create_probe_table(&source);
    source
        .execute("INSERT INTO backup_probe (value) VALUES ('committed')", [])
        .expect("insert committed synthetic row");

    let mut concurrent_writer = open_database(&database_path).expect("open concurrent WAL writer");
    let uncommitted = concurrent_writer
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .expect("begin synthetic write transaction");
    uncommitted
        .execute(
            "INSERT INTO backup_probe (value) VALUES ('uncommitted')",
            [],
        )
        .expect("insert uncommitted synthetic row");

    let root = TempDirectory::new("online-backup-output");
    let destination = root.path().join("backups");
    fs::create_dir(&destination).expect("create backup destination");
    let barrier = BackupBarrier::new();
    let attachments =
        AttachmentStore::new_with_barrier(root.path().join("attachments"), barrier.clone())
            .expect("create attachment store");

    let summary = backup_manager(&barrier, &attachments)
        .create_backup(&source, &destination)
        .expect("create online backup while another connection has an open transaction");
    let preview = backup_manager(&barrier, &attachments)
        .preview_restore(&summary.location)
        .expect("verify completed backup");
    assert_eq!(
        preview.manifest.schema_version,
        krecipes_persistence::SCHEMA_VERSION
    );

    let snapshot = Connection::open_with_flags(
        summary.location.join("database.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .expect("open read-only snapshot");
    let values: Vec<String> = {
        let mut statement = snapshot
            .prepare("SELECT value FROM backup_probe ORDER BY value")
            .expect("prepare synthetic snapshot query");
        statement
            .query_map([], |row| row.get(0))
            .expect("query snapshot")
            .collect::<Result<Vec<_>, _>>()
            .expect("collect snapshot rows")
    };
    assert_eq!(values, vec!["committed"]);
    drop(snapshot);
    drop(uncommitted);
    drop(concurrent_writer);
}

#[test]
fn backup_contains_only_database_referenced_verified_attachments() {
    let (database_directory, mut connection) = migrated_database("backup-attachment-inventory");
    let root = TempDirectory::new("backup-attachment-output");
    let barrier = BackupBarrier::new();
    let attachments =
        AttachmentStore::new_with_barrier(root.path().join("attachment-store"), barrier.clone())
            .expect("create attachment store");
    let recipe_id = 77_u64;
    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, 'synthetic backup recipe')",
            [id(recipe_id).as_slice()],
        )
        .expect("insert synthetic recipe");
    let payload = b"synthetic attachment payload";
    let descriptor = attachments
        .put_bytes(payload, "image/png")
        .expect("publish synthetic attachment");
    attachments
        .register_for_recipe(
            &mut connection,
            std::num::NonZeroU64::new(recipe_id).expect("nonzero synthetic ID"),
            &descriptor,
            0,
            "image",
            Some("synthetic alt text"),
        )
        .expect("register synthetic attachment");

    // An unreferenced content-addressed object is not included in the backup.
    let orphan = attachments
        .put_bytes(b"orphan synthetic attachment", "application/octet-stream")
        .expect("publish unreferenced synthetic attachment");
    let destination = root.path().join("backups");
    fs::create_dir(&destination).expect("create backup destination");
    let summary = backup_manager(&barrier, &attachments)
        .create_backup(&connection, &destination)
        .expect("create backup with attachments");
    let preview = backup_manager(&barrier, &attachments)
        .preview_restore(&summary.location)
        .expect("preview attachment backup");

    assert_eq!(preview.manifest.attachments.len(), 1);
    assert_eq!(
        preview.manifest.attachments[0].sha256,
        hex(&descriptor.sha256)
    );
    assert_ne!(preview.manifest.attachments[0].sha256, hex(&orphan.sha256));
    assert_eq!(
        fs::read(
            summary
                .location
                .join("attachments")
                .join(hex(&descriptor.sha256))
        )
        .expect("read backup attachment"),
        payload
    );
    drop(connection);
    drop(database_directory);
}

#[test]
fn preview_rejects_unexpected_files_and_checksum_tampering() {
    let (_database_directory, connection) = migrated_database("backup-tamper-preview");
    let root = TempDirectory::new("backup-tamper-output");
    let barrier = BackupBarrier::new();
    let attachments =
        AttachmentStore::new_with_barrier(root.path().join("attachments"), barrier.clone())
            .expect("create attachment store");
    let destination = root.path().join("backups");
    fs::create_dir(&destination).expect("create backup destination");
    let summary = backup_manager(&barrier, &attachments)
        .create_backup(&connection, &destination)
        .expect("create valid backup");

    fs::write(
        summary.location.join("unexpected.txt"),
        b"not part of generation",
    )
    .expect("add synthetic unexpected file");
    assert!(backup_manager(&barrier, &attachments)
        .preview_restore(&summary.location)
        .is_err());
    fs::remove_file(summary.location.join("unexpected.txt"))
        .expect("remove synthetic unexpected file");

    let database_path = summary.location.join("database.sqlite");
    let mut permissions = fs::metadata(&database_path)
        .expect("database metadata")
        .permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&database_path, permissions).expect("make synthetic backup writable");
    let mut tampered = fs::read(&database_path).expect("read synthetic database");
    let last = tampered.last_mut().expect("SQLite file is not empty");
    *last ^= 0x5a;
    fs::write(&database_path, tampered).expect("tamper synthetic database bytes");
    assert!(backup_manager(&barrier, &attachments)
        .preview_restore(&summary.location)
        .is_err());
}

#[test]
fn restore_to_copy_does_not_change_active_pointer_and_activation_can_roll_back() {
    let (database_directory, source) = migrated_database("profile-generation-source");
    create_probe_table(&source);
    source
        .execute(
            "INSERT INTO backup_probe (value) VALUES ('generation-one')",
            [],
        )
        .expect("insert initial synthetic profile row");

    let root = TempDirectory::new("profile-generation-output");
    let barrier = BackupBarrier::new();
    let attachments =
        AttachmentStore::new_with_barrier(root.path().join("source-attachments"), barrier.clone())
            .expect("create source attachment store");
    let profile = ProfileGenerationStore::new(root.path().join("profile"), barrier.clone())
        .expect("create profile generation store");

    let original_active = profile
        .adopt_current_profile(&source, &attachments)
        .expect("adopt existing active profile into the generation layout");

    let backup_destination = root.path().join("external-backups");
    fs::create_dir(&backup_destination).expect("create external backup destination");
    let manager = backup_manager(&barrier, &attachments);
    let before_copy = manager
        .create_backup(&source, &backup_destination)
        .expect("create source backup");
    let copy_directory = root.path().join("restore-copies");
    fs::create_dir(&copy_directory).expect("create restore-to-copy destination");
    let restored_copy = manager
        .restore_to_copy(&before_copy.location, &copy_directory)
        .expect("restore-to-copy into a new independent generation");
    assert!(restored_copy.location.is_dir());
    assert!(manager.preview_restore(&restored_copy.location).is_ok());
    assert_eq!(
        profile
            .active_generation()
            .expect("read active pointer")
            .unwrap(),
        original_active
    );

    source
        .execute(
            "INSERT INTO backup_probe (value) VALUES ('generation-two')",
            [],
        )
        .expect("insert second synthetic profile row");
    let second_backup = manager
        .create_backup(&source, &backup_destination)
        .expect("create second generation backup");
    let activated = profile
        .activate_restore(&second_backup.location)
        .expect("activate verified restore generation");
    assert_ne!(activated.generation_id, original_active.generation_id);
    assert!(activated.sequence > original_active.sequence);

    let rolled_back = profile.rollback().expect("publish rollback pointer");
    assert_eq!(rolled_back.generation_id, original_active.generation_id);
    assert!(rolled_back.sequence > activated.sequence);

    let generations = root.path().join("profile").join("generations");
    assert_eq!(
        fs::read_dir(generations)
            .expect("list retained generations")
            .count(),
        2
    );
    let pointers = root.path().join("profile").join("active-generation");
    assert_eq!(
        fs::read_dir(pointers)
            .expect("list immutable pointer history")
            .count(),
        3
    );
    assert!(
        fs::read_dir(root.path().join("profile").join("recovery-backups"))
            .expect("list protective backups")
            .count()
            >= 2
    );
    drop(source);
    drop(database_directory);
}

#[test]
fn failed_restore_preview_does_not_modify_source_generation() {
    let (_database_directory, source) = migrated_database("restore-source-immutable");
    let root = TempDirectory::new("restore-source-immutable-output");
    let barrier = BackupBarrier::new();
    let attachments =
        AttachmentStore::new_with_barrier(root.path().join("attachments"), barrier.clone())
            .expect("create attachment store");
    let destination = root.path().join("backups");
    fs::create_dir(&destination).expect("create backup destination");
    let summary = backup_manager(&barrier, &attachments)
        .create_backup(&source, &destination)
        .expect("create valid backup");
    let database_before = fs::read(summary.location.join("database.sqlite"))
        .expect("capture synthetic backup database bytes");
    let manifest_before =
        fs::read(summary.location.join("manifest.json")).expect("capture synthetic manifest bytes");

    assert!(backup_manager(&barrier, &attachments)
        .preview_restore(&summary.location)
        .is_ok());
    assert_eq!(
        fs::read(summary.location.join("database.sqlite")).expect("re-read database"),
        database_before
    );
    assert_eq!(
        fs::read(summary.location.join("manifest.json")).expect("re-read manifest"),
        manifest_before
    );
}

fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
