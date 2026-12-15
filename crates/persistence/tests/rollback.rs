/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
mod common;

use common::database;
use krecipes_persistence::{run_migrations, Migration};

#[test]
fn a_mid_migration_failure_rolls_back_schema_ledger_and_user_version() {
    let (_directory, mut connection) = database("rollback");
    let failing = Migration {
        id: "test_failure_0001",
        from_version: 0,
        to_version: 1,
        sql: "CREATE TABLE should_rollback (id INTEGER PRIMARY KEY); \
              INSERT INTO missing_table (id) VALUES (1);",
    };

    assert!(run_migrations(&mut connection, &[failing]).is_err());

    let user_version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read user version after rollback");
    let table_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='should_rollback')",
            [],
            |row| row.get(0),
        )
        .expect("check rollback table");
    let ledger_rows: i64 = connection
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .expect("read ledger after rollback");

    assert_eq!(user_version, 0);
    assert!(!table_exists);
    assert_eq!(ledger_rows, 0);
}
