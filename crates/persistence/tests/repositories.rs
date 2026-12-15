// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use krecipes_application::repositories::{
    CatalogueQuery, RecipeQuery, RecipeSort, RepositoryError, SortDirection,
};
use krecipes_application::unit_of_work::UnitOfWork;
use krecipes_domain::catalogue::{CatalogueSubstitution, IngredientCatalogueItem};
use krecipes_domain::identity::{
    IngredientCatalogueItemId, IngredientEntryId, IngredientGroupId, InstructionStepId, Position,
    PreparationMethodId, RecipeId, UnitId,
};
use krecipes_domain::measurement::{
    Dimension, IngredientWeightConversion, Rational, Unit, UnitConversion,
};
use krecipes_domain::quantity::{Decimal, IngredientAmount, Quantity, QuantityUnit};
use krecipes_domain::recipe::{
    IngredientEntry, IngredientGroup, InstructionStep, Recipe, RecipeIngredientAlternative,
};
use krecipes_persistence::{migrate_to_latest, open_database, SqliteUnitOfWorkFactory};
use rusqlite::params;

fn id<T>(value: u64) -> T
where
    T: TryFrom<u64>,
    T::Error: std::fmt::Debug,
{
    T::try_from(value).expect("non-zero typed identifier")
}

fn build_recipe(
    recipe_id: RecipeId,
    catalogue_item_id: IngredientCatalogueItemId,
    alternative_id: IngredientCatalogueItemId,
) -> Recipe {
    let group = IngredientGroup::new(
        id::<IngredientGroupId>(301),
        recipe_id,
        Position::new(0),
        "Sauce",
    )
    .expect("valid group");
    let step = InstructionStep::new(
        id::<InstructionStepId>(401),
        recipe_id,
        Position::new(0),
        "Stir gently",
    )
    .expect("valid step");
    let entry_id = id::<IngredientEntryId>(501);
    let alternative = RecipeIngredientAlternative::new(entry_id, alternative_id, Position::new(0));
    let entry = IngredientEntry::new(entry_id, recipe_id, Position::new(0), "plain flour")
        .expect("valid ingredient entry")
        .with_amount(IngredientAmount::Exact(Quantity::new(
            Decimal::new(250, 2).expect("valid decimal"),
            QuantityUnit::Unspecified,
        )))
        .with_catalogue_item(catalogue_item_id)
        .with_group(group.id())
        .with_alternatives(vec![alternative]);

    Recipe::new(
        recipe_id,
        "Synthetic flatbread",
        vec![step],
        vec![group],
        vec![entry],
    )
    .expect("valid recipe aggregate")
}

