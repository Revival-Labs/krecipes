// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use krecipes_domain::catalogue::{
    validate_catalogue_substitution_references, validate_catalogue_substitutions,
    validate_category_hierarchy, CatalogueError, CatalogueSubstitution, Category,
    IngredientCatalogueItem, PreparationMethod,
};
use krecipes_domain::identity::{
    AuthorId, CategoryId, IngredientCatalogueItemId, IngredientEntryId, IngredientGroupId,
    IngredientPropertyId, InstructionStepId, Position, PreparationMethodId, RatingCriterionId,
    RatingId, RecipeId, UnitId, YieldTypeId,
};
use krecipes_domain::measurement::{
    ConversionError, Dimension, IngredientWeightConversion, Rational, RationalError, Unit,
    UnitConversion,
};
use krecipes_domain::properties::{
    validate_property_values, IngredientProperty, IngredientPropertyValue, PropertyBasis,
    PropertyError, PropertyKind, PropertyMeasurementBasis, PropertySemanticKind,
};
use krecipes_domain::quantity::{
    Decimal, DecimalError, IngredientAmount, Quantity, QuantityRange, QuantityRangeError,
    QuantityUnit, Yield, YieldError, YieldType,
};
use krecipes_domain::ratings::{
    aggregate_ratings, Rating, RatingCriterion, RatingError, RatingScore,
};
use krecipes_domain::recipe::{
    validate_recipe_author_references, validate_recipe_authors, validate_recipe_categories,
    validate_recipe_category_references, Author, IngredientEntry, IngredientGroup, InstructionStep,
    PreparationAssignment, Recipe, RecipeAuthor, RecipeCategory, RecipeError,
    RecipeIngredientAlternative,
};

fn recipe_id(value: u64) -> RecipeId {
    RecipeId::try_from(value).unwrap()
}
fn step_id(value: u64) -> InstructionStepId {
    InstructionStepId::try_from(value).unwrap()
}
fn entry_id(value: u64) -> IngredientEntryId {
    IngredientEntryId::try_from(value).unwrap()
}
fn group_id(value: u64) -> IngredientGroupId {
    IngredientGroupId::try_from(value).unwrap()
}
fn item_id(value: u64) -> IngredientCatalogueItemId {
    IngredientCatalogueItemId::try_from(value).unwrap()
}
fn unit_id(value: u64) -> UnitId {
    UnitId::try_from(value).unwrap()
}
fn preparation_id(value: u64) -> PreparationMethodId {
    PreparationMethodId::try_from(value).unwrap()
}
fn category_id(value: u64) -> CategoryId {
    CategoryId::try_from(value).unwrap()
}
fn author_id(value: u64) -> AuthorId {
    AuthorId::try_from(value).unwrap()
}
fn rating_id(value: u64) -> RatingId {
    RatingId::try_from(value).unwrap()
}
fn criterion_id(value: u64) -> RatingCriterionId {
    RatingCriterionId::try_from(value).unwrap()
}
fn property_id(value: u64) -> IngredientPropertyId {
    IngredientPropertyId::try_from(value).unwrap()
}
fn yield_type_id(value: u64) -> YieldTypeId {
    YieldTypeId::try_from(value).unwrap()
}
fn position(value: u32) -> Position {
    Position::new(value)
}
fn decimal(coefficient: i128, scale: u8) -> Decimal {
    Decimal::new(coefficient, scale).unwrap()
}

fn catalogue_item(id: u64, name: &str) -> IngredientCatalogueItem {
    IngredientCatalogueItem::new(item_id(id), name, Vec::new()).unwrap()
}

#[test]
fn typed_ids_reject_zero_and_preserve_full_nonzero_u64_range() {
    assert!(RecipeId::try_from(0).is_err());
    assert_eq!(RecipeId::try_from(u64::MAX).unwrap().get(), u64::MAX);
    assert_eq!(item_id(7).get(), 7);
}

