// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use krecipes_application::catalogues::CatalogueUseCases;
use krecipes_application::repositories::{RepositoryError, Revision};
use krecipes_application::unit_of_work::UnitOfWork;
use krecipes_domain::catalogue::{Category, PreparationMethod};
use krecipes_domain::identity::{
    AuthorId, CategoryId, IngredientPropertyId, PreparationMethodId, UnitId, YieldTypeId,
};
use krecipes_domain::measurement::{Dimension, Unit};
use krecipes_domain::properties::{
    IngredientProperty, PropertyKind, PropertyMeasurementBasis, PropertySemanticKind,
};
use krecipes_domain::quantity::YieldType;
use krecipes_domain::recipe::Author;
use krecipes_persistence::SqliteUnitOfWorkFactory;

fn id<T>(value: u64) -> T
where
    T: TryFrom<u64>,
    T::Error: std::fmt::Debug,
{
    T::try_from(value).expect("non-zero synthetic identifier")
}

#[test]
fn shared_catalogue_records_round_trip_and_keep_revision_checks() {
    let directory = common::TempDirectory::new("catalogue-round-trip");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("catalogue.sqlite"))
        .expect("open migrated synthetic database");
    let use_cases = CatalogueUseCases::new(&factory);

    let root = Category::new(id::<CategoryId>(11), "Desserts", None).unwrap();
    let child = Category::new(id::<CategoryId>(12), "Cakes", Some(root.id())).unwrap();
    assert_eq!(
        use_cases.save_category(&root, None).unwrap(),
        Revision::INITIAL
    );
    assert_eq!(
        use_cases.save_category(&child, None).unwrap(),
        Revision::INITIAL
    );

    let author = Author::new(id::<AuthorId>(21), "Synthetic author").unwrap();
    let preparation =
        PreparationMethod::new(id::<PreparationMethodId>(31), "finely chopped").unwrap();
    let yield_type = YieldType::new(id::<YieldTypeId>(41), "servings", true).unwrap();
    let property = IngredientProperty::new_with_metadata(
        id::<IngredientPropertyId>(51),
        "Protein",
        PropertyKind::Measured(Dimension::Mass),
        PropertySemanticKind::Nutrient,
        PropertyMeasurementBasis::Per100g,
    )
    .unwrap();
    let unit = Unit::new_with_aliases(
        id::<UnitId>(61),
        "gram",
        "g",
        Dimension::Mass,
        vec!["gramme".to_owned()],
    )
    .unwrap();

    use_cases.save_author(&author, None).unwrap();
    use_cases
        .save_preparation_method(&preparation, None)
        .unwrap();
    use_cases.save_yield_type(&yield_type, None).unwrap();
    use_cases.save_ingredient_property(&property, None).unwrap();
    use_cases.save_unit(&unit, None).unwrap();

    let category_rows = use_cases.categories().unwrap();
    assert_eq!(category_rows.len(), 2);
    assert_eq!(
        category_rows
            .iter()
            .find(|row| row.value().id() == child.id())
            .unwrap()
            .value()
            .parent_id(),
        Some(root.id()),
    );
    assert_eq!(use_cases.authors().unwrap()[0].value(), &author);
    assert_eq!(
        use_cases.preparation_methods().unwrap()[0].value(),
        &preparation
    );
    assert_eq!(use_cases.yield_types().unwrap()[0].value(), &yield_type);
    assert_eq!(
        use_cases.ingredient_properties().unwrap()[0].value(),
        &property
    );
    assert_eq!(
        use_cases.units().unwrap()[0].value().aliases(),
        &["gramme".to_owned()]
    );

    let updated_property = IngredientProperty::new_with_metadata(
        property.id(),
        "Protein content",
        PropertyKind::Measured(Dimension::Mass),
        PropertySemanticKind::Nutrient,
        PropertyMeasurementBasis::Per100g,
    )
    .unwrap();
    let property_revision = use_cases
        .save_ingredient_property(&updated_property, Some(Revision::INITIAL))
        .unwrap();
    assert_eq!(property_revision.get(), 2);
    assert!(matches!(
        use_cases.save_ingredient_property(&property, Some(Revision::INITIAL)),
        Err(RepositoryError::Conflict { .. })
    ));
    assert_eq!(
        use_cases.ingredient_properties().unwrap()[0].value(),
        &updated_property
    );

    let updated_root = Category::new(root.id(), "Desserts and sweets", None).unwrap();
    let updated_revision = use_cases
        .save_category(&updated_root, Some(Revision::INITIAL))
        .unwrap();
    assert_eq!(updated_revision.get(), 2);
    let stale = use_cases
        .save_category(&root, Some(Revision::INITIAL))
        .unwrap_err();
    assert!(matches!(stale, RepositoryError::Conflict { .. }));
    let blocked = use_cases
        .delete_category(root.id(), updated_revision)
        .unwrap_err();
    assert!(matches!(
        blocked,
        RepositoryError::Referenced {
            entity: "category",
            ..
        }
    ));
}

