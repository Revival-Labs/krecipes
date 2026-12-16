// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::database;
use krecipes_application::recipes::RecipeUseCases;
use krecipes_application::repositories::{
    RecipeQuery, RecipeSort, RepositoryError, SortDirection,
};
use krecipes_domain::identity::{CategoryId, RecipeId};
use krecipes_persistence::{embedded_migrations, run_migrations, SqliteUnitOfWorkFactory};
use rusqlite::params;

fn recipe_id(value: u64) -> RecipeId {
    RecipeId::try_from_u64(value).expect("non-zero synthetic recipe ID")
}

#[test]
fn fts_trigram_indexes_title_and_instruction_text_and_tracks_updates() {
    let (_directory, mut connection) = database("recipe-search-fts");
    let migrations = embedded_migrations();
    run_migrations(&mut connection, migrations).expect("apply schema six");
    connection.execute(
        "INSERT INTO recipes(id, title) VALUES (?1, 'Cardamom cake')",
        [recipe_id(1).get().to_be_bytes().as_slice()],
    ).expect("insert recipe");
    connection.execute(
        "INSERT INTO instruction_steps(id, recipe_id, position, instruction) \
         VALUES (?1, ?2, 0, 'Fold the toasted cardamom into the batter')",
        params![2_u64.to_be_bytes().as_slice(), 1_u64.to_be_bytes().as_slice()],
    ).expect("insert instruction");
    drop(connection);

    let factory = SqliteUnitOfWorkFactory::open(_directory.path().join("test.sqlite"))
        .expect("open migrated DB");
    let use_cases = RecipeUseCases::new(&factory);
    let title = RecipeQuery::default().with_text_contains("damo");
    let title_rows = use_cases.search_page(&title).expect("search title");
    assert_eq!(title_rows.items.iter().map(|r| r.id).collect::<Vec<_>>(), vec![recipe_id(1)]);

    let instruction = RecipeQuery::default().with_text_contains("cardamom into");
    assert_eq!(use_cases.search_page(&instruction).expect("search instructions").items.len(), 1);

    // Two-character queries intentionally use the documented non-FTS fallback.
    let short = RecipeQuery::default().with_text_contains("ca");
    assert_eq!(use_cases.search_page(&short).expect("short search").items.len(), 1);
    let mut verify = rusqlite::Connection::open(_directory.path().join("test.sqlite"))
        .expect("open synthetic database for index update assertions");
    verify.execute("INSERT INTO recipes(id, title) VALUES (?1, 'Кардамоновый торт')",
        [recipe_id(3).get().to_be_bytes().as_slice()]).expect("insert Unicode recipe title");
    verify.execute("UPDATE recipes SET title = 'Green tea cake', revision = revision + 1 WHERE id = ?1",
        [recipe_id(1).get().to_be_bytes().as_slice()]).expect("update indexed recipe title");
    verify.execute("UPDATE instruction_steps SET instruction = 'Stir matcha gently' WHERE id = ?1",
        [2_u64.to_be_bytes().as_slice()]).expect("update indexed instruction");
    drop(verify);
    let unicode = RecipeQuery::default().with_text_contains("КА");
    // Rust Unicode lowercasing makes the sub-trigram fallback case-insensitive.
    assert_eq!(use_cases.search_page(&unicode).expect("unicode short search").items.iter()
        .map(|row| row.id).collect::<Vec<_>>(), vec![recipe_id(3)]);
    let changed = RecipeQuery::default().with_text_contains("matcha");
    assert_eq!(use_cases.search_page(&changed).expect("search updated instruction").items.len(), 1);
    let removed = RecipeQuery::default().with_text_contains("cardamom into");
    assert!(use_cases.search_page(&removed).expect("old instruction removed from index").items.is_empty());
}

#[test]
fn keyset_pages_are_stable_and_cursor_is_bound_to_sort_contract() {
    let (directory, mut connection) = database("recipe-search-cursor");
    run_migrations(&mut connection, embedded_migrations()).expect("apply schema six");
    let transaction = connection.transaction().expect("begin fixture transaction");
    for id in 1_u64..=151 {
        transaction.execute(
            "INSERT INTO recipes(id, title) VALUES (?1, 'Same title')",
            [id.to_be_bytes().as_slice()],
        ).expect("insert recipe fixture");
    }
    transaction.commit().expect("commit fixture");
    drop(connection);

    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("test.sqlite"))
        .expect("open migrated DB");
    let use_cases = RecipeUseCases::new(&factory);
    let mut query = RecipeQuery::default().with_page_size(50);
    let mut ids = Vec::new();
    loop {
        let page = use_cases.search_page(&query).expect("read page");
        ids.extend(page.items.iter().map(|item| item.id.get()));
        match page.next_cursor {
            Some(cursor) => query = RecipeQuery::default().with_page_size(50).with_cursor(cursor),
            None => break,
        }
    }
    assert_eq!(ids.len(), 151);
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));

    let first = use_cases.search_page(&RecipeQuery::default().with_page_size(10))
        .expect("read first page");
    let cursor = first.next_cursor.expect("second page exists");
    let incompatible = RecipeQuery::default()
        .with_sort(RecipeSort::CreatedAt, SortDirection::Descending)
        .with_cursor(cursor);
    assert!(matches!(use_cases.search_page(&incompatible), Err(RepositoryError::InvalidValue(_))));
}