#[test]
fn decimal_preserves_declared_scale_but_compares_by_numeric_value() {
    let one_point_five = decimal(15, 1);
    let one_point_five_zero = decimal(150, 2);
    assert_eq!(one_point_five, one_point_five_zero);
    assert_eq!(one_point_five_zero.scale(), 2);
    assert_eq!(
        decimal(1, 1).numeric_cmp(decimal(9, 2)),
        std::cmp::Ordering::Greater
    );
    assert_eq!(decimal(-15, 1), decimal(-150, 2));
    assert_eq!(
        decimal(15, 1).checked_add(decimal(25, 2)).unwrap(),
        decimal(175, 2)
    );
    assert_eq!(
        decimal(200, 2).checked_sub(decimal(5, 1)).unwrap(),
        decimal(150, 2)
    );
}

#[test]
fn decimal_parsing_and_formatting_preserve_scale_and_full_coefficient_range() {
    let value: Decimal = "-12.3400".parse().unwrap();
    assert_eq!(value.coefficient(), -123400);
    assert_eq!(value.scale(), 4);
    assert_eq!(value.to_string(), "-12.3400");

    let minimum: Decimal = i128::MIN.to_string().parse().unwrap();
    assert_eq!(minimum.coefficient(), i128::MIN);
    assert_eq!(minimum.to_string(), i128::MIN.to_string());
    assert_eq!("1.".parse::<Decimal>(), Err(DecimalError::InvalidFormat));
    assert_eq!(".5".parse::<Decimal>(), Err(DecimalError::InvalidFormat));
    assert_eq!("1e3".parse::<Decimal>(), Err(DecimalError::InvalidFormat));
    assert_eq!(
        "0.1234567890123456789".parse::<Decimal>(),
        Err(DecimalError::ScaleOutOfRange(19))
    );
}

#[test]
fn decimal_rejects_out_of_range_scale_and_checked_overflow() {
    assert_eq!(Decimal::new(1, 19), Err(DecimalError::ScaleOutOfRange(19)));
    assert_eq!(
        Decimal::new(i128::MAX, 0)
            .unwrap()
            .checked_add(decimal(1, 0)),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        Decimal::new(i128::MIN, 0)
            .unwrap()
            .checked_sub(decimal(1, 0)),
        Err(DecimalError::Overflow)
    );
}

#[test]
fn quantity_ranges_require_matching_units_and_ordered_endpoints() {
    let lower = Quantity::new(decimal(1, 0), QuantityUnit::Specified(unit_id(1)));
    let upper = Quantity::new(decimal(2, 0), QuantityUnit::Specified(unit_id(1)));
    assert!(QuantityRange::new(lower, upper).is_ok());
    let incompatible = Quantity::new(decimal(2, 0), QuantityUnit::Unspecified);
    assert_eq!(
        QuantityRange::new(lower, incompatible),
        Err(QuantityRangeError::IncompatibleUnits)
    );
    assert_eq!(
        QuantityRange::new(upper, lower),
        Err(QuantityRangeError::LowerGreaterThanUpper)
    );
}

#[test]
fn recipe_line_is_independent_of_catalogue_and_keeps_its_own_wording() {
    let entry = IngredientEntry::new(
        entry_id(1),
        recipe_id(1),
        position(0),
        "Grandma's garden greens",
    )
    .unwrap();
    let recipe = Recipe::new(recipe_id(1), "Soup", Vec::new(), Vec::new(), vec![entry]).unwrap();
    assert_eq!(
        recipe.ingredient_entries()[0].wording(),
        "Grandma's garden greens"
    );
    assert_eq!(recipe.ingredient_entries()[0].catalogue_item_id(), None);
    assert!(recipe.validate_catalogue_references(&[]).is_ok());
}

#[test]
fn recipe_rejects_duplicate_positions_and_cross_recipe_group_membership() {
    let duplicate_steps = vec![
        InstructionStep::new(step_id(1), recipe_id(1), position(0), "Mix").unwrap(),
        InstructionStep::new(step_id(2), recipe_id(1), position(0), "Bake").unwrap(),
    ];
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Bread",
            duplicate_steps,
            Vec::new(),
            Vec::new()
        )
        .unwrap_err(),
        RecipeError::DuplicatePosition
    );

    let foreign_group =
        IngredientGroup::new(group_id(4), recipe_id(2), position(0), "Sauce").unwrap();
    let entry = IngredientEntry::new(entry_id(1), recipe_id(1), position(0), "Tomato")
        .unwrap()
        .with_group(group_id(4));
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Pasta",
            Vec::new(),
            vec![foreign_group],
            vec![entry]
        )
        .unwrap_err(),
        RecipeError::WrongAggregateOwner
    );
}

