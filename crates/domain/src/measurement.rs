// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;

use crate::catalogue::{IngredientCatalogueItem, PreparationMethod};
use crate::identity::{IngredientCatalogueItemId, PreparationMethodId, UnitId};
use crate::quantity::{Decimal, DecimalError, MAX_DECIMAL_SCALE};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dimension {
    Mass,
    Volume,
    Count,
    Length,
    Time,
    Temperature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    id: UnitId,
    name: String,
    symbol: String,
    dimension: Dimension,
    aliases: Vec<String>,
}

impl Unit {
    pub fn new(
        id: UnitId,
        name: impl Into<String>,
        symbol: impl Into<String>,
        dimension: Dimension,
    ) -> Result<Self, UnitError> {
        Self::new_with_aliases(id, name, symbol, dimension, Vec::new())
    }

    pub fn new_with_aliases(
        id: UnitId,
        name: impl Into<String>,
        symbol: impl Into<String>,
        dimension: Dimension,
        aliases: Vec<String>,
    ) -> Result<Self, UnitError> {
        let name = name.into();
        let symbol = symbol.into();
        let aliases = aliases
            .into_iter()
            .map(|alias| alias.trim().to_owned())
            .collect::<Vec<_>>();
        if name.trim().is_empty() || symbol.trim().is_empty() {
            return Err(UnitError::EmptyNameOrSymbol);
        }
        let mut names = HashSet::new();
        names.insert(name.trim().to_lowercase());
        names.insert(symbol.trim().to_lowercase());
        for alias in &aliases {
            if alias.is_empty() {
                return Err(UnitError::EmptyNameOrSymbol);
            }
            if !names.insert(alias.to_lowercase()) {
                return Err(UnitError::DuplicateAlias);
            }
        }
        Ok(Self {
            id,
            name,
            symbol,
            dimension,
            aliases,
        })
    }

    pub const fn id(&self) -> UnitId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub const fn dimension(&self) -> Dimension {
        self.dimension
    }

    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitError {
    EmptyNameOrSymbol,
    DuplicateAlias,
}

/// Exact rational number used for conversion factors and offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    numerator: i128,
    denominator: i128,
}

