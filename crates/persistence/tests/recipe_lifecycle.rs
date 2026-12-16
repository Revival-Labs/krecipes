// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use krecipes_application::recipes::{RecipeUseCases, UtcClock};
use krecipes_application::repositories::{RecipeQuery, RepositoryError, Revision};
use krecipes_application::unit_of_work::UnitOfWork;
use krecipes_domain::identity::{
    AuthorId, CategoryId, IngredientEntryId, IngredientGroupId, InstructionStepId, Position,
    RecipeId,
};
use krecipes_domain::recipe::{IngredientEntry, IngredientGroup, InstructionStep, Recipe};
use krecipes_persistence::SqliteUnitOfWorkFactory;
use rusqlite::params;

const ACCESS_TIME: &str = "2026-12-15T18:00:00.123Z";

struct FixedClock(&'static str);

impl UtcClock for FixedClock {
    fn now_utc(&self) -> String {
        self.0.to_owned()
    }
}

fn id<T>(value: u64) -> T
where
    T: TryFrom<u64>,
    T::Error: std::fmt::Debug,
{
    T::try_from(value).expect("non-zero typed identifier")
}

fn synthetic_recipe() -> Recipe {
    let recipe_id = id::<RecipeId>(20_001);
    let group = IngredientGroup::new(
        id::<IngredientGroupId>(30_001),
        recipe_id,
        Position::new(0),
        "Sauce",
    )
    .expect("valid synthetic group");
    let step = InstructionStep::new(
        id::<InstructionStepId>(40_001),
        recipe_id,
        Position::new(0),
        "Simmer gently",
    )
    .expect("valid synthetic step");
    let entry = IngredientEntry::new(
        id::<IngredientEntryId>(50_001),
        recipe_id,
        Position::new(0),
        "tomatoes",
    )
    .expect("valid synthetic entry")
    .with_group(group.id());

    Recipe::new(
        recipe_id,
        "Synthetic tomato sauce",
        vec![step],
        vec![group],
        vec![entry],
    )
    .expect("valid synthetic recipe")
    .with_prep_time_minutes(Some(0))
}

#[test]
fn detail_access_and_delete_preview_preserve_content_revision_and_updated_at() {
    let directory = common::TempDirectory::new("recipe-lifecycle-access");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open migrated database");
    let clock = FixedClock(ACCESS_TIME);
    let use_cases = RecipeUseCases::new(&factory, &clock);
    let recipe = synthetic_recipe();
    let recipe_id = recipe.id();

    assert_eq!(use_cases.create(&recipe).expect("create recipe").get(), 1);
    let connection = rusqlite::Connection::open(directory.path().join("recipes.sqlite"))
        .expect("open synthetic database for dependent rows");
    connection
        .pragma_update(None, "foreign_keys", "ON")
        .expect("enable foreign keys");
    let digest = [9_u8; 32];
    connection
        .execute(
            "INSERT INTO attachments (sha256, byte_length, media_type) VALUES (?1, ?2, ?3)",
            params![digest.as_slice(), 123_i64, "image/png"],
        )
        .expect("insert synthetic attachment metadata");
    connection.execute(
        "INSERT INTO recipe_attachments (recipe_id, attachment_sha256, position, role, alt_text) VALUES (?1, ?2, 0, 'image', 'synthetic image')",
        params![recipe_id.get().to_be_bytes().as_slice(), digest.as_slice()],
    ).expect("link synthetic attachment");
    connection
        .execute(
            "INSERT INTO ratings (id, recipe_id, rater_label, comment, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                61_001_u64.to_be_bytes().as_slice(),
                recipe_id.get().to_be_bytes().as_slice(),
                "synthetic rater",
                "synthetic rating",
                ACCESS_TIME,
                ACCESS_TIME,
            ],
        )
        .expect("insert synthetic rating");
    drop(connection);
    let first = use_cases.view(recipe_id).expect("open recipe detail");
    let second = use_cases
        .view(recipe_id)
        .expect("open detail again in same millisecond");

    assert_eq!(first.recipe().revision(), Revision::INITIAL);
    assert_eq!(second.recipe().revision(), Revision::INITIAL);
    assert_eq!(second.recipe().value().prep_time_minutes(), Some(0));
    assert_eq!(second.accessed_at_utc(), Some(ACCESS_TIME));
    assert_eq!(first.updated_at_utc(), second.updated_at_utc());
    assert!(second.created_at_utc().ends_with('Z'));

    let preview = use_cases.delete_preview(recipe_id).expect("preview delete");
    assert_eq!(preview.instruction_steps, 1);
    assert_eq!(preview.ingredient_groups, 1);
    assert_eq!(preview.ingredient_entries, 1);
    assert_eq!(preview.ratings, 1);
    assert_eq!(preview.attachments, 1);
    // Merely opening the preview is non-destructive; only the explicit call below deletes.
    assert!(use_cases.view(recipe_id).is_ok());
    use_cases
        .delete(recipe_id, Revision::INITIAL)
        .expect("confirm delete");
    let missing = use_cases.view(recipe_id);
    assert!(matches!(missing, Err(RepositoryError::NotFound { .. })));
    let connection = rusqlite::Connection::open(directory.path().join("recipes.sqlite"))
        .expect("inspect synthetic database after delete");
    let remaining_attachments: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM attachments WHERE sha256 = ?1",
            [digest.as_slice()],
            |row| row.get(0),
        )
        .expect("count retained shared attachment metadata");
    let remaining_ratings: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM ratings WHERE id = ?1",
            [61_001_u64.to_be_bytes().as_slice()],
            |row| row.get(0),
        )
        .expect("count deleted recipe-owned rating");
    assert_eq!(
        remaining_attachments, 1,
        "shared attachment metadata is retained"
    );
    assert_eq!(
        remaining_ratings, 0,
        "recipe-owned ratings cascade on delete"
    );
}