#[test]
fn recipe_checks_group_ownership_and_catalogue_references() {
    let group = IngredientGroup::new(group_id(1), recipe_id(1), position(0), "Vegetables").unwrap();
    let entry = IngredientEntry::new(entry_id(1), recipe_id(1), position(3), "Fresh tomato")
        .unwrap()
        .with_group(group_id(1))
        .with_catalogue_item(item_id(10));
    let recipe = Recipe::new(recipe_id(1), "Salad", Vec::new(), vec![group], vec![entry]).unwrap();
    assert_eq!(
        recipe.validate_catalogue_references(&[]),
        Err(RecipeError::MissingCatalogueItem)
    );
    assert!(recipe
        .validate_catalogue_references(&[catalogue_item(10, "Tomato")])
        .is_ok());
}

#[test]
fn catalogue_substitutions_and_recipe_alternatives_are_separate_relations() {
    let catalogue_forward =
        CatalogueSubstitution::new(item_id(1), item_id(2), position(0)).unwrap();
    let catalogue_reverse =
        CatalogueSubstitution::new(item_id(2), item_id(1), position(0)).unwrap();
    assert!(validate_catalogue_substitutions(&[catalogue_forward, catalogue_reverse]).is_ok());
    assert_eq!(
        CatalogueSubstitution::new(item_id(1), item_id(1), position(0)).unwrap_err(),
        CatalogueError::SelfSubstitution
    );

    let alternative = RecipeIngredientAlternative::new(entry_id(1), item_id(2), position(0));
    let entry = IngredientEntry::new(entry_id(1), recipe_id(1), position(0), "Butter")
        .unwrap()
        .with_catalogue_item(item_id(1))
        .with_alternatives(vec![alternative]);
    let recipe = Recipe::new(recipe_id(1), "Cake", Vec::new(), Vec::new(), vec![entry]).unwrap();
    assert_eq!(
        recipe.ingredient_entries()[0].catalogue_item_id(),
        Some(item_id(1))
    );
    assert_eq!(
        recipe.ingredient_entries()[0].alternatives()[0].ingredient_entry_id(),
        entry_id(1)
    );
    assert_eq!(
        recipe.ingredient_entries()[0].alternatives()[0].catalogue_item_id(),
        item_id(2)
    );
    assert!(recipe
        .validate_catalogue_references(&[catalogue_item(1, "Butter"), catalogue_item(2, "Oil")])
        .is_ok());

    let unlinked_entry =
        IngredientEntry::new(entry_id(3), recipe_id(1), position(0), "Plant-based option")
            .unwrap()
            .with_alternatives(vec![RecipeIngredientAlternative::new(
                entry_id(3),
                item_id(2),
                position(0),
            )]);
    let unlinked_recipe = Recipe::new(
        recipe_id(1),
        "Cake",
        Vec::new(),
        Vec::new(),
        vec![unlinked_entry],
    )
    .unwrap();
    assert_eq!(
        unlinked_recipe.ingredient_entries()[0].catalogue_item_id(),
        None
    );
    assert!(unlinked_recipe
        .validate_catalogue_references(&[catalogue_item(2, "Oil")])
        .is_ok());

    let foreign_owner = IngredientEntry::new(entry_id(2), recipe_id(1), position(0), "Butter")
        .unwrap()
        .with_alternatives(vec![RecipeIngredientAlternative::new(
            entry_id(99),
            item_id(2),
            position(0),
        )]);
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Cake",
            Vec::new(),
            Vec::new(),
            vec![foreign_owner]
        )
        .unwrap_err(),
        RecipeError::WrongAlternativeOwner
    );
}

#[test]
fn catalogue_substitutions_reject_duplicate_pairs_positions_and_missing_items() {
    let first = CatalogueSubstitution::new(item_id(1), item_id(2), position(0)).unwrap();
    let duplicate_pair = CatalogueSubstitution::new(item_id(1), item_id(2), position(1)).unwrap();
    assert_eq!(
        validate_catalogue_substitutions(&[first, duplicate_pair]),
        Err(CatalogueError::DuplicateSubstitution)
    );

    let duplicate_position =
        CatalogueSubstitution::new(item_id(1), item_id(3), position(0)).unwrap();
    assert_eq!(
        validate_catalogue_substitutions(&[first, duplicate_position]),
        Err(CatalogueError::DuplicateSubstitutionPosition)
    );
    assert_eq!(
        validate_catalogue_substitution_references(&[first], &[catalogue_item(1, "A")]),
        Err(CatalogueError::MissingCatalogueItem)
    );
    assert!(validate_catalogue_substitution_references(
        &[first],
        &[catalogue_item(1, "A"), catalogue_item(2, "B")],
    )
    .is_ok());
}

