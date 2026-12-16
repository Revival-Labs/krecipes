// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use krecipes_application::repositories::{RepositoryError, Revision};
use krecipes_application::unit_of_work::UnitOfWork;
use krecipes_domain::catalogue::IngredientCatalogueItem;
use krecipes_domain::identity::{IngredientCatalogueItemId, RecipeId};
use krecipes_domain::recipe::Recipe;
use krecipes_persistence::{
    embedded_migrations, open_database, run_migrations, Migration, SqliteUnitOfWorkFactory,
};
use rusqlite::params;

fn empty_recipe(id: u64, title: &str) -> Recipe {
    Recipe::new(
        RecipeId::try_from_u64(id).unwrap(),
        title,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("valid synthetic recipe")
}

#[test]
fn recipe_updates_require_the_current_revision_and_increment_once() {
    let directory = common::TempDirectory::new("optimistic-recipe");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open database");
    let original = empty_recipe(901, "Revision one");
    factory
        .transaction(|session| {
            session.recipes().insert(&original)?;
            Ok(())
        })
        .expect("insert recipe");

    let first = factory
        .transaction(|session| {
            session
                .recipes()
                .get(original.id())?
                .ok_or(RepositoryError::NotFound {
                    entity: "recipe",
                    id: original.id().get(),
                })
        })
        .expect("read revision one");
    assert_eq!(first.revision(), Revision::INITIAL);

    let updated = empty_recipe(901, "Revision two");
    let second_revision = factory
        .transaction(|session| session.recipes().update(&updated, first.revision()))
        .expect("update with current revision");
    assert_eq!(second_revision.get(), 2);

    let stale =
        factory.transaction(|session| session.recipes().update(&original, first.revision()));
    assert!(matches!(
        stale,
        Err(RepositoryError::Conflict { expected, actual: Some(actual) })
            if expected == first.revision() && actual == second_revision
    ));

    let stale_delete =
        factory.transaction(|session| session.recipes().delete(original.id(), first.revision()));
    assert!(matches!(
        stale_delete,
        Err(RepositoryError::Conflict { expected, actual: Some(actual) })
            if expected == first.revision() && actual == second_revision
    ));

    let current = factory
        .transaction(|session| {
            session
                .recipes()
                .get(original.id())?
                .ok_or(RepositoryError::NotFound {
                    entity: "recipe",
                    id: original.id().get(),
                })
        })
        .expect("read after stale update");
    assert_eq!(current.value().title(), "Revision two");
    assert_eq!(current.revision(), second_revision);
}

#[test]
fn catalogue_updates_use_the_same_revision_contract() {
    let directory = common::TempDirectory::new("optimistic-catalogue");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open database");
    let id = IngredientCatalogueItemId::try_from_u64(911).unwrap();
    let original = IngredientCatalogueItem::new(id, "Pear", Vec::new()).unwrap();
    factory
        .transaction(|session| {
            session.catalogues().insert_ingredient(&original)?;
            Ok(())
        })
        .expect("insert ingredient");

    let first_revision = Revision::INITIAL;
    let changed = IngredientCatalogueItem::new(id, "Ripe pear", Vec::new()).unwrap();
    let second_revision = factory
        .transaction(|session| {
            session
                .catalogues()
                .update_ingredient(&changed, first_revision)
        })
        .expect("update with current revision");
    assert_eq!(second_revision.get(), 2);

    let stale = factory.transaction(|session| {
        session
            .catalogues()
            .update_ingredient(&original, first_revision)
    });
    assert!(matches!(
        stale,
        Err(RepositoryError::Conflict { expected, actual: Some(actual) })
            if expected == first_revision && actual == second_revision
    ));

    let stale_delete =
        factory.transaction(|session| session.catalogues().delete_ingredient(id, first_revision));
    assert!(matches!(
        stale_delete,
        Err(RepositoryError::Conflict { expected, actual: Some(actual) })
            if expected == first_revision && actual == second_revision
    ));
    factory
        .transaction(|session| session.catalogues().delete_ingredient(id, second_revision))
        .expect("delete unreferenced ingredient with current revision");
    let missing = factory
        .transaction(|session| session.catalogues().find_ingredient(id))
        .expect("read deleted ingredient");
    assert!(missing.is_none());
}

#[test]
fn revision_exhaustion_is_reported_before_mutating_the_aggregate() {
    let directory = common::TempDirectory::new("revision-exhaustion");
    let mut connection =
        open_database(directory.path().join("recipes.sqlite")).expect("open configured database");
    krecipes_persistence::migrate_to_latest(&mut connection).expect("migrate schema");
    let recipe_id = 950_u64.to_be_bytes();
    connection
        .execute(
            "INSERT INTO recipes (id, title, revision) VALUES (?1, ?2, ?3)",
            params![recipe_id.as_slice(), "At maximum revision", i64::MAX],
        )
        .expect("insert synthetic maximum-revision recipe");
    let factory =
        SqliteUnitOfWorkFactory::from_connection(connection).expect("adopt migrated database");
    let expected = Revision::new(i64::MAX as u64).unwrap();
    let update = factory.transaction(|session| {
        session
            .recipes()
            .update(&empty_recipe(950, "Must not update"), expected)
    });
    assert!(matches!(
        update,
        Err(RepositoryError::InvalidValue(
            "aggregate revision is exhausted"
        ))
    ));
    let current = factory
        .transaction(|session| {
            session
                .recipes()
                .get(RecipeId::try_from_u64(950).unwrap())?
                .ok_or(RepositoryError::NotFound {
                    entity: "recipe",
                    id: 950,
                })
        })
        .expect("read unchanged aggregate");
    assert_eq!(current.value().title(), "At maximum revision");
    assert_eq!(current.revision(), expected);
}

#[test]
fn version_one_database_is_upgraded_and_failed_follow_up_migration_rolls_back() {
    let directory = common::TempDirectory::new("migration-v1-upgrade");
    let mut connection =
        open_database(directory.path().join("recipes.sqlite")).expect("open configured database");
    let migrations = embedded_migrations();
    run_migrations(&mut connection, &migrations[..1]).expect("create version-one schema");

    let existing_recipe_id = 1001_u64.to_be_bytes();
    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, ?2)",
            params![existing_recipe_id.as_slice(), "Existing synthetic recipe"],
        )
        .expect("insert version-one synthetic recipe");

    run_migrations(&mut connection, &migrations[..2]).expect("upgrade to version two");
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read upgraded schema version");
    let (revision, title): (i64, String) = connection
        .query_row(
            "SELECT revision, title FROM recipes WHERE id = ?1",
            [existing_recipe_id.as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read upgraded row");
    assert_eq!(version, 2);
    assert_eq!(revision, 1);
    assert_eq!(title, "Existing synthetic recipe");

    let failing = Migration {
        id: "synthetic_failure_after_ddl",
        from_version: 2,
        to_version: 3,
        sql: "CREATE TABLE should_rollback (id INTEGER); INSERT INTO missing_table VALUES (1);",
    };
    let failed = run_migrations(&mut connection, &[migrations[0], migrations[1], failing]);
    assert!(failed.is_err());

    let user_version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read retained schema version");
    let rolled_back: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = ?1)",
            ["should_rollback"],
            |row| row.get(0),
        )
        .expect("check rolled back DDL");
    assert_eq!(user_version, 2);
    assert!(!rolled_back);
}