#[test]
fn multiple_filter_groups_are_intersected_and_categories_include_descendants() {
    let (directory, mut connection) = database("recipe-search-filters");
    run_migrations(&mut connection, embedded_migrations()).expect("apply schema six");
    for (id, name, parent) in [
        (10_u64, "Baking", None),
        (11_u64, "Bread", Some(10_u64)),
        (12_u64, "Soup", None),
    ] {
        connection.execute(
            "INSERT INTO categories(id, name, parent_id) VALUES (?1, ?2, ?3)",
            params![id.to_be_bytes().as_slice(), name,
                parent.map(|value| value.to_be_bytes().to_vec())],
        ).expect("insert category");
    }
    connection.execute("INSERT INTO authors(id, display_name) VALUES (?1, 'Guest author')",
        [20_u64.to_be_bytes().as_slice()]).expect("insert author");
    connection.execute("INSERT INTO authors(id, display_name) VALUES (?1, 'Other author')",
        [21_u64.to_be_bytes().as_slice()]).expect("insert author");
    connection.execute("INSERT INTO ingredient_catalogue_items(id, canonical_name) VALUES (?1, 'Oat')",
        [30_u64.to_be_bytes().as_slice()]).expect("insert ingredient");
    connection.execute("INSERT INTO ingredient_catalogue_items(id, canonical_name) VALUES (?1, 'Honey')",
        [31_u64.to_be_bytes().as_slice()]).expect("insert second ingredient");
    for id in [1_u64, 2, 3] {
        connection.execute("INSERT INTO recipes(id, title) VALUES (?1, ?2)",
            params![id.to_be_bytes().as_slice(), format!("Recipe {id}")]).expect("insert recipe");
    }
    connection.execute("INSERT INTO recipe_categories(recipe_id, category_id) VALUES (?1, ?2)",
        params![1_u64.to_be_bytes().as_slice(), 11_u64.to_be_bytes().as_slice()]).expect("link child category");
    connection.execute("INSERT INTO recipe_categories(recipe_id, category_id) VALUES (?1, ?2)",
        params![2_u64.to_be_bytes().as_slice(), 12_u64.to_be_bytes().as_slice()]).expect("link soup category");
    connection.execute("INSERT INTO recipe_authors(recipe_id, author_id, credit_position) VALUES (?1, ?2, 0)",
        params![1_u64.to_be_bytes().as_slice(), 20_u64.to_be_bytes().as_slice()]).expect("link author");
    connection.execute("INSERT INTO recipe_authors(recipe_id, author_id, credit_position) VALUES (?1, ?2, 0)",
        params![2_u64.to_be_bytes().as_slice(), 21_u64.to_be_bytes().as_slice()]).expect("link author");
    connection.execute(
        "INSERT INTO ingredient_entries(id, recipe_id, position, catalogue_item_id, display_text, quantity_mode) \
         VALUES (?1, ?2, 0, ?3, 'oat', 'unspecified')",
        params![40_u64.to_be_bytes().as_slice(), 1_u64.to_be_bytes().as_slice(), 30_u64.to_be_bytes().as_slice()],
    ).expect("link ingredient");
    connection.execute(
        "INSERT INTO ingredient_entries(id, recipe_id, position, catalogue_item_id, display_text, quantity_mode) \
         VALUES (?1, ?2, 0, ?3, 'honey', 'unspecified')",
        params![41_u64.to_be_bytes().as_slice(), 2_u64.to_be_bytes().as_slice(), 31_u64.to_be_bytes().as_slice()],
    ).expect("link second recipe ingredient");
    drop(connection);

    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("test.sqlite"))
        .expect("open migrated DB");
    let use_cases = RecipeUseCases::new(&factory);
    let query = RecipeQuery::default()
        .with_categories(vec![CategoryId::try_from_u64(10).unwrap(), CategoryId::try_from_u64(12).unwrap()])
        .with_authors(vec![krecipes_domain::identity::AuthorId::try_from_u64(20).unwrap(),
            krecipes_domain::identity::AuthorId::try_from_u64(21).unwrap()])
        .with_ingredients(vec![krecipes_domain::identity::IngredientCatalogueItemId::try_from_u64(30).unwrap(),
            krecipes_domain::identity::IngredientCatalogueItemId::try_from_u64(31).unwrap()]);
    let page = use_cases.search_page(&query).expect("filtered search");
    assert_eq!(page.items.iter().map(|item| item.id).collect::<Vec<_>>(), vec![recipe_id(1), recipe_id(2)]);
}

#[test]
fn schema_six_backfills_existing_v5_recipe_titles_and_instructions() {
    let (directory, mut connection) = database("recipe-search-backfill");
    let migrations = embedded_migrations();
    run_migrations(&mut connection, &migrations[..5]).expect("prepare version five");
    connection.execute(
        "INSERT INTO recipes(id, title) VALUES (?1, 'Legacy synthetic title')",
        [recipe_id(91).get().to_be_bytes().as_slice()],
    ).expect("insert v5 recipe before search migration");
    connection.execute(
        "INSERT INTO instruction_steps(id, recipe_id, position, instruction) \
         VALUES (?1, ?2, 0, 'Whisk saffron into warm milk')",
        params![92_u64.to_be_bytes().as_slice(), 91_u64.to_be_bytes().as_slice()],
    ).expect("insert v5 instruction before search migration");
    run_migrations(&mut connection, migrations).expect("apply schema six and backfill");
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read schema version");
    assert_eq!(version, 6);
    drop(connection);

    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("test.sqlite"))
        .expect("open migrated DB");
    let use_cases = RecipeUseCases::new(&factory);
    assert_eq!(use_cases.search_page(&RecipeQuery::default().with_text_contains("synthetic title"))
        .expect("search backfilled title").items.len(), 1);
    assert_eq!(use_cases.search_page(&RecipeQuery::default().with_text_contains("saffron into"))
        .expect("search backfilled instruction").items.len(), 1);
}