#[test]
fn recipe_alternatives_reject_primary_duplicates_and_duplicate_order() {
    let primary_duplicate = IngredientEntry::new(entry_id(1), recipe_id(1), position(0), "Butter")
        .unwrap()
        .with_catalogue_item(item_id(1))
        .with_alternatives(vec![RecipeIngredientAlternative::new(
            entry_id(1),
            item_id(1),
            position(0),
        )]);
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Cake",
            Vec::new(),
            Vec::new(),
            vec![primary_duplicate]
        )
        .unwrap_err(),
        RecipeError::AlternativeIsPrimaryItem
    );

    let duplicate_positions =
        IngredientEntry::new(entry_id(1), recipe_id(1), position(0), "Butter")
            .unwrap()
            .with_alternatives(vec![
                RecipeIngredientAlternative::new(entry_id(1), item_id(2), position(0)),
                RecipeIngredientAlternative::new(entry_id(1), item_id(3), position(0)),
            ]);
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Cake",
            Vec::new(),
            Vec::new(),
            vec![duplicate_positions]
        )
        .unwrap_err(),
        RecipeError::DuplicateAlternativePosition
    );

    let duplicate_candidates =
        IngredientEntry::new(entry_id(2), recipe_id(1), position(0), "Butter")
            .unwrap()
            .with_alternatives(vec![
                RecipeIngredientAlternative::new(entry_id(2), item_id(2), position(0)),
                RecipeIngredientAlternative::new(entry_id(2), item_id(2), position(1)),
            ]);
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Cake",
            Vec::new(),
            Vec::new(),
            vec![duplicate_candidates]
        )
        .unwrap_err(),
        RecipeError::DuplicateAlternative
    );
}

#[test]
fn ingredient_amounts_reject_negative_exact_and_range_endpoints() {
    let negative_exact = IngredientEntry::new(entry_id(1), recipe_id(1), position(0), "Salt")
        .unwrap()
        .with_amount(IngredientAmount::Exact(Quantity::new(
            decimal(-1, 0),
            QuantityUnit::Unspecified,
        )));
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Soup",
            Vec::new(),
            Vec::new(),
            vec![negative_exact]
        )
        .unwrap_err(),
        RecipeError::NegativeIngredientAmount
    );

    let range = QuantityRange::new(
        Quantity::new(decimal(0, 0), QuantityUnit::Unspecified),
        Quantity::new(decimal(-1, 0), QuantityUnit::Unspecified),
    );
    assert_eq!(range, Err(QuantityRangeError::LowerGreaterThanUpper));

    let negative_lower = IngredientEntry::new(entry_id(2), recipe_id(1), position(0), "Pepper")
        .unwrap()
        .with_amount(IngredientAmount::Range(
            QuantityRange::new(
                Quantity::new(decimal(-2, 0), QuantityUnit::Unspecified),
                Quantity::new(decimal(1, 0), QuantityUnit::Unspecified),
            )
            .unwrap(),
        ));
    assert_eq!(
        Recipe::new(
            recipe_id(1),
            "Soup",
            Vec::new(),
            Vec::new(),
            vec![negative_lower]
        )
        .unwrap_err(),
        RecipeError::NegativeIngredientAmount
    );
}

#[test]
fn category_hierarchy_rejects_missing_parent_and_cycles() {
    let parent = Category::new(category_id(1), "Food", None).unwrap();
    let child = Category::new(category_id(2), "Dessert", Some(category_id(1))).unwrap();
    assert!(validate_category_hierarchy(&[parent.clone(), child]).is_ok());
    let a = Category::new(category_id(10), "A", Some(category_id(11))).unwrap();
    let b = Category::new(category_id(11), "B", Some(category_id(10))).unwrap();
    assert_eq!(
        validate_category_hierarchy(&[a, b]),
        Err(CatalogueError::CategoryCycle)
    );
    let orphan = Category::new(category_id(12), "Orphan", Some(category_id(99))).unwrap();
    assert_eq!(
        validate_category_hierarchy(&[orphan]),
        Err(CatalogueError::MissingCategoryParent)
    );
}

