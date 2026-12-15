// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::catalogue::{IngredientCatalogueItem, PreparationMethod};
use crate::identity::{IngredientCatalogueItemId, PreparationMethodId, UnitId};
use crate::measurement::{
    ConversionError, IngredientWeightConversion, Rational, Unit, UnitConversion,
};
use crate::quantity::{Decimal, Quantity, QuantityRange, QuantityUnit};

/// A missing conversion is distinct from invalid dimensions or inexact arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionServiceError {
    MissingUnit(UnitId),
    MissingUnitConversion {
        from: UnitId,
        to: UnitId,
    },
    MissingIngredientWeightConversion {
        ingredient: IngredientCatalogueItemId,
        from: UnitId,
        to: UnitId,
        preparation: Option<PreparationMethodId>,
    },
    InvalidConversionDefinition,
    Domain(ConversionError),
}

/// Resolves only explicitly defined, directional generic unit conversions.
///
/// This service does not search conversion graphs. When only the opposite directional
/// definition exists, it derives that rule's exact mathematical inverse. If both directions
/// are stored, they must agree as exact inverses or the definition set is rejected.
pub struct UnitConversionService<'a> {
    units: &'a [Unit],
    conversions: &'a [UnitConversion],
}

impl<'a> UnitConversionService<'a> {
    pub const fn new(units: &'a [Unit], conversions: &'a [UnitConversion]) -> Self {
        Self { units, conversions }
    }

    pub fn convert(
        &self,
        value: Decimal,
        from: UnitId,
        to: UnitId,
    ) -> Result<Decimal, ConversionServiceError> {
        let source = self
            .units
            .iter()
            .find(|unit| unit.id() == from)
            .ok_or(ConversionServiceError::MissingUnit(from))?;
        let target = self
            .units
            .iter()
            .find(|unit| unit.id() == to)
            .ok_or(ConversionServiceError::MissingUnit(to))?;

        if from == to {
            return Ok(value);
        }

        let direct: Vec<_> = self
            .conversions
            .iter()
            .filter(|rule| rule.from() == from && rule.to() == to)
            .copied()
            .collect();
        let reverse: Vec<_> = self
            .conversions
            .iter()
            .filter(|rule| rule.from() == to && rule.to() == from)
            .copied()
            .collect();
        if direct.len() > 1 || reverse.len() > 1 {
            return Err(ConversionServiceError::InvalidConversionDefinition);
        }
        let conversion = match (direct.first(), reverse.first()) {
            (Some(direct), Some(reverse)) => {
                let reverse_inverse = inverse_rule(reverse)?;
                if direct.factor() != reverse_inverse.factor()
                    || direct.offset() != reverse_inverse.offset()
                {
                    return Err(ConversionServiceError::InvalidConversionDefinition);
                }
                *direct
            }
            (Some(direct), None) => *direct,
            (None, Some(reverse)) => inverse_rule(reverse)?,
            (None, None) => {
                return Err(ConversionServiceError::MissingUnitConversion { from, to });
            }
        };
        conversion
            .validate_units(source, target)
            .map_err(ConversionServiceError::Domain)?;
        let converted = conversion
            .convert(value)
            .map_err(ConversionServiceError::Domain)?;
        preserve_input_scale(converted, value.scale())
    }

    /// Convert both inclusive range endpoints using the same explicit directional rule.
    pub fn convert_range(
        &self,
        range: QuantityRange,
        from: UnitId,
        to: UnitId,
    ) -> Result<QuantityRange, ConversionServiceError> {
        let expected_unit = QuantityUnit::Specified(from);
        if range.lower().unit() != expected_unit || range.upper().unit() != expected_unit {
            return Err(ConversionServiceError::InvalidConversionDefinition);
        }
        let lower = self.convert(range.lower().amount(), from, to)?;
        let upper = self.convert(range.upper().amount(), from, to)?;
        QuantityRange::new(
            Quantity::new(lower, QuantityUnit::Specified(to)),
            Quantity::new(upper, QuantityUnit::Specified(to)),
        )
        .map_err(|_| ConversionServiceError::InvalidConversionDefinition)
    }
}

/// Performs ingredient-specific amount-to-mass conversion using an exact catalogue rule.
///
/// A preparation-specific rule matches only the same preparation ID; it does not silently
/// fall back to a general rule. A general rule is used only when the requested preparation
/// is `None`.
pub struct IngredientWeightConversionService<'a> {
    units: &'a [Unit],
    ingredients: &'a [IngredientCatalogueItem],
    preparations: &'a [PreparationMethod],
    conversions: &'a [IngredientWeightConversion],
}

impl<'a> IngredientWeightConversionService<'a> {
    pub const fn new(
        units: &'a [Unit],
        ingredients: &'a [IngredientCatalogueItem],
        preparations: &'a [PreparationMethod],
        conversions: &'a [IngredientWeightConversion],
    ) -> Self {
        Self {
            units,
            ingredients,
            preparations,
            conversions,
        }
    }

