/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
mod common;

use common::database;
use krecipes_persistence::{allocate_id, migrate_to_latest, SCHEMA_VERSION};

#[test]
fn fresh_install_applies_one_complete_versioned_schema() {
    let (_directory, mut connection) = database("fresh");
    migrate_to_latest(&mut connection).expect("fresh database migrates");

    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read schema version");
    assert_eq!(version, i64::from(SCHEMA_VERSION));

    let ledger_rows: i64 = connection
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .expect("read migration ledger");
    assert_eq!(ledger_rows, i64::from(SCHEMA_VERSION));

    let expected_tables = [
        "recipes",
        "instruction_steps",
        "ingredient_entries",
        "ingredient_groups",
        "ingredient_group_members",
        "ingredient_catalogue_items",
        "catalogue_aliases",
        "preparation_methods",
        "ingredient_entry_preparations",
        "units",
        "unit_conversions",
        "ingredient_weight_conversions",
        "categories",
        "recipe_categories",
        "authors",
        "recipe_authors",
        "yield_types",
        "ratings",
        "rating_criteria",
        "rating_scores",
        "ingredient_properties",
        "ingredient_property_values",
        "attachments",
        "recipe_attachments",
        "id_sequences",
        "schema_migrations",
    ];
    for table in expected_tables {
        let found: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",
                [table],
                |row| row.get(0),
            )
            .expect("check expected table");
        assert!(found, "missing table {table}");
    }

    let integrity: String = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .expect("run SQLite integrity check");
    assert_eq!(integrity, "ok");
    let foreign_key_violations: i64 = connection
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .expect("run foreign-key check");
    assert_eq!(foreign_key_violations, 0);
}

#[test]
fn id_sequences_allocate_non_zero_values_and_exhaust_without_wrapping() {
    let (_directory, mut connection) = database("id-sequences");
    migrate_to_latest(&mut connection).expect("migrate schema");

    let first = allocate_id(&mut connection, "recipe").expect("allocate first ID");
    let second = allocate_id(&mut connection, "recipe").expect("allocate second ID");
    assert_eq!(first.get(), 1);
    assert_eq!(second.get(), 2);

    connection
        .execute(
            "INSERT INTO id_sequences (sequence_name, next_value, exhausted) VALUES (?1, ?2, 0)",
            ("last-value", u64::MAX.to_be_bytes().as_slice()),
        )
        .expect("seed synthetic maximum sequence value");
    let maximum = allocate_id(&mut connection, "last-value").expect("allocate maximum ID once");
    assert_eq!(maximum.get(), u64::MAX);
    assert!(allocate_id(&mut connection, "last-value").is_err());
}