#[test]
fn preparation_methods_and_associations_are_typed_and_ordered() {
    assert!(PreparationMethod::new(preparation_id(1), "Diced").is_ok());
    let entry = IngredientEntry::new(entry_id(1), recipe_id(1), position(0), "Onion")
        .unwrap()
        .with_preparations(vec![
            PreparationAssignment::new(preparation_id(1), position(0)),
            PreparationAssignment::new(preparation_id(2), position(4)),
        ]);
    let recipe = Recipe::new(recipe_id(1), "Soup", Vec::new(), Vec::new(), vec![entry]).unwrap();
    assert_eq!(
        recipe.validate_preparation_references(&[]),
        Err(RecipeError::MissingPreparationMethod)
    );
    assert!(recipe
        .validate_preparation_references(&[
            PreparationMethod::new(preparation_id(1), "Diced").unwrap(),
            PreparationMethod::new(preparation_id(2), "Sliced").unwrap(),
        ])
        .is_ok());
}

#[test]
fn rational_conversions_are_exact_and_dimension_checked() {
    let grams = Unit::new(unit_id(1), "gram", "g", Dimension::Mass).unwrap();
    let kilograms = Unit::new(unit_id(2), "kilogram", "kg", Dimension::Mass).unwrap();
    let millilitres = Unit::new(unit_id(3), "millilitre", "ml", Dimension::Volume).unwrap();

    let half = Rational::non_zero(1, 2).unwrap();
    let identity_offset = Rational::new(0, 1).unwrap();
    let conversion = UnitConversion::new(unit_id(1), unit_id(2), half, identity_offset).unwrap();
    assert!(conversion.validate_units(&grams, &kilograms).is_ok());
    assert_eq!(conversion.convert(decimal(1, 0)).unwrap(), decimal(5, 1));
    let incompatible = UnitConversion::new(unit_id(1), unit_id(3), half, identity_offset).unwrap();
    assert_eq!(
        incompatible.validate_units(&grams, &millilitres),
        Err(ConversionError::IncompatibleDimensions)
    );

    let repeating = UnitConversion::new(
        unit_id(1),
        unit_id(2),
        Rational::non_zero(1, 3).unwrap(),
        identity_offset,
    )
    .unwrap();
    assert_eq!(
        repeating.convert(decimal(1, 0)),
        Err(ConversionError::InexactResult)
    );
    assert_eq!(
        Rational::new(1, 0),
        Err(RationalError::NonPositiveDenominator)
    );
}

#[test]
fn affine_temperature_conversion_is_explicit_and_exact() {
    let celsius = Unit::new(unit_id(1), "Celsius", "°C", Dimension::Temperature).unwrap();
    let fahrenheit = Unit::new(unit_id(2), "Fahrenheit", "°F", Dimension::Temperature).unwrap();
    let conversion = UnitConversion::new(
        unit_id(1),
        unit_id(2),
        Rational::non_zero(9, 5).unwrap(),
        Rational::new(32, 1).unwrap(),
    )
    .unwrap();
    assert!(conversion.validate_units(&celsius, &fahrenheit).is_ok());
    assert_eq!(conversion.convert(decimal(0, 0)).unwrap(), decimal(32, 0));
}

#[test]
fn ingredient_weight_conversion_requires_ingredient_context_and_mass_target() {
    let cups = Unit::new(unit_id(1), "cup", "cup", Dimension::Volume).unwrap();
    let grams = Unit::new(unit_id(2), "gram", "g", Dimension::Mass).unwrap();
    let minutes = Unit::new(unit_id(3), "minute", "min", Dimension::Time).unwrap();
    let conversion = IngredientWeightConversion::new(
        item_id(1),
        unit_id(1),
        unit_id(2),
        None,
        Rational::non_zero(120, 1).unwrap(),
    )
    .unwrap();
    assert!(conversion.validate_units(&cups, &grams).is_ok());
    let incompatible = IngredientWeightConversion::new(
        item_id(1),
        unit_id(3),
        unit_id(2),
        None,
        Rational::non_zero(120, 1).unwrap(),
    )
    .unwrap();
    assert_eq!(
        incompatible.validate_units(&minutes, &grams),
        Err(ConversionError::IncompatibleDimensions)
    );
    assert_eq!(
        conversion.validate_references(&[], &[]),
        Err(ConversionError::MissingCatalogueItem)
    );
    assert!(conversion
        .validate_references(&[catalogue_item(1, "Flour")], &[])
        .is_ok());
}