    pub fn convert(
        &self,
        value: Decimal,
        ingredient: IngredientCatalogueItemId,
        from: UnitId,
        to: UnitId,
        preparation: Option<PreparationMethodId>,
    ) -> Result<Decimal, ConversionServiceError> {
        if !self.units.iter().any(|unit| unit.id() == from) {
            return Err(ConversionServiceError::MissingUnit(from));
        }
        if !self.units.iter().any(|unit| unit.id() == to) {
            return Err(ConversionServiceError::MissingUnit(to));
        }
        if from == to {
            return Err(ConversionServiceError::InvalidConversionDefinition);
        }
        let direct: Vec<_> = self
            .conversions
            .iter()
            .filter(|rule| {
                rule.ingredient_id() == ingredient
                    && rule.amount_unit() == from
                    && rule.weight_unit() == to
                    && rule.preparation_method() == preparation
            })
            .copied()
            .collect();
        let reverse: Vec<_> = self
            .conversions
            .iter()
            .filter(|rule| {
                rule.ingredient_id() == ingredient
                    && rule.amount_unit() == to
                    && rule.weight_unit() == from
                    && rule.preparation_method() == preparation
            })
            .copied()
            .collect();
        if direct.len() > 1 || reverse.len() > 1 {
            return Err(ConversionServiceError::InvalidConversionDefinition);
        }
        let (stored_rule, factor) = match (direct.first(), reverse.first()) {
            (Some(direct), Some(reverse)) => {
                let reverse_factor = Rational::non_zero(
                    reverse.factor().denominator(),
                    reverse.factor().numerator(),
                )
                .map_err(|_| ConversionServiceError::InvalidConversionDefinition)?;
                if direct.factor() != reverse_factor {
                    return Err(ConversionServiceError::InvalidConversionDefinition);
                }
                (*direct, direct.factor())
            }
            (Some(direct), None) => (*direct, direct.factor()),
            (None, Some(reverse)) => {
                let inverse = Rational::non_zero(
                    reverse.factor().denominator(),
                    reverse.factor().numerator(),
                )
                .map_err(|_| ConversionServiceError::InvalidConversionDefinition)?;
                (*reverse, inverse)
            }
            (None, None) => {
                return Err(ConversionServiceError::MissingIngredientWeightConversion {
                    ingredient,
                    from,
                    to,
                    preparation,
                });
            }
        };

        stored_rule
            .validate_references(self.ingredients, self.preparations)
            .map_err(ConversionServiceError::Domain)?;
        let stored_amount = self
            .units
            .iter()
            .find(|unit| unit.id() == stored_rule.amount_unit())
            .ok_or(ConversionServiceError::MissingUnit(
                stored_rule.amount_unit(),
            ))?;
        let stored_weight = self
            .units
            .iter()
            .find(|unit| unit.id() == stored_rule.weight_unit())
            .ok_or(ConversionServiceError::MissingUnit(
                stored_rule.weight_unit(),
            ))?;
        stored_rule
            .validate_units(stored_amount, stored_weight)
            .map_err(ConversionServiceError::Domain)?;

        let zero =
            Rational::new(0, 1).map_err(|_| ConversionServiceError::InvalidConversionDefinition)?;
        let arithmetic = UnitConversion::new(from, to, factor, zero)
            .map_err(|_| ConversionServiceError::InvalidConversionDefinition)?;
        let converted = arithmetic
            .convert(value)
            .map_err(ConversionServiceError::Domain)?;
        preserve_input_scale(converted, value.scale())
    }

    /// Convert both inclusive range endpoints using one exact ingredient/preparation rule.
    pub fn convert_range(
        &self,
        range: QuantityRange,
        ingredient: IngredientCatalogueItemId,
        from: UnitId,
        to: UnitId,
        preparation: Option<PreparationMethodId>,
    ) -> Result<QuantityRange, ConversionServiceError> {
        let expected_unit = QuantityUnit::Specified(from);
        if range.lower().unit() != expected_unit || range.upper().unit() != expected_unit {
            return Err(ConversionServiceError::InvalidConversionDefinition);
        }
        let lower = self.convert(range.lower().amount(), ingredient, from, to, preparation)?;
        let upper = self.convert(range.upper().amount(), ingredient, from, to, preparation)?;
        QuantityRange::new(
            Quantity::new(lower, QuantityUnit::Specified(to)),
            Quantity::new(upper, QuantityUnit::Specified(to)),
        )
        .map_err(|_| ConversionServiceError::InvalidConversionDefinition)
    }
}

/// Derive the exact inverse affine transform for one explicitly registered rule.
/// If its rational inverse cannot be represented in the domain's i128 rational format,
/// the service reports an invalid definition rather than approximating it.
fn inverse_rule(rule: &UnitConversion) -> Result<UnitConversion, ConversionServiceError> {
    let factor = Rational::non_zero(rule.factor().denominator(), rule.factor().numerator())
        .map_err(|_| ConversionServiceError::InvalidConversionDefinition)?;
    let offset_numerator = rule
        .offset()
        .numerator()
        .checked_neg()
        .and_then(|value| value.checked_mul(rule.factor().denominator()))
        .ok_or(ConversionServiceError::InvalidConversionDefinition)?;
    let offset_denominator = rule
        .offset()
        .denominator()
        .checked_mul(rule.factor().numerator())
        .ok_or(ConversionServiceError::InvalidConversionDefinition)?;
    let offset = Rational::new(offset_numerator, offset_denominator)
        .map_err(|_| ConversionServiceError::InvalidConversionDefinition)?;
    UnitConversion::new(rule.to(), rule.from(), factor, offset)
        .map_err(|_| ConversionServiceError::InvalidConversionDefinition)
}

/// Retain the supplied decimal scale when an exact conversion can be represented at it.
fn preserve_input_scale(
    converted: Decimal,
    input_scale: u8,
) -> Result<Decimal, ConversionServiceError> {
    if converted.scale() >= input_scale {
        return Ok(converted);
    }
    let power = u32::from(input_scale - converted.scale());
    let multiplier = 10_i128
        .checked_pow(power)
        .ok_or(ConversionServiceError::Domain(ConversionError::Overflow))?;
    let coefficient = converted
        .coefficient()
        .checked_mul(multiplier)
        .ok_or(ConversionServiceError::Domain(ConversionError::Overflow))?;
    Decimal::new(coefficient, input_scale)
        .map_err(|_| ConversionServiceError::Domain(ConversionError::UnsupportedScale))
}
