/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
mod common;

use common::database;
use krecipes_persistence::{migrate_to_latest, run_migrations, Migration};

#[test]
fn each_supported_migration_path_is_repeatable_and_sequential() {
    let (_directory, mut connection) = database("paths");
    let first = Migration {
        id: "test_0001",
        from_version: 0,
        to_version: 1,
        sql: "CREATE TABLE path_one (id INTEGER PRIMARY KEY);",
    };
    let second = Migration {
        id: "test_0002",
        from_version: 1,
        to_version: 2,
        sql: "CREATE TABLE path_two (id INTEGER PRIMARY KEY);",
    };

    run_migrations(&mut connection, &[first]).expect("apply first supported path");
    let first_version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read first version");
    assert_eq!(first_version, 1);

    run_migrations(&mut connection, &[first, second]).expect("continue migration chain");
    run_migrations(&mut connection, &[first, second]).expect("re-running migrations is idempotent");

    let final_version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read final version");
    let ledger_rows: i64 = connection
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .expect("read ledger length");
    assert_eq!(final_version, 2);
    assert_eq!(ledger_rows, 2);
}

#[test]
fn catalogue_maintenance_migration_is_the_immutable_schema_version_three() {
    let (_directory, mut connection) = database("catalogue-version-three");
    migrate_to_latest(&mut connection).expect("apply the complete embedded migration chain");

    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read schema version");
    assert_eq!(version, 3);

    let migration: (String, i64, i64) = connection
        .query_row(
            "SELECT migration_id, from_version, to_version FROM schema_migrations WHERE to_version = 3",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("read immutable migration ledger entry");
    assert_eq!(migration, ("0003_catalogue_maintenance".to_owned(), 2, 3));

    let unit_alias_table: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'unit_aliases')",
            [],
            |row| row.get(0),
        )
        .expect("check unit alias table");
    assert!(unit_alias_table);
}
