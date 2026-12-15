/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
mod common;

use common::database;
use krecipes_persistence::{run_migrations, Migration};

fn first_migration(sql: &'static str) -> Migration<'static> {
    Migration {
        id: "integrity_0001",
        from_version: 0,
        to_version: 1,
        sql,
    }
}

#[test]
fn changed_source_checksum_is_rejected_without_database_changes() {
    let (_directory, mut connection) = database("checksum");
    let original = first_migration("CREATE TABLE immutable_source (id INTEGER PRIMARY KEY);");
    run_migrations(&mut connection, &[original]).expect("apply original migration");

    let changed =
        first_migration("CREATE TABLE immutable_source (id INTEGER PRIMARY KEY, changed TEXT);");
    let result = run_migrations(&mut connection, &[changed]);
    assert!(result.is_err(), "changed migration bytes must be rejected");

    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read user version");
    let column_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('immutable_source')",
            [],
            |row| row.get(0),
        )
        .expect("read original table columns");
    assert_eq!(version, 1);
    assert_eq!(column_count, 1, "existing schema must remain untouched");
}

#[test]
fn unknown_newer_schema_is_rejected_without_rewriting_it() {
    let (_directory, mut connection) = database("newer-schema");
    let migration = first_migration("CREATE TABLE supported (id INTEGER PRIMARY KEY);");
    run_migrations(&mut connection, &[migration]).expect("apply supported migration");
    connection
        .execute_batch("PRAGMA user_version = 99;")
        .expect("simulate a newer schema version");

    assert!(run_migrations(&mut connection, &[migration]).is_err());
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read unchanged newer version");
    assert_eq!(version, 99);
}

#[test]
fn corrupted_ledger_checksum_is_rejected_without_advancing_schema() {
    let (_directory, mut connection) = database("corrupt-ledger");
    let migration = first_migration("CREATE TABLE ledger_target (id INTEGER PRIMARY KEY);");
    run_migrations(&mut connection, &[migration]).expect("apply migration");
    connection
        .execute_batch(
            "DROP TRIGGER schema_migrations_reject_update; \
             UPDATE schema_migrations SET checksum = zeroblob(32) WHERE migration_id = 'integrity_0001'; \
             CREATE TRIGGER schema_migrations_reject_update BEFORE UPDATE ON schema_migrations BEGIN SELECT RAISE(ABORT, 'immutable'); END;",
        )
        .expect("corrupt synthetic checksum after explicitly disabling the immutability guard");

    assert!(run_migrations(&mut connection, &[migration]).is_err());
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read version after rejected preflight");
    assert_eq!(version, 1);
}

#[test]
fn invalid_gapped_or_reordered_chain_is_rejected_before_ledger_creation() {
    let (_directory, mut connection) = database("invalid-chain");
    let gap = Migration {
        id: "gapped_0002",
        from_version: 1,
        to_version: 2,
        sql: "CREATE TABLE gap (id INTEGER PRIMARY KEY);",
    };
    assert!(run_migrations(&mut connection, &[gap]).is_err());

    let ledger_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='schema_migrations')",
            [],
            |row| row.get(0),
        )
        .expect("inspect database after invalid chain");
    assert!(
        !ledger_exists,
        "chain validation must precede all DB changes"
    );
}

#[test]
fn unknown_untracked_schema_without_ledger_is_not_assumed_to_be_fresh() {
    let (_directory, mut connection) = database("untracked");
    connection
        .execute_batch("CREATE TABLE user_table (id INTEGER PRIMARY KEY);")
        .expect("create untracked synthetic table");
    let migration = first_migration("CREATE TABLE another_table (id INTEGER PRIMARY KEY);");
    assert!(run_migrations(&mut connection, &[migration]).is_err());

    let still_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='user_table')",
            [],
            |row| row.get(0),
        )
        .expect("verify untouched user table");
    assert!(still_exists);
}

#[test]
fn applied_migration_ledger_rows_are_immutable() {
    let (_directory, mut connection) = database("immutable-ledger");
    let migration = first_migration("CREATE TABLE immutable_target (id INTEGER PRIMARY KEY);");
    run_migrations(&mut connection, &[migration]).expect("apply migration");

    assert!(connection
        .execute(
            "UPDATE schema_migrations SET migration_id = 'rewritten'",
            []
        )
        .is_err());
    assert!(connection
        .execute("DELETE FROM schema_migrations", [])
        .is_err());
}

