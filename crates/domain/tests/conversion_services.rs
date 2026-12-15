// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use krecipes_domain::catalogue::{IngredientCatalogueItem, PreparationMethod};
use krecipes_domain::conversions::{
    ConversionServiceError, IngredientWeightConversionService, UnitConversionService,
};
use krecipes_domain::identity::{IngredientCatalogueItemId, PreparationMethodId, UnitId};
use krecipes_domain::measurement::{
    Dimension, IngredientWeightConversion, Rational, Unit, UnitConversion,
};
use krecipes_domain::quantity::{Decimal, Quantity, QuantityRange, QuantityUnit};

fn unit(id: u64, name: &str, dimension: Dimension) -> Unit {
    Unit::new(
        UnitId::try_from_u64(id).expect("non-zero unit ID"),
        name,
        name,
        dimension,
    )
    .expect("valid unit")
}

fn decimal(value: &str) -> Decimal {
    value.parse().expect("valid exact decimal")
}

#[test]
fn generic_conversion_uses_explicit_rules_and_exact_inverse_when_available() {
    let kilogram = unit(1, "kg", Dimension::Mass);
    let gram = unit(2, "g", Dimension::Mass);
    let rule = UnitConversion::new(
        kilogram.id(),
        gram.id(),
        Rational::non_zero(1000, 1).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .unwrap();
    let units = [kilogram.clone(), gram.clone()];
    let rules = [rule];
    let service = UnitConversionService::new(&units, &rules);

    assert_eq!(
        service.convert(decimal("1.25"), kilogram.id(), gram.id()),
        Ok(decimal("1250"))
    );
    assert_eq!(
        service.convert(decimal("1250"), gram.id(), kilogram.id()),
        Ok(decimal("1.25"))
    );
}

#[test]
fn conversion_preserves_input_scale_and_range_endpoints() {
    let kilogram = unit(1, "kg", Dimension::Mass);
    let gram = unit(2, "g", Dimension::Mass);
    let rule = UnitConversion::new(
        kilogram.id(),
        gram.id(),
        Rational::non_zero(1000, 1).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .unwrap();
    let units = [kilogram.clone(), gram.clone()];
    let rules = [rule];
    let service = UnitConversionService::new(&units, &rules);
    let lower = Decimal::new(100, 2).unwrap();
    let upper = Decimal::new(250, 2).unwrap();
    let range = QuantityRange::new(
        Quantity::new(lower, QuantityUnit::Specified(kilogram.id())),
        Quantity::new(upper, QuantityUnit::Specified(kilogram.id())),
    )
    .unwrap();

    let converted = service
        .convert_range(range, kilogram.id(), gram.id())
        .unwrap();
    assert_eq!(converted.lower().amount().coefficient(), 100_000);
    assert_eq!(converted.lower().amount().scale(), 2);
    assert_eq!(converted.upper().amount().coefficient(), 250_000);
    assert_eq!(converted.upper().amount().scale(), 2);
    assert_eq!(converted.lower().unit(), QuantityUnit::Specified(gram.id()));
}

#[test]
fn affine_temperature_conversion_is_exact() {
    let celsius = unit(1, "C", Dimension::Temperature);
    let fahrenheit = unit(2, "F", Dimension::Temperature);
    let rule = UnitConversion::new(
        celsius.id(),
        fahrenheit.id(),
        Rational::new(9, 5).unwrap(),
        Rational::new(32, 1).unwrap(),
    )
    .unwrap();
    let units = [celsius.clone(), fahrenheit.clone()];
    let rules = [rule];
    let service = UnitConversionService::new(&units, &rules);

    assert_eq!(
        service.convert(decimal("0"), celsius.id(), fahrenheit.id()),
        Ok(decimal("32"))
    );
    assert_eq!(
        service.convert(decimal("32"), fahrenheit.id(), celsius.id()),
        Ok(decimal("0"))
    );
}

#[test]
fn conflicting_explicit_reverse_definitions_are_rejected() {
    let kilogram = unit(1, "kg", Dimension::Mass);
    let gram = unit(2, "g", Dimension::Mass);
    let forward = UnitConversion::new(
        kilogram.id(),
        gram.id(),
        Rational::new(1000, 1).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .unwrap();
    let conflicting_reverse = UnitConversion::new(
        gram.id(),
        kilogram.id(),
        Rational::new(1, 999).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .unwrap();
    let units = [kilogram.clone(), gram.clone()];
    let rules = [forward, conflicting_reverse];
    let service = UnitConversionService::new(&units, &rules);

    assert_eq!(
        service.convert(decimal("1000"), gram.id(), kilogram.id()),
        Err(ConversionServiceError::InvalidConversionDefinition)
    );
}

#[test]
fn missing_generic_conversion_is_reported_explicitly() {
    let gram = unit(1, "g", Dimension::Mass);
    let kilogram = unit(2, "kg", Dimension::Mass);
    let units = [gram.clone(), kilogram.clone()];
    let service = UnitConversionService::new(&units, &[]);

    assert_eq!(
        service.convert(decimal("1"), gram.id(), kilogram.id()),
        Err(ConversionServiceError::MissingUnitConversion {
            from: gram.id(),
            to: kilogram.id(),
        })
    );
}

#[test]
fn generic_conversion_rejects_cross_dimension_rules() {
    let gram = unit(1, "g", Dimension::Mass);
    let millilitre = unit(2, "ml", Dimension::Volume);
    let rule = UnitConversion::new(
        gram.id(),
        millilitre.id(),
        Rational::new(1, 1).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .unwrap();
    let units = [gram.clone(), millilitre.clone()];
    let rules = [rule];
    let service = UnitConversionService::new(&units, &rules);

    assert_eq!(
        service.convert(decimal("1"), gram.id(), millilitre.id()),
        Err(ConversionServiceError::Domain(
            krecipes_domain::measurement::ConversionError::IncompatibleDimensions
        ))
    );
}

#[test]
fn repeating_decimal_is_reported_instead_of_rounded() {
    let source = unit(1, "a", Dimension::Mass);
    let target = unit(2, "b", Dimension::Mass);
    let rule = UnitConversion::new(
        source.id(),
        target.id(),
        Rational::new(1, 3).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .unwrap();
    let units = [source.clone(), target.clone()];
    let rules = [rule];
    let service = UnitConversionService::new(&units, &rules);

    assert_eq!(
        service.convert(decimal("1"), source.id(), target.id()),
        Err(ConversionServiceError::Domain(
            krecipes_domain::measurement::ConversionError::InexactResult
        ))
    );
}

#[test]
fn arithmetic_overflow_is_reported_without_wrapping() {
    let source = unit(1, "source", Dimension::Mass);
    let target = unit(2, "target", Dimension::Mass);
    let rule = UnitConversion::new(
        source.id(),
        target.id(),
        Rational::new(2, 1).unwrap(),
        Rational::new(0, 1).unwrap(),
    )
    .unwrap();
    let units = [source.clone(), target.clone()];
    let rules = [rule];
    let service = UnitConversionService::new(&units, &rules);
    let maximum = Decimal::new(i128::MAX, 0).unwrap();

    assert_eq!(
        service.convert(maximum, source.id(), target.id()),
        Err(ConversionServiceError::Domain(
            krecipes_domain::measurement::ConversionError::Overflow
        ))
    );
}

#[test]
fn ingredient_weight_conversion_requires_an_exact_contextual_rule() {
    let cup = unit(1, "cup", Dimension::Volume);
    let gram = unit(2, "g", Dimension::Mass);
    let ingredient_id = IngredientCatalogueItemId::try_from_u64(7).unwrap();
    let ingredient = IngredientCatalogueItem::new(ingredient_id, "flour", Vec::new()).unwrap();
    let method_id = PreparationMethodId::try_from_u64(9).unwrap();
    let method = PreparationMethod::new(method_id, "sifted").unwrap();
    let rule = IngredientWeightConversion::new(
        ingredient_id,
        cup.id(),
        gram.id(),
        Some(method_id),
        Rational::new(120, 1).unwrap(),
    )
    .unwrap();
    let units = [cup.clone(), gram.clone()];
    let ingredients = [ingredient];
    let preparations = [method];
    let rules = [rule];
    let service =
        IngredientWeightConversionService::new(&units, &ingredients, &preparations, &rules);

    assert_eq!(
        service.convert(
            decimal("2"),
            ingredient_id,
            cup.id(),
            gram.id(),
            Some(method_id)
        ),
        Ok(decimal("240"))
    );
    assert_eq!(
        service.convert(
            decimal("240"),
            ingredient_id,
            gram.id(),
            cup.id(),
            Some(method_id)
        ),
        Ok(decimal("2"))
    );
    assert!(matches!(
        service.convert(decimal("2"), ingredient_id, cup.id(), gram.id(), None),
        Err(ConversionServiceError::MissingIngredientWeightConversion { .. })
    ));
}