#[test]
fn duplicate_rekeys_owned_children_copies_prep_time_and_does_not_copy_ratings() {
    let directory = common::TempDirectory::new("recipe-lifecycle-duplicate");
    let database_path = directory.path().join("recipes.sqlite");
    let factory = SqliteUnitOfWorkFactory::open(&database_path).expect("open migrated database");
    let clock = FixedClock(ACCESS_TIME);
    let use_cases = RecipeUseCases::new(&factory, &clock);
    let source = synthetic_recipe();
    let source_id = source.id();
    use_cases.create(&source).expect("create source recipe");

    let connection = rusqlite::Connection::open(&database_path).expect("open synthetic database");
    connection
        .pragma_update(None, "foreign_keys", "ON")
        .expect("enable foreign keys");
    connection
        .execute(
            "INSERT INTO ratings (id, recipe_id, rater_label, comment, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                60_001_u64.to_be_bytes().as_slice(),
                source_id.get().to_be_bytes().as_slice(),
                "synthetic tester",
                "synthetic rating",
                ACCESS_TIME,
                ACCESS_TIME,
            ],
        )
        .expect("insert synthetic source rating");
    let digest = [7_u8; 32];
    connection
        .execute(
            "INSERT INTO attachments (sha256, byte_length, media_type) VALUES (?1, ?2, ?3)",
            params![digest.as_slice(), 77_i64, "image/jpeg"],
        )
        .expect("insert synthetic image metadata");
    connection.execute(
        "INSERT INTO recipe_attachments (recipe_id, attachment_sha256, position, role, alt_text) VALUES (?1, ?2, 0, 'image', 'synthetic source photo')",
        params![source_id.get().to_be_bytes().as_slice(), digest.as_slice()],
    ).expect("link synthetic source photo");
    drop(connection);

    let duplicate_id = use_cases.duplicate(source_id).expect("duplicate recipe");
    let listed = use_cases
        .list(&RecipeQuery::default())
        .expect("list recipes");
    assert_eq!(listed.len(), 2);
    assert!(listed
        .iter()
        .any(|item| item.id == duplicate_id && item.id != source_id));
    let duplicate = factory
        .transaction(|session| {
            session
                .recipes()
                .get_record(duplicate_id)?
                .ok_or(RepositoryError::NotFound {
                    entity: "recipe",
                    id: duplicate_id.get(),
                })
        })
        .expect("load duplicate without recording an access event");

    assert_ne!(duplicate.recipe().value().id(), source_id);
    assert_eq!(duplicate.recipe().value().title(), source.title());
    assert_eq!(duplicate.recipe().value().prep_time_minutes(), Some(0));
    assert_ne!(
        duplicate.recipe().value().instruction_steps()[0].id(),
        source.instruction_steps()[0].id(),
    );
    assert_ne!(
        duplicate.recipe().value().ingredient_groups()[0].id(),
        source.ingredient_groups()[0].id(),
    );
    assert_ne!(
        duplicate.recipe().value().ingredient_entries()[0].id(),
        source.ingredient_entries()[0].id(),
    );
    assert_eq!(duplicate.recipe().revision(), Revision::INITIAL);
    assert_eq!(
        duplicate.accessed_at_utc(),
        None,
        "duplicate starts with no access history"
    );

    let connection =
        rusqlite::Connection::open(&database_path).expect("inspect synthetic database");
    let source_ratings: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM ratings WHERE recipe_id = ?1",
            [source_id.get().to_be_bytes().as_slice()],
            |row| row.get(0),
        )
        .expect("count source ratings");
    let duplicate_ratings: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM ratings WHERE recipe_id = ?1",
            [duplicate_id.get().to_be_bytes().as_slice()],
            |row| row.get(0),
        )
        .expect("count duplicate ratings");
    assert_eq!(source_ratings, 1);
    assert_eq!(duplicate_ratings, 0);
    let duplicate_photo: (Vec<u8>, String) = connection
        .query_row(
            "SELECT attachment_sha256, alt_text FROM recipe_attachments WHERE recipe_id = ?1",
            [duplicate_id.get().to_be_bytes().as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("duplicate shares immutable photo reference");
    assert_eq!(duplicate_photo.0, digest);
    assert_eq!(duplicate_photo.1, "synthetic source photo");
}

#[test]
fn shared_category_and_author_links_can_be_replaced_atomically() {
    let directory = common::TempDirectory::new("recipe-lifecycle-associations");
    let database_path = directory.path().join("recipes.sqlite");
    let factory = SqliteUnitOfWorkFactory::open(&database_path).expect("open migrated database");
    let clock = FixedClock(ACCESS_TIME);
    let use_cases = RecipeUseCases::new(&factory, &clock);
    let recipe = synthetic_recipe();
    let category = id::<CategoryId>(70_001);
    let author = id::<AuthorId>(80_001);
    let connection = rusqlite::Connection::open(&database_path).expect("open synthetic database");
    connection
        .pragma_update(None, "foreign_keys", "ON")
        .expect("enable foreign keys");
    connection
        .execute(
            "INSERT INTO categories (id, parent_id, name) VALUES (?1, NULL, ?2)",
            params![category.get().to_be_bytes().as_slice(), "Synthetic mains"],
        )
        .expect("insert synthetic category");
    connection
        .execute(
            "INSERT INTO authors (id, display_name) VALUES (?1, ?2)",
            params![author.get().to_be_bytes().as_slice(), "Synthetic author"],
        )
        .expect("insert synthetic author");
    drop(connection);

    use_cases
        .create_with_associations(&recipe, &[category], &[author])
        .expect("create recipe with shared associations");
    let duplicate_id = use_cases
        .duplicate(recipe.id())
        .expect("duplicate with associations");

    let connection =
        rusqlite::Connection::open(&database_path).expect("inspect synthetic database");
    for id in [recipe.id(), duplicate_id] {
        let recipe_bytes = id.get().to_be_bytes();
        let category_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM recipe_categories WHERE recipe_id = ?1",
                [recipe_bytes.as_slice()],
                |row| row.get(0),
            )
            .expect("count recipe category links");
        let author_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM recipe_authors WHERE recipe_id = ?1",
                [recipe_bytes.as_slice()],
                |row| row.get(0),
            )
            .expect("count recipe author links");
        assert_eq!(category_count, 1);
        assert_eq!(author_count, 1);
    }

    use_cases
        .update_with_associations(&recipe, Revision::INITIAL, &[], &[])
        .expect("clear associations atomically during edit");
    let source_counts: (i64, i64) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM recipe_categories WHERE recipe_id = ?1), \
                (SELECT COUNT(*) FROM recipe_authors WHERE recipe_id = ?1)",
            [recipe.id().get().to_be_bytes().as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read replaced source associations");
    assert_eq!(source_counts, (0, 0));
}