impl Rational {
    pub fn new(numerator: i128, denominator: i128) -> Result<Self, RationalError> {
        if denominator <= 0 {
            return Err(RationalError::NonPositiveDenominator);
        }
        let divisor = gcd(numerator.unsigned_abs(), denominator as u128) as i128;
        Ok(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    pub fn non_zero(numerator: i128, denominator: i128) -> Result<Self, RationalError> {
        let value = Self::new(numerator, denominator)?;
        if value.numerator == 0 {
            return Err(RationalError::ZeroFactor);
        }
        Ok(value)
    }

    pub const fn numerator(self) -> i128 {
        self.numerator
    }

    pub const fn denominator(self) -> i128 {
        self.denominator
    }

    pub const fn is_zero(self) -> bool {
        self.numerator == 0
    }
}

fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left.max(1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RationalError {
    NonPositiveDenominator,
    ZeroFactor,
    NonPositiveFactor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionError {
    WrongUnitEndpoints,
    IncompatibleDimensions,
    OffsetOutsideTemperature,
    Overflow,
    InexactResult,
    UnsupportedScale,
    InvalidDecimal,
    MissingCatalogueItem,
    MissingPreparationMethod,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitConversion {
    from: UnitId,
    to: UnitId,
    factor: Rational,
    offset: Rational,
}

impl UnitConversion {
    pub fn new(
        from: UnitId,
        to: UnitId,
        factor: Rational,
        offset: Rational,
    ) -> Result<Self, RationalError> {
        if factor.numerator <= 0 {
            return Err(RationalError::NonPositiveFactor);
        }
        Ok(Self {
            from,
            to,
            factor,
            offset,
        })
    }

    pub const fn from(&self) -> UnitId {
        self.from
    }

    pub const fn to(&self) -> UnitId {
        self.to
    }

    pub const fn factor(&self) -> Rational {
        self.factor
    }

    pub const fn offset(&self) -> Rational {
        self.offset
    }

    pub fn validate_units(&self, from: &Unit, to: &Unit) -> Result<(), ConversionError> {
        if from.id() != self.from || to.id() != self.to {
            return Err(ConversionError::WrongUnitEndpoints);
        }
        if from.dimension() != to.dimension() {
            return Err(ConversionError::IncompatibleDimensions);
        }
        if !self.offset.is_zero() && from.dimension() != Dimension::Temperature {
            return Err(ConversionError::OffsetOutsideTemperature);
        }
        Ok(())
    }

    /// Applies the affine conversion exactly. Repeating decimals are rejected.
    pub fn convert(&self, value: Decimal) -> Result<Decimal, ConversionError> {
        let scale_factor = pow10(i128::from(value.scale()))?;
        let left = value
            .coefficient()
            .checked_mul(self.factor.numerator)
            .and_then(|part| part.checked_mul(self.offset.denominator))
            .ok_or(ConversionError::Overflow)?;
        let right = self
            .offset
            .numerator
            .checked_mul(scale_factor)
            .and_then(|part| part.checked_mul(self.factor.denominator))
            .ok_or(ConversionError::Overflow)?;
        let numerator = left.checked_add(right).ok_or(ConversionError::Overflow)?;
        let denominator = scale_factor
            .checked_mul(self.factor.denominator)
            .and_then(|part| part.checked_mul(self.offset.denominator))
            .ok_or(ConversionError::Overflow)?;
        rational_to_decimal(numerator, denominator)
    }
}

fn pow10(scale: i128) -> Result<i128, ConversionError> {
    10_i128
        .checked_pow(scale as u32)
        .ok_or(ConversionError::Overflow)
}

fn rational_to_decimal(
    mut numerator: i128,
    mut denominator: i128,
) -> Result<Decimal, ConversionError> {
    if denominator <= 0 {
        return Err(ConversionError::Overflow);
    }
    let divisor = gcd(numerator.unsigned_abs(), denominator as u128) as i128;
    numerator /= divisor;
    denominator /= divisor;

    let mut twos = 0_u8;
    let mut fives = 0_u8;
    while denominator % 2 == 0 {
        denominator /= 2;
        twos = twos
            .checked_add(1)
            .ok_or(ConversionError::UnsupportedScale)?;
    }
    while denominator % 5 == 0 {
        denominator /= 5;
        fives = fives
            .checked_add(1)
            .ok_or(ConversionError::UnsupportedScale)?;
    }
    if denominator != 1 {
        return Err(ConversionError::InexactResult);
    }

    let scale = twos.max(fives);
    if scale > MAX_DECIMAL_SCALE {
        return Err(ConversionError::UnsupportedScale);
    }
    let target_denominator = pow10(i128::from(scale))?;
    let multiplier =
        target_denominator / original_reduced_denominator(numerator, twos, fives, scale)?;
    let coefficient = numerator
        .checked_mul(multiplier)
        .ok_or(ConversionError::Overflow)?;
    Decimal::new(coefficient, scale).map_err(map_decimal_error)
}

// The denominator after cancellation is 2^twos * 5^fives. Reconstruct it exactly.
fn original_reduced_denominator(
    _numerator: i128,
    twos: u8,
    fives: u8,
    _scale: u8,
) -> Result<i128, ConversionError> {
    let two = 2_i128
        .checked_pow(u32::from(twos))
        .ok_or(ConversionError::Overflow)?;
    let five = 5_i128
        .checked_pow(u32::from(fives))
        .ok_or(ConversionError::Overflow)?;
    two.checked_mul(five).ok_or(ConversionError::Overflow)
}

fn map_decimal_error(error: DecimalError) -> ConversionError {
    match error {
        DecimalError::InvalidFormat => ConversionError::InvalidDecimal,
        DecimalError::ScaleOutOfRange(_) => ConversionError::UnsupportedScale,
        DecimalError::Overflow => ConversionError::Overflow,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IngredientWeightConversion {
    ingredient_id: IngredientCatalogueItemId,
    amount_unit: UnitId,
    weight_unit: UnitId,
    preparation_method: Option<PreparationMethodId>,
    factor: Rational,
}

impl IngredientWeightConversion {
    pub fn new(
        ingredient_id: IngredientCatalogueItemId,
        amount_unit: UnitId,
        weight_unit: UnitId,
        preparation_method: Option<PreparationMethodId>,
        factor: Rational,
    ) -> Result<Self, RationalError> {
        if factor.numerator <= 0 {
            return Err(RationalError::NonPositiveFactor);
        }
        Ok(Self {
            ingredient_id,
            amount_unit,
            weight_unit,
            preparation_method,
            factor,
        })
    }

    pub const fn ingredient_id(&self) -> IngredientCatalogueItemId {
        self.ingredient_id
    }

    pub const fn amount_unit(&self) -> UnitId {
        self.amount_unit
    }

    pub const fn weight_unit(&self) -> UnitId {
        self.weight_unit
    }

    pub const fn preparation_method(&self) -> Option<PreparationMethodId> {
        self.preparation_method
    }

    pub const fn factor(&self) -> Rational {
        self.factor
    }

    pub fn validate_units(&self, amount: &Unit, weight: &Unit) -> Result<(), ConversionError> {
        if amount.id() != self.amount_unit || weight.id() != self.weight_unit {
            return Err(ConversionError::WrongUnitEndpoints);
        }
        if weight.dimension() != Dimension::Mass
            || !matches!(
                amount.dimension(),
                Dimension::Volume | Dimension::Count | Dimension::Mass
            )
        {
            return Err(ConversionError::IncompatibleDimensions);
        }
        Ok(())
    }

    pub fn validate_references(
        &self,
        catalogue: &[IngredientCatalogueItem],
        preparations: &[PreparationMethod],
    ) -> Result<(), ConversionError> {
        if !catalogue.iter().any(|item| item.id() == self.ingredient_id) {
            return Err(ConversionError::MissingCatalogueItem);
        }
        if self
            .preparation_method
            .is_some_and(|id| !preparations.iter().any(|method| method.id() == id))
        {
            return Err(ConversionError::MissingPreparationMethod);
        }
        Ok(())
    }
}
