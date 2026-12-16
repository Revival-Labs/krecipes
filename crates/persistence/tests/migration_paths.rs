/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
mod common;

use common::database;
use krecipes_persistence::{embedded_migrations, run_migrations, Migration};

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
fn recipe_lifecycle_migration_is_schema_version_four_and_preserves_0003() {
    let (_directory, mut connection) = database("recipe-lifecycle-version-four");
    let migrations = embedded_migrations();
    run_migrations(&mut connection, &migrations[..4])
        .expect("apply migrations through schema version four");

    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read schema version");
    assert_eq!(version, 4);

    let catalogue_migration: (String, i64, i64) = connection
        .query_row(
            "SELECT migration_id, from_version, to_version FROM schema_migrations WHERE to_version = 3",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("read immutable migration 0003 ledger entry");
    assert_eq!(
        catalogue_migration,
        ("0003_catalogue_maintenance".to_owned(), 2, 3)
    );

    let lifecycle_migration: (String, i64, i64) = connection
        .query_row(
            "SELECT migration_id, from_version, to_version FROM schema_migrations WHERE to_version = 4",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("read recipe lifecycle migration ledger entry");
    assert_eq!(
        lifecycle_migration,
        ("0004_recipe_lifecycle_metadata".to_owned(), 3, 4)
    );

    let prep_time_column: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('recipes') WHERE name = 'prep_time_minutes')",
            [],
            |row| row.get(0),
        )
        .expect("check preparation-time column");
    let accessed_at_column: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('recipes') WHERE name = 'accessed_at')",
            [],
            |row| row.get(0),
        )
        .expect("check access timestamp column");
    assert!(prep_time_column && accessed_at_column);

    let unit_alias_table: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'unit_aliases')",
            [],
            |row| row.get(0),
        )
        .expect("check unit alias table");
    assert!(unit_alias_table);
}

#[test]
fn rating_workflow_migration_is_schema_version_five_and_rejects_legacy_out_of_range_scores() {
    let (_directory, mut connection) = database("rating-workflow-version-five");
    let migrations = embedded_migrations();
    run_migrations(&mut connection, &migrations[..4]).expect("prepare version-four database");

    connection
        .execute(
            "INSERT INTO recipes(id, title) VALUES (?1, 'Synthetic rating migration')",
            [100_u64.to_be_bytes().as_slice()],
        )
        .expect("insert synthetic recipe");
    connection.execute(
        "INSERT INTO ratings(id, recipe_id, rater_label, comment) VALUES (?1, ?2, 'Guest', 'legacy score')",
        rusqlite::params![200_u64.to_be_bytes().as_slice(), 100_u64.to_be_bytes().as_slice()],
    ).expect("insert synthetic rating");
    connection
        .execute(
            "INSERT INTO rating_criteria(id, name) VALUES (?1, 'Taste')",
            [300_u64.to_be_bytes().as_slice()],
        )
        .expect("insert synthetic criterion");
    connection
        .execute(
            "INSERT INTO rating_scores(rating_id, criterion_id, score) VALUES (?1, ?2, 0)",
            rusqlite::params![
                200_u64.to_be_bytes().as_slice(),
                300_u64.to_be_bytes().as_slice()
            ],
        )
        .expect("insert out-of-range legacy score allowed by schema v4");

    assert!(run_migrations(&mut connection, migrations).is_err());
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read unchanged schema version after rejected migration");
    assert_eq!(
        version, 4,
        "failed rating migration must roll back atomically"
    );
}