#[test]
fn an_empty_ledger_does_not_make_an_existing_schema_look_fresh() {
    let (_directory, mut connection) = database("ledger-with-untracked-schema");
    connection
        .execute_batch(
            "CREATE TABLE schema_migrations (\
                migration_id TEXT NOT NULL PRIMARY KEY,\
                from_version INTEGER NOT NULL,\
                to_version INTEGER NOT NULL UNIQUE,\
                checksum BLOB NOT NULL,\
                applied_at TEXT NOT NULL DEFAULT 'synthetic'\
             );\
             CREATE TRIGGER schema_migrations_reject_update BEFORE UPDATE ON schema_migrations BEGIN SELECT RAISE(ABORT, 'immutable'); END;\
             CREATE TRIGGER schema_migrations_reject_delete BEFORE DELETE ON schema_migrations BEGIN SELECT RAISE(ABORT, 'immutable'); END;\
             CREATE TABLE historical_looking_table (id INTEGER PRIMARY KEY);",
        )
        .expect("create an empty-ledger database with untracked schema objects");
    let migration = first_migration("CREATE TABLE modern_table (id INTEGER PRIMARY KEY);");
    assert!(run_migrations(&mut connection, &[migration]).is_err());
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read unchanged version");
    assert_eq!(version, 0);
}

#[test]
fn empty_migration_chain_is_rejected_before_touching_the_database() {
    let (_directory, mut connection) = database("empty-chain");
    assert!(run_migrations(&mut connection, &[]).is_err());
    let ledger_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='schema_migrations')",
            [],
            |row| row.get(0),
        )
        .expect("inspect empty migration chain result");
    assert!(!ledger_exists);
}

#[test]
fn unknown_applied_migration_id_is_rejected_without_schema_changes() {
    let (_directory, mut connection) = database("unknown-ledger-id");
    let migration =
        first_migration("CREATE TABLE known_migration_target (id INTEGER PRIMARY KEY);");
    run_migrations(&mut connection, &[migration]).expect("apply known migration");
    connection
        .execute_batch(
            "DROP TRIGGER schema_migrations_reject_update; \
             UPDATE schema_migrations SET migration_id = 'unknown_applied_migration'; \
             CREATE TRIGGER schema_migrations_reject_update BEFORE UPDATE ON schema_migrations BEGIN SELECT RAISE(ABORT, 'immutable'); END;",
        )
        .expect("tamper synthetic migration ID while restoring immutable trigger");

    assert!(run_migrations(&mut connection, &[migration]).is_err());
    let exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='known_migration_target')",
            [],
            |row| row.get(0),
        )
        .expect("inspect schema after rejected unknown ledger ID");
    assert!(exists, "preflight must not rewrite the existing schema");
}

#[test]
fn schema_catalog_changes_are_rejected_by_the_recorded_fingerprint() {
    let (_directory, mut connection) = database("schema-fingerprint");
    let migration = first_migration("CREATE TABLE fingerprinted (id INTEGER PRIMARY KEY);");
    run_migrations(&mut connection, &[migration]).expect("apply baseline migration");
    connection
        .execute_batch("CREATE INDEX rogue_index ON fingerprinted(id);")
        .expect("simulate out-of-band schema modification");

    let result = run_migrations(&mut connection, &[migration]);
    assert!(
        result.is_err(),
        "schema drift must be rejected during preflight"
    );
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read unchanged schema version");
    assert_eq!(version, 1);
}

#[test]
fn ledger_table_definition_and_immutability_triggers_are_verified() {
    let (_directory, mut connection) = database("ledger-definition");
    let migration =
        first_migration("CREATE TABLE ledger_definition_target (id INTEGER PRIMARY KEY);");
    run_migrations(&mut connection, &[migration]).expect("apply migration");
    connection
        .execute_batch("DROP TRIGGER schema_migrations_reject_delete;")
        .expect("remove synthetic immutable trigger");

    assert!(run_migrations(&mut connection, &[migration]).is_err());
}

#[test]
fn untracked_views_are_not_mistaken_for_a_fresh_database() {
    let (_directory, mut connection) = database("untracked-view");
    connection
        .execute_batch("CREATE VIEW untracked_view AS SELECT 1 AS value;")
        .expect("create unrelated synthetic view");
    let migration = first_migration("CREATE TABLE modern_table (id INTEGER PRIMARY KEY);");

    assert!(run_migrations(&mut connection, &[migration]).is_err());
    let view_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='view' AND name='untracked_view')",
            [],
            |row| row.get(0),
        )
        .expect("inspect untracked view");
    assert!(
        view_exists,
        "preflight must not rewrite untracked schema objects"
    );
}
