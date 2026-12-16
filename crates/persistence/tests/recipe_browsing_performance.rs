// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::database;
use krecipes_application::recipes::RecipeUseCases;
use krecipes_application::repositories::RecipeQuery;
use krecipes_persistence::{embedded_migrations, run_migrations, SqliteUnitOfWorkFactory};
use rusqlite::params;
use std::time::{Duration, Instant};

/// Representative local-workstation workload from the approved NFR baseline:
/// 10,000 recipes and 100,000 recipe ingredient rows. All data is synthetic.
#[test]
fn trigram_search_meets_the_500ms_p95_target_on_the_reference_dataset() {
    let (directory, mut connection) = database("recipe-search-performance");
    run_migrations(&mut connection, embedded_migrations()).expect("apply schema six");
    let transaction = connection.transaction().expect("begin fixture transaction");
    transaction.execute(
        "INSERT INTO ingredient_catalogue_items(id, canonical_name) VALUES (?1, 'Synthetic ingredient')",
        [u64::MAX.to_be_bytes().as_slice()],
    ).expect("insert shared synthetic ingredient");
    {
        let mut recipe_insert = transaction.prepare(
            "INSERT INTO recipes(id, title) VALUES (?1, ?2)"
        ).expect("prepare recipe fixture");
        let mut step_insert = transaction.prepare(
            "INSERT INTO instruction_steps(id, recipe_id, position, instruction) VALUES (?1, ?2, 0, ?3)"
        ).expect("prepare instruction fixture");
        let mut ingredient_insert = transaction.prepare(
            "INSERT INTO ingredient_entries(id, recipe_id, position, catalogue_item_id, display_text, quantity_mode) \
             VALUES (?1, ?2, ?3, ?4, 'Synthetic ingredient', 'unspecified')"
        ).expect("prepare ingredient fixture");
        for recipe in 1_u64..=10_000 {
            let recipe_blob = recipe.to_be_bytes();
            recipe_insert.execute(params![recipe_blob.as_slice(), format!("Synthetic recipe {recipe}")])
                .expect("insert synthetic recipe");
            step_insert.execute(params![(1_000_000 + recipe).to_be_bytes().as_slice(), recipe_blob.as_slice(),
                format!("Bake and fold reference-token-{recipe} into the mixture")])
                .expect("insert synthetic instruction");
            for position in 0_u64..10 {
                ingredient_insert.execute(params![(2_000_000 + recipe * 10 + position).to_be_bytes().as_slice(),
                    recipe_blob.as_slice(), position as i64, u64::MAX.to_be_bytes().as_slice()])
                    .expect("insert synthetic ingredient entry");
            }
        }
    }
    transaction.commit().expect("commit synthetic dataset");
    drop(connection);

    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("test.sqlite"))
        .expect("open indexed synthetic dataset");
    let use_cases = RecipeUseCases::new(&factory);
    let query = RecipeQuery::default()
        .with_text_contains("reference-token-731")
        .with_page_size(50);
    let mut measurements = Vec::with_capacity(30);
    for _ in 0..30 {
        let start = Instant::now();
        let page = use_cases.search_page(&query).expect("execute indexed search");
        let elapsed = start.elapsed();
        assert_eq!(page.items.len(), 1);
        measurements.push(elapsed);
    }
    measurements.sort_unstable();
    let p50 = measurements[14];
    let p95 = measurements[28];
    let maximum = measurements[29];
    eprintln!(
        "recipe-search dataset=10000 recipes/100000 ingredients runs=30 p50={:?} p95={:?} max={:?}",
        p50, p95, maximum
    );
    assert!(p95 <= Duration::from_millis(500), "search p95 exceeded 500ms: {p95:?}");
}