#[test]
fn edit_advances_content_revision_and_rejects_stale_writes() {
    let directory = common::TempDirectory::new("recipe-lifecycle-concurrency");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open migrated database");
    let clock = FixedClock(ACCESS_TIME);
    let use_cases = RecipeUseCases::new(&factory, &clock);
    let original = synthetic_recipe();
    use_cases.create(&original).expect("create recipe");

    let edited = Recipe::new(
        original.id(),
        "Edited synthetic sauce",
        original.instruction_steps().to_vec(),
        original.ingredient_groups().to_vec(),
        original.ingredient_entries().to_vec(),
    )
    .expect("build edited recipe")
    .with_prep_time_minutes(Some(15));
    let next = use_cases
        .update(&edited, Revision::INITIAL)
        .expect("save edit");
    assert_eq!(next.get(), 2);
    assert!(matches!(
        use_cases.update(&original, Revision::INITIAL),
        Err(RepositoryError::Conflict { .. })
    ));

    let stored = factory
        .transaction(|session| {
            session
                .recipes()
                .get_record(original.id())?
                .ok_or(RepositoryError::NotFound {
                    entity: "recipe",
                    id: original.id().get(),
                })
        })
        .expect("reload latest recipe");
    assert_eq!(stored.recipe().value().title(), "Edited synthetic sauce");
    assert_eq!(stored.recipe().value().prep_time_minutes(), Some(15));
    assert_eq!(stored.recipe().revision().get(), 2);
}

#[test]
fn access_timestamp_rejects_invalid_calendar_values() {
    let directory = common::TempDirectory::new("recipe-lifecycle-invalid-access-time");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open migrated database");
    let recipe = synthetic_recipe();
    let recipe_id = recipe.id();
    factory
        .transaction(|session| session.recipes().insert(&recipe))
        .expect("insert synthetic recipe");

    for timestamp in [
        "2023-02-29T12:00:00.000Z",
        "2026-04-31T12:00:00.000Z",
        "2026-13-01T12:00:00.000Z",
        "2026-12-01T24:00:00.000Z",
        "2026-12-01T12:00:00.00Z",
    ] {
        let result =
            factory.transaction(|session| session.recipes().mark_accessed(recipe_id, timestamp));
        assert!(
            matches!(result, Err(RepositoryError::InvalidValue(_))),
            "{timestamp}"
        );
    }
}