#[test]
fn recipe_and_catalogue_repositories_round_trip_domain_values() {
    let directory = common::TempDirectory::new("repository-round-trip");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open migrated database");
    let source = IngredientCatalogueItem::new(
        id::<IngredientCatalogueItemId>(101),
        "Wheat flour",
        vec!["plain flour".to_owned()],
    )
    .expect("valid source ingredient");
    let alternative = IngredientCatalogueItem::new(
        id::<IngredientCatalogueItemId>(102),
        "Rye flour",
        Vec::new(),
    )
    .expect("valid alternative ingredient");
    let recipe = build_recipe(id::<RecipeId>(201), source.id(), alternative.id());

    factory
        .transaction(|session| {
            let catalogues = session.catalogues();
            let source_revision = catalogues.insert_ingredient(&source)?;
            catalogues.insert_ingredient(&alternative)?;
            let link = CatalogueSubstitution::new(source.id(), alternative.id(), Position::new(0))
                .expect("valid catalogue substitution");
            let updated_revision = catalogues.replace_catalogue_substitutions(
                source.id(),
                &[link],
                source_revision,
            )?;
            assert_eq!(updated_revision.get(), 2);
            session.recipes().insert(&recipe)?;
            Ok(())
        })
        .expect("commit recipe and catalogue writes together");

    let (loaded, catalogue_item, substitutions) = factory
        .transaction(|session| {
            let recipe = session
                .recipes()
                .get(recipe.id())?
                .expect("persisted recipe exists");
            let catalogues = session.catalogues();
            let item = catalogues
                .find_ingredient(source.id())?
                .expect("persisted ingredient exists");
            let substitutions = catalogues.catalogue_substitutions(source.id())?;
            Ok((recipe, item, substitutions))
        })
        .expect("read repositories");

    assert_eq!(loaded.value().title(), "Synthetic flatbread");
    assert_eq!(loaded.revision().get(), 1);
    assert_eq!(loaded.value().instruction_steps()[0].text(), "Stir gently");
    assert_eq!(loaded.value().ingredient_groups()[0].name(), "Sauce");
    let entry = &loaded.value().ingredient_entries()[0];
    assert_eq!(entry.wording(), "plain flour");
    assert_eq!(entry.amount(), recipe.ingredient_entries()[0].amount());
    match entry.amount() {
        IngredientAmount::Exact(quantity) => {
            assert_eq!(quantity.amount().coefficient(), 250);
            assert_eq!(quantity.amount().scale(), 2);
        }
        _ => panic!("expected exact synthetic recipe amount"),
    }
    assert_eq!(entry.catalogue_item_id(), Some(source.id()));
    assert_eq!(entry.alternatives().len(), 1);
    assert_eq!(
        catalogue_item.value().aliases(),
        &["plain flour".to_owned()]
    );
    assert_eq!(catalogue_item.revision().get(), 2);
    assert_eq!(substitutions.len(), 1);
    assert_eq!(substitutions[0].substitute(), alternative.id());

    let connection = rusqlite::Connection::open(directory.path().join("recipes.sqlite"))
        .expect("open second connection for direct constraint assertion");
    let duplicate_primary = connection.execute(
        "UPDATE ingredient_entries SET catalogue_item_id = ?1 WHERE id = ?2",
        params![
            alternative.id().get().to_be_bytes().as_slice(),
            id::<IngredientEntryId>(501).get().to_be_bytes().as_slice()
        ],
    );
    assert!(duplicate_primary.is_err());
}

#[test]
fn recipe_query_values_are_bound_and_sorting_uses_closed_choices() {
    let directory = common::TempDirectory::new("repository-query");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("recipes.sqlite"))
        .expect("open migrated database");
    let first =
        Recipe::new(id::<RecipeId>(601), "Oatmeal", vec![], vec![], vec![]).expect("valid recipe");
    let second = Recipe::new(id::<RecipeId>(602), "Tomato soup", vec![], vec![], vec![])
        .expect("valid recipe");
    factory
        .transaction(|session| {
            session.recipes().insert(&first)?;
            session.recipes().insert(&second)?;
            Ok(())
        })
        .expect("insert synthetic recipes");

    let titles = factory
        .transaction(|session| {
            session.recipes().search(
                &RecipeQuery::default().with_sort(RecipeSort::Title, SortDirection::Ascending),
            )
        })
        .expect("search recipes");
    assert_eq!(titles[0].title, "Oatmeal");
    assert_eq!(titles[1].title, "Tomato soup");

    let hostile = "%' OR 1=1 --";
    let matches = factory
        .transaction(|session| {
            session
                .recipes()
                .search(&RecipeQuery::default().with_title_contains(hostile))
        })
        .expect("hostile-looking search remains a value");
    assert!(matches.is_empty());

    let catalogue_query = CatalogueQuery::new().with_name_contains("%' OR 1=1 --");
    let catalogue_matches = factory
        .transaction(|session| session.catalogues().search_ingredients(&catalogue_query))
        .expect("catalogue query uses a bound value");
    assert!(catalogue_matches.is_empty());
}