#[test]
fn yield_policy_distinguishes_unit_bearing_and_unitless_types() {
    let count = YieldType::new(yield_type_id(1), "servings", true).unwrap();
    let batch = YieldType::new(yield_type_id(2), "batch", false).unwrap();
    assert_eq!(
        Yield::new(decimal(2, 0), &count, None),
        Err(YieldError::MissingRequiredUnit)
    );
    assert_eq!(
        Yield::new(decimal(-1, 0), &batch, None),
        Err(YieldError::NegativeAmount)
    );
    assert!(Yield::new(decimal(2, 0), &count, Some(unit_id(1))).is_ok());
}

#[test]
fn ratings_reject_duplicate_and_unknown_criteria() {
    let first = RatingScore::new(criterion_id(1), decimal(4, 0));
    let duplicate = RatingScore::new(criterion_id(1), decimal(5, 0));
    assert_eq!(
        Rating::new(
            rating_id(1),
            recipe_id(1),
            None,
            None,
            vec![first, duplicate]
        )
        .unwrap_err(),
        RatingError::DuplicateCriterion
    );
    let criterion = RatingCriterion::new(criterion_id(1), "Taste").unwrap();
    let rating = Rating::new(
        rating_id(2),
        recipe_id(1),
        Some("Guest".into()),
        None,
        vec![first],
    )
    .unwrap();
    assert!(rating.validate_criteria(&[criterion]).is_ok());
    assert_eq!(
        rating.validate_criteria(&[]),
        Err(RatingError::UnknownCriterion)
    );

    let invalid_low = RatingScore::new(criterion_id(2), decimal(0, 0));
    assert_eq!(
        Rating::new(rating_id(3), recipe_id(1), None, None, vec![invalid_low]),
        Err(RatingError::InvalidScore)
    );
    let invalid_fraction = RatingScore::new(criterion_id(2), decimal(45, 1));
    assert_eq!(
        Rating::new(
            rating_id(4),
            recipe_id(1),
            None,
            None,
            vec![invalid_fraction]
        ),
        Err(RatingError::InvalidScore)
    );
    let invalid_high = RatingScore::new(criterion_id(2), decimal(6, 0));
    assert_eq!(
        Rating::new(rating_id(6), recipe_id(1), None, None, vec![invalid_high]),
        Err(RatingError::InvalidScore)
    );
    assert_eq!(
        Rating::new(rating_id(5), recipe_id(1), None, None, Vec::new()),
        Err(RatingError::EmptyScores)
    );
}

#[test]
fn rating_aggregates_weight_each_rating_equally_and_round_half_up() {
    let taste = criterion_id(1);
    let texture = criterion_id(2);
    let first = Rating::new(
        rating_id(1),
        recipe_id(1),
        Some("Guest A".into()),
        None,
        vec![
            RatingScore::new(taste, decimal(4, 0)),
            RatingScore::new(texture, decimal(5, 0)),
        ],
    )
    .unwrap();
    let second = Rating::new(
        rating_id(2),
        recipe_id(1),
        Some("Guest B".into()),
        None,
        vec![RatingScore::new(taste, decimal(3, 0))],
    )
    .unwrap();

    let aggregate = aggregate_ratings(&[first.clone(), second]).unwrap();
    assert_eq!(aggregate.rating_count(), 2);
    assert_eq!(aggregate.average_hundredths(), Some(375));
    assert_eq!(
        aggregate.criterion(taste).unwrap().average_hundredths(),
        350
    );
    assert_eq!(aggregate.criterion(taste).unwrap().sample_count(), 2);
    assert_eq!(
        aggregate.criterion(texture).unwrap().average_hundredths(),
        500
    );
    assert_eq!(aggregate.criterion(texture).unwrap().sample_count(), 1);
    assert_eq!(aggregate.criteria()[0].criterion_id(), taste);
    assert_eq!(aggregate.criteria()[1].criterion_id(), texture);
    assert_eq!(
        aggregate_ratings(&[first.clone(), first.clone()]),
        Err(RatingError::DuplicateRating)
    );
    let other_recipe = Rating::new(
        rating_id(3),
        recipe_id(99),
        None,
        None,
        vec![RatingScore::new(taste, decimal(4, 0))],
    )
    .unwrap();
    assert_eq!(
        aggregate_ratings(&[first, other_recipe]),
        Err(RatingError::MismatchedRecipe)
    );
}

