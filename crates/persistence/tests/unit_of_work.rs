// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use krecipes_application::repositories::RepositoryError;
use krecipes_application::unit_of_work::UnitOfWork;
use krecipes_domain::catalogue::IngredientCatalogueItem;
use krecipes_domain::identity::{IngredientCatalogueItemId, IngredientEntryId, RecipeId};
use krecipes_domain::recipe::{IngredientEntry, Recipe};
use krecipes_persistence::SqliteUnitOfWorkFactory;

fn ingredient(id: u64, name: &str) -> IngredientCatalogueItem {
    IngredientCatalogueItem::new(
        IngredientCatalogueItemId::try_from_u64(id).unwrap(),
        name,
        Vec::new(),
    )
    .expect("valid synthetic ingredient")
}

#[test]
fn one_unit_of_work_commits_writes_across_repositories() {
    let directory = common::TempDirectory::new("uow-commit");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open database");
    let item = ingredient(801, "Synthetic oats");
    let recipe_id = RecipeId::try_from_u64(802).unwrap();
    let entry = IngredientEntry::new(
        IngredientEntryId::try_from_u64(803).unwrap(),
        recipe_id,
        0_u32.into(),
        "oats",
    )
    .unwrap()
    .with_catalogue_item(item.id());
    let recipe = Recipe::new(recipe_id, "Oat bowl", vec![], vec![], vec![entry]).unwrap();

    factory
        .transaction(|session| {
            session.catalogues().insert_ingredient(&item)?;
            session.recipes().insert(&recipe)?;
            Ok(())
        })
        .expect("both repository writes commit together");

    let found = factory
        .transaction(|session| {
            Ok((
                session.catalogues().find_ingredient(item.id())?.is_some(),
                session.recipes().get(recipe_id)?.is_some(),
            ))
        })
        .expect("read committed state");
    assert_eq!(found, (true, true));
}

#[test]
fn a_failed_multi_repository_operation_rolls_back_every_write() {
    let directory = common::TempDirectory::new("uow-rollback");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open database");
    let item = ingredient(811, "Should roll back");
    let missing_item_id = IngredientCatalogueItemId::try_from_u64(812).unwrap();
    let recipe_id = RecipeId::try_from_u64(813).unwrap();
    let entry = IngredientEntry::new(
        IngredientEntryId::try_from_u64(814).unwrap(),
        recipe_id,
        0_u32.into(),
        "missing catalogue reference",
    )
    .unwrap()
    .with_catalogue_item(missing_item_id);
    let recipe = Recipe::new(recipe_id, "Must not persist", vec![], vec![], vec![entry]).unwrap();

    let failed = factory.transaction(|session| {
        session.catalogues().insert_ingredient(&item)?;
        session.recipes().insert(&recipe)?;
        Ok(())
    });
    assert!(matches!(failed, Err(RepositoryError::Storage(_))));

    let persisted = factory
        .transaction(|session| {
            Ok((
                session.catalogues().find_ingredient(item.id())?.is_some(),
                session.recipes().get(recipe_id)?.is_some(),
            ))
        })
        .expect("read post-rollback state");
    assert_eq!(persisted, (false, false));
}