#[test]
fn conversion_rules_round_trip_through_catalogue_repository() {
    let directory = common::TempDirectory::new("conversion-repository");
    let mut connection =
        open_database(directory.path().join("recipes.sqlite")).expect("open configured database");
    migrate_to_latest(&mut connection).expect("migrate schema");
    let cup = id::<UnitId>(701);
    let gram = id::<UnitId>(702);
    let kilogram = id::<UnitId>(705);
    let ingredient_id = id::<IngredientCatalogueItemId>(703);
    let preparation_id = id::<PreparationMethodId>(704);
    let cup_unit = Unit::new(cup, "cup", "cup", Dimension::Volume).unwrap();
    let gram_unit = Unit::new(gram, "gram", "g", Dimension::Mass).unwrap();
    let kilogram_unit = Unit::new(kilogram, "kilogram metric", "kg", Dimension::Mass).unwrap();
    connection
        .execute(
            "INSERT INTO preparation_methods (id, name) VALUES (?1, ?2)",
            params![preparation_id.get().to_be_bytes().as_slice(), "sifted"],
        )
        .expect("insert synthetic preparation method");
    let factory =
        SqliteUnitOfWorkFactory::from_connection(connection).expect("adopt migrated database");
    let ingredient = IngredientCatalogueItem::new(ingredient_id, "Wheat flour", Vec::new())
        .expect("valid synthetic ingredient");
    let generic = UnitConversion::new(
        kilogram,
        gram,
        Rational::new(1000, 1).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .expect("valid same-dimension conversion");
    let contextual = IngredientWeightConversion::new(
        ingredient_id,
        cup,
        gram,
        Some(preparation_id),
        Rational::new(120, 1).unwrap(),
    )
    .expect("valid ingredient-specific rule");

    factory
        .transaction(|session| {
            let catalogue = session.catalogues();
            catalogue.insert_unit(&cup_unit)?;
            catalogue.insert_unit(&gram_unit)?;
            catalogue.insert_unit(&kilogram_unit)?;
            let unit_revision = catalogue
                .find_unit(kilogram)?
                .expect("source unit exists")
                .revision();
            let renamed_unit = Unit::new(kilogram, "kilogram", "kg", Dimension::Mass).unwrap();
            let next_unit_revision = catalogue.update_unit(&renamed_unit, unit_revision)?;
            assert_eq!(next_unit_revision.get(), 2);
            let stale_unit_update = catalogue.update_unit(&kilogram_unit, unit_revision);
            assert!(matches!(
                stale_unit_update,
                Err(RepositoryError::Conflict { .. })
            ));
            let ingredient_revision = catalogue.insert_ingredient(&ingredient)?;
            let after_conversion_revision =
                catalogue.add_unit_conversion(&generic, next_unit_revision)?;
            let next_ingredient_revision =
                catalogue.add_ingredient_weight_conversion(&contextual, ingredient_revision)?;
            assert_eq!(after_conversion_revision.get(), unit_revision.get() + 2);
            assert_eq!(
                next_ingredient_revision.get(),
                ingredient_revision.get() + 1
            );
            Ok(())
        })
        .expect("persist contextual conversion");

    let (conversions, generic_conversions, reverse_lookup) = factory
        .transaction(|session| {
            let catalogue = session.catalogues();
            Ok((
                catalogue.ingredient_weight_conversions(ingredient_id)?,
                catalogue.unit_conversions_for(kilogram)?,
                catalogue.unit_conversions_for(gram)?,
            ))
        })
        .expect("read conversion definitions");
    assert_eq!(conversions.len(), 1);
    assert_eq!(conversions[0].ingredient_id(), ingredient_id);
    assert_eq!(conversions[0].preparation_method(), Some(preparation_id));
    assert_eq!(conversions[0].factor().numerator(), 120);
    assert_eq!(generic_conversions.len(), 1);
    assert_eq!(generic_conversions[0].from(), kilogram);
    assert_eq!(generic_conversions[0].to(), gram);
    assert_eq!(reverse_lookup.len(), 1);
    assert_eq!(reverse_lookup[0].from(), kilogram);
    assert_eq!(reverse_lookup[0].to(), gram);
}