#[test]
fn rating_aggregation_handles_empty_sets_and_half_up_ties_deterministically() {
    assert_eq!(aggregate_ratings(&[]).unwrap().average_hundredths(), None);

    // 17 / 8 = 2.125, which rounds to 2.13 stars at the per-rating stage.
    let first_values = [1_i128, 2, 2, 2, 2, 2, 3, 3];
    let first_scores = first_values
        .iter()
        .enumerate()
        .map(|(index, value)| RatingScore::new(criterion_id(index as u64 + 1), decimal(*value, 0)))
        .collect();
    let first = Rating::new(rating_id(10), recipe_id(2), None, None, first_scores).unwrap();

    // 53 / 25 = 2.12. The equal-weight recipe mean is (2.13 + 2.12) / 2 = 2.125,
    // and must round HALF_UP to 2.13 rather than depending on binary floating point.
    let second_values = (0..22).map(|_| 2_i128).chain((0..3).map(|_| 3_i128));
    let second_scores = second_values
        .enumerate()
        .map(|(index, value)| RatingScore::new(criterion_id(index as u64 + 1), decimal(value, 0)))
        .collect();
    let second = Rating::new(rating_id(11), recipe_id(2), None, None, second_scores).unwrap();

    let aggregate = aggregate_ratings(&[first, second]).unwrap();
    assert_eq!(aggregate.average_hundredths(), Some(213));
}

#[test]
fn recipe_category_and_author_associations_reject_duplicate_pairs() {
    let links = [
        RecipeCategory::new(recipe_id(1), category_id(1)),
        RecipeCategory::new(recipe_id(1), category_id(1)),
    ];
    assert_eq!(
        validate_recipe_categories(recipe_id(1), &links),
        Err(RecipeError::DuplicateAssociation)
    );
    let authors = [
        RecipeAuthor::new(recipe_id(1), author_id(1)),
        RecipeAuthor::new(recipe_id(1), author_id(1)),
    ];
    assert_eq!(
        validate_recipe_authors(recipe_id(1), &authors),
        Err(RecipeError::DuplicateAssociation)
    );
    let author = Author::new(author_id(1), "Recipe credit").unwrap();
    assert_eq!(
        validate_recipe_author_references(
            recipe_id(1),
            &[RecipeAuthor::new(recipe_id(1), author_id(2))],
            std::slice::from_ref(&author)
        ),
        Err(RecipeError::MissingAuthor)
    );
    assert!(validate_recipe_author_references(
        recipe_id(1),
        &[RecipeAuthor::new(recipe_id(1), author_id(1))],
        &[author]
    )
    .is_ok());
    let category = Category::new(category_id(1), "Dessert", None).unwrap();
    assert_eq!(
        validate_recipe_category_references(
            recipe_id(1),
            &[RecipeCategory::new(recipe_id(1), category_id(2))],
            std::slice::from_ref(&category)
        ),
        Err(RecipeError::MissingCategory)
    );
    assert!(validate_recipe_category_references(
        recipe_id(1),
        &[RecipeCategory::new(recipe_id(1), category_id(1))],
        &[category]
    )
    .is_ok());
}

#[test]
fn recipe_quantity_and_yield_units_are_validated_against_the_unit_snapshot() {
    let entry = IngredientEntry::new(entry_id(1), recipe_id(1), position(0), "Water")
        .unwrap()
        .with_amount(IngredientAmount::Exact(Quantity::new(
            decimal(250, 0),
            QuantityUnit::Specified(unit_id(99)),
        )));
    let recipe = Recipe::new(recipe_id(1), "Water", Vec::new(), Vec::new(), vec![entry]).unwrap();
    assert_eq!(
        recipe.validate_unit_references(&[]),
        Err(RecipeError::MissingUnit)
    );
    let litre = Unit::new(unit_id(99), "litre", "l", Dimension::Volume).unwrap();
    assert!(recipe.validate_unit_references(&[litre]).is_ok());
}