#[test]
fn rating_workflow_migration_rejects_legacy_scores_above_five_or_fractional() {
    for (name, invalid_score) in [("above-maximum", 6.0_f64), ("fractional", 1.5_f64)] {
        let (_directory, mut connection) = database(name);
        let migrations = embedded_migrations();
        run_migrations(&mut connection, &migrations[..4]).expect("prepare version-four database");
        connection
            .execute(
                "INSERT INTO recipes(id, title) VALUES (?1, 'Synthetic invalid score')",
                [120_u64.to_be_bytes().as_slice()],
            )
            .expect("insert synthetic recipe");
        connection
            .execute(
                "INSERT INTO ratings(id, recipe_id) VALUES (?1, ?2)",
                rusqlite::params![
                    220_u64.to_be_bytes().as_slice(),
                    120_u64.to_be_bytes().as_slice()
                ],
            )
            .expect("insert synthetic rating");
        connection
            .execute(
                "INSERT INTO rating_criteria(id, name) VALUES (?1, 'Taste')",
                [320_u64.to_be_bytes().as_slice()],
            )
            .expect("insert synthetic criterion");
        connection
            .execute(
                "INSERT INTO rating_scores(rating_id, criterion_id, score) VALUES (?1, ?2, ?3)",
                rusqlite::params![
                    220_u64.to_be_bytes().as_slice(),
                    320_u64.to_be_bytes().as_slice(),
                    invalid_score
                ],
            )
            .expect("insert legacy score accepted by schema version four");

        assert!(run_migrations(&mut connection, migrations).is_err());
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("read version after rejected migration");
        assert_eq!(
            version, 4,
            "invalid legacy scores must leave schema version unchanged"
        );
    }
}

#[test]
fn rating_workflow_migration_rejects_legacy_ratings_without_scores() {
    let (_directory, mut connection) = database("rating-workflow-scoreless-legacy");
    let migrations = embedded_migrations();
    run_migrations(&mut connection, &migrations[..4]).expect("prepare version-four database");
    connection
        .execute(
            "INSERT INTO recipes(id, title) VALUES (?1, 'Synthetic scoreless recipe')",
            [110_u64.to_be_bytes().as_slice()],
        )
        .expect("insert synthetic recipe");
    connection.execute(
        "INSERT INTO ratings(id, recipe_id, rater_label, comment) VALUES (?1, ?2, 'Guest', 'No criterion scores')",
        rusqlite::params![210_u64.to_be_bytes().as_slice(), 110_u64.to_be_bytes().as_slice()],
    ).expect("insert synthetic scoreless legacy rating");

    assert!(run_migrations(&mut connection, migrations).is_err());
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read schema version after rejected migration");
    assert_eq!(
        version, 4,
        "scoreless legacy migration must roll back atomically"
    );
}

#[test]
fn rating_workflow_schema_is_version_five_and_enforces_integer_star_range() {
    let (_directory, mut connection) = database("rating-workflow-checks");
    let migrations = embedded_migrations();
    run_migrations(&mut connection, &migrations[..5]).expect("apply through schema version five");
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read schema version");
    assert_eq!(version, 5);
    let updated_at: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('ratings') WHERE name = 'updated_at')",
            [],
            |row| row.get(0),
        )
        .expect("inspect rating timestamp column");
    let revision: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('ratings') WHERE name = 'revision')",
            [],
            |row| row.get(0),
        )
        .expect("inspect rating revision column");
    assert!(updated_at && revision);

    let recipe_id = 101_u64.to_be_bytes();
    let rating_id = 201_u64.to_be_bytes();
    let criterion_id = 301_u64.to_be_bytes();
    connection
        .execute(
            "INSERT INTO recipes(id, title) VALUES (?1, 'Synthetic rating range')",
            [recipe_id.as_slice()],
        )
        .expect("insert synthetic recipe");
    connection
        .execute(
            "INSERT INTO rating_criteria(id, name) VALUES (?1, 'Taste')",
            [criterion_id.as_slice()],
        )
        .expect("insert synthetic criterion");
    connection.execute(
        "INSERT INTO ratings(id, recipe_id, created_at, updated_at, revision) VALUES (?1, ?2, '2026-12-15T10:00:00.000Z', '2026-12-15T10:00:00.000Z', 1)",
        rusqlite::params![rating_id.as_slice(), recipe_id.as_slice()],
    ).expect("insert synthetic rating");
    assert!(
        connection
            .execute(
                "INSERT INTO rating_scores(rating_id, criterion_id, score) VALUES (?1, ?2, 0)",
                rusqlite::params![rating_id.as_slice(), criterion_id.as_slice()],
            )
            .is_err(),
        "zero is not a valid score"
    );
    connection
        .execute(
            "INSERT INTO rating_scores(rating_id, criterion_id, score) VALUES (?1, ?2, 5)",
            rusqlite::params![rating_id.as_slice(), criterion_id.as_slice()],
        )
        .expect("maximum star score is accepted");
}