#[test]
fn category_cycle_and_duplicate_unit_aliases_are_rejected() {
    let directory = common::TempDirectory::new("catalogue-validation");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("catalogue.sqlite"))
        .expect("open migrated synthetic database");
    let use_cases = CatalogueUseCases::new(&factory);
    let root = Category::new(id::<CategoryId>(71), "Root", None).unwrap();
    let child = Category::new(id::<CategoryId>(72), "Child", Some(root.id())).unwrap();
    let root_revision = use_cases.save_category(&root, None).unwrap();
    use_cases.save_category(&child, None).unwrap();
    let cyclic = Category::new(root.id(), "Root", Some(child.id())).unwrap();
    assert!(matches!(
        use_cases.save_category(&cyclic, Some(root_revision)),
        Err(RepositoryError::Storage(_))
    ));

    assert!(Unit::new_with_aliases(
        id::<UnitId>(73),
        "gram",
        "g",
        Dimension::Mass,
        vec!["g".to_owned()],
    )
    .is_err());
}

#[test]
fn referenced_catalogue_entities_are_not_deleted() {
    let directory = common::TempDirectory::new("catalogue-references");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("catalogue.sqlite"))
        .expect("open migrated synthetic database");
    let use_cases = CatalogueUseCases::new(&factory);
    let author = Author::new(id::<AuthorId>(81), "Credited synthetic author").unwrap();
    use_cases.save_author(&author, None).unwrap();

    factory
        .transaction(|session| {
            session.recipes().insert(
                &krecipes_domain::recipe::Recipe::new(
                    id::<krecipes_domain::identity::RecipeId>(82),
                    "Synthetic recipe",
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                )
                .unwrap(),
            )?;
            Ok(())
        })
        .unwrap();
    let author_id = author.id();
    let author_revision = use_cases.authors().unwrap()[0].revision();
    let connection = rusqlite::Connection::open(directory.path().join("catalogue.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO recipe_authors (recipe_id, author_id, credit_position) VALUES (?1, ?2, 0)",
            rusqlite::params![
                82_u64.to_be_bytes().as_slice(),
                author_id.get().to_be_bytes().as_slice()
            ],
        )
        .unwrap();
    assert!(matches!(
        use_cases.delete_author(author_id, author_revision),
        Err(RepositoryError::Referenced {
            entity: "author",
            ..
        })
    ));
}

#[test]
fn unit_alias_updates_are_revisioned_and_share_the_canonical_name_namespace() {
    let directory = common::TempDirectory::new("unit-alias-namespace");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("catalogue.sqlite"))
        .expect("open migrated synthetic database");
    let use_cases = CatalogueUseCases::new(&factory);
    let unit = Unit::new_with_aliases(
        id::<UnitId>(91),
        "gram",
        "g",
        Dimension::Mass,
        vec!["gramme".to_owned()],
    )
    .unwrap();
    assert_eq!(use_cases.save_unit(&unit, None).unwrap(), Revision::INITIAL);

    let replacement = vec!["gram-mass".to_owned()];
    let revision = use_cases
        .replace_unit_aliases(unit.id(), &replacement, Revision::INITIAL)
        .unwrap();
    assert_eq!(revision.get(), 2);
    assert_eq!(use_cases.unit_aliases(unit.id()).unwrap(), replacement);

    let collision = Unit::new(id::<UnitId>(92), "gram-mass", "gm", Dimension::Mass).unwrap();
    assert!(matches!(
        use_cases.save_unit(&collision, None),
        Err(RepositoryError::Storage(_))
    ));
    assert_eq!(use_cases.units().unwrap().len(), 1);

    use_cases.delete_unit(unit.id(), revision).unwrap();
    assert!(use_cases.units().unwrap().is_empty());
}