#[test]
fn property_values_validate_dimensions_basis_and_uniqueness() {
    let grams = Unit::new(unit_id(1), "gram", "g", Dimension::Mass).unwrap();
    let millilitres = Unit::new(unit_id(2), "millilitre", "ml", Dimension::Volume).unwrap();
    let property = IngredientProperty::new(
        property_id(1),
        "Protein",
        PropertyKind::Measured(Dimension::Mass),
    )
    .unwrap();
    let good = IngredientPropertyValue::new(
        item_id(1),
        property_id(1),
        decimal(10, 0),
        Some(unit_id(1)),
        PropertyBasis::PerUnit(unit_id(1)),
    );
    assert!(good
        .validate_against(&property, std::slice::from_ref(&grams))
        .is_ok());
    let bad_dimension = IngredientPropertyValue::new(
        item_id(1),
        property_id(1),
        decimal(10, 0),
        Some(unit_id(2)),
        PropertyBasis::Absolute,
    );
    assert_eq!(
        bad_dimension.validate_against(&property, &[millilitres]),
        Err(PropertyError::IncompatibleDimension)
    );
    assert_eq!(
        validate_property_values(&[good, good]),
        Err(PropertyError::DuplicateValue)
    );
}

#[test]
fn unit_aliases_and_property_metadata_are_explicit_and_deterministic() {
    assert!(Unit::new_with_aliases(
        unit_id(10),
        "gram",
        "g",
        Dimension::Mass,
        vec!["g".to_owned()],
    )
    .is_err());

    let valid = Unit::new_with_aliases(
        unit_id(11),
        "gram",
        "g",
        Dimension::Mass,
        vec![" gramme ".to_owned(), "gram-mass".to_owned()],
    )
    .unwrap();
    assert_eq!(
        valid.aliases(),
        &["gramme".to_owned(), "gram-mass".to_owned()]
    );

    let property = IngredientProperty::new_with_metadata(
        property_id(12),
        "Protein",
        PropertyKind::Measured(Dimension::Mass),
        PropertySemanticKind::Nutrient,
        PropertyMeasurementBasis::Per100g,
    )
    .unwrap();
    assert_eq!(property.semantic_kind(), PropertySemanticKind::Nutrient);
    assert_eq!(
        property.measurement_basis(),
        PropertyMeasurementBasis::Per100g
    );
}

#[test]
fn recipe_prep_time_and_duplication_preserve_values_with_fresh_owned_ids() {
    let source_id = recipe_id(20);
    let group = IngredientGroup::new(group_id(21), source_id, position(0), "Sauce").unwrap();
    let step = InstructionStep::new(step_id(22), source_id, position(0), "Stir gently").unwrap();
    let entry = IngredientEntry::new(entry_id(23), source_id, position(0), "tomatoes")
        .unwrap()
        .with_group(group.id());
    let source = Recipe::new(
        source_id,
        "Synthetic sauce",
        vec![step],
        vec![group],
        vec![entry],
    )
    .unwrap()
    .with_prep_time_minutes(Some(0));

    let duplicate = source
        .duplicate_with_ids(
            recipe_id(30),
            &[step_id(31)],
            &[group_id(32)],
            &[entry_id(33)],
        )
        .unwrap();
    assert_eq!(source.prep_time_minutes(), Some(0));
    assert_eq!(duplicate.prep_time_minutes(), Some(0));
    assert_ne!(
        duplicate.instruction_steps()[0].id(),
        source.instruction_steps()[0].id()
    );
    assert_ne!(
        duplicate.ingredient_groups()[0].id(),
        source.ingredient_groups()[0].id()
    );
    assert_ne!(
        duplicate.ingredient_entries()[0].id(),
        source.ingredient_entries()[0].id()
    );
    assert_eq!(
        duplicate.ingredient_entries()[0].group_id(),
        Some(group_id(32))
    );

    let unknown = Recipe::new(
        recipe_id(40),
        "Unknown prep time",
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    assert_eq!(unknown.prep_time_minutes(), None);
}
