// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use crate::identity::{UnitId, YieldTypeId};

pub const MAX_DECIMAL_SCALE: u8 = 18;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecimalError {
    InvalidFormat,
    ScaleOutOfRange(u8),
    Overflow,
}

impl std::fmt::Display for DecimalError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidFormat => formatter.write_str("invalid decimal literal"),
            Self::ScaleOutOfRange(scale) => write!(formatter, "decimal scale {scale} exceeds 18"),
            Self::Overflow => formatter.write_str("decimal arithmetic overflow"),
        }
    }
}

impl std::error::Error for DecimalError {}

/// Exact base-10 value. The original scale is retained, while equality is numeric.
#[derive(Debug, Clone, Copy)]
pub struct Decimal {
    coefficient: i128,
    scale: u8,
}

impl Decimal {
    pub fn new(coefficient: i128, scale: u8) -> Result<Self, DecimalError> {
        if scale > MAX_DECIMAL_SCALE {
            return Err(DecimalError::ScaleOutOfRange(scale));
        }
        Ok(Self { coefficient, scale })
    }

    pub const fn coefficient(self) -> i128 {
        self.coefficient
    }

    pub const fn scale(self) -> u8 {
        self.scale
    }

    pub const fn is_negative(self) -> bool {
        self.coefficient < 0
    }

    /// Compares values exactly without rescaling into a potentially overflowing i128.
    pub fn numeric_cmp(self, other: Self) -> Ordering {
        compare_decimal(self, other)
    }

    pub fn checked_add(self, other: Self) -> Result<Self, DecimalError> {
        let scale = self.scale.max(other.scale);
        let left = checked_rescale(self.coefficient, scale - self.scale)?;
        let right = checked_rescale(other.coefficient, scale - other.scale)?;
        Self::new(
            left.checked_add(right).ok_or(DecimalError::Overflow)?,
            scale,
        )
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, DecimalError> {
        let scale = self.scale.max(other.scale);
        let left = checked_rescale(self.coefficient, scale - self.scale)?;
        let right = checked_rescale(other.coefficient, scale - other.scale)?;
        Self::new(
            left.checked_sub(right).ok_or(DecimalError::Overflow)?,
            scale,
        )
    }
}

impl FromStr for Decimal {
    type Err = DecimalError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() {
            return Err(DecimalError::InvalidFormat);
        }

        let (negative, unsigned) = match value.as_bytes()[0] {
            b'-' => (true, &value[1..]),
            b'+' => (false, &value[1..]),
            _ => (false, value),
        };
        if unsigned.is_empty() {
            return Err(DecimalError::InvalidFormat);
        }

        let mut parts = unsigned.split('.');
        let integer = parts.next().ok_or(DecimalError::InvalidFormat)?;
        let fraction = parts.next();
        if parts.next().is_some()
            || integer.is_empty()
            || !integer.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(DecimalError::InvalidFormat);
        }

        let scale = match fraction {
            Some(digits) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => {
                if digits.len() > usize::from(MAX_DECIMAL_SCALE) {
                    return Err(DecimalError::ScaleOutOfRange(
                        u8::try_from(digits.len()).unwrap_or(u8::MAX),
                    ));
                }
                digits.len() as u8
            }
            Some(_) => return Err(DecimalError::InvalidFormat),
            None => 0,
        };

        let digits = match fraction {
            Some(fraction) => format!("{integer}{fraction}"),
            None => integer.to_owned(),
        };
        let signed_digits = if negative {
            format!("-{digits}")
        } else {
            digits
        };
        let coefficient = signed_digits
            .parse::<i128>()
            .map_err(|_| DecimalError::Overflow)?;
        Self::new(coefficient, scale)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let negative = self.coefficient < 0;
        let mut digits = self.coefficient.unsigned_abs().to_string();
        let scale = usize::from(self.scale);

        if scale == 0 {
            if negative {
                formatter.write_str("-")?;
            }
            return formatter.write_str(&digits);
        }

        if digits.len() <= scale {
            digits.insert_str(0, &"0".repeat(scale + 1 - digits.len()));
        }
        let split = digits.len() - scale;
        if negative {
            formatter.write_str("-")?;
        }
        write!(formatter, "{}.{}", &digits[..split], &digits[split..])
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        compare_decimal(*self, *other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(compare_decimal(*self, *other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        compare_decimal(*self, *other)
    }
}

fn checked_rescale(coefficient: i128, decimal_places: u8) -> Result<i128, DecimalError> {
    let factor = 10_i128
        .checked_pow(u32::from(decimal_places))
        .ok_or(DecimalError::Overflow)?;
    coefficient
        .checked_mul(factor)
        .ok_or(DecimalError::Overflow)
}

fn compare_decimal(left: Decimal, right: Decimal) -> Ordering {
    let left_negative = left.coefficient < 0;
    let right_negative = right.coefficient < 0;

    if left.coefficient == 0 || right.coefficient == 0 {
        return left.coefficient.cmp(&right.coefficient);
    }
    if left_negative != right_negative {
        return if left_negative {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }

    let left_digits = left.coefficient.unsigned_abs().to_string();
    let right_digits = right.coefficient.unsigned_abs().to_string();
    let left_integer_digits = left_digits.len() as i16 - i16::from(left.scale);
    let right_integer_digits = right_digits.len() as i16 - i16::from(right.scale);

    let magnitude = left_integer_digits
        .cmp(&right_integer_digits)
        .then_with(|| {
            let common_scale = left.scale.max(right.scale);
            let left_aligned = format!(
                "{}{}",
                left_digits,
                "0".repeat(usize::from(common_scale - left.scale))
            );
            let right_aligned = format!(
                "{}{}",
                right_digits,
                "0".repeat(usize::from(common_scale - right.scale))
            );
            left_aligned.cmp(&right_aligned)
        });

    if left_negative {
        magnitude.reverse()
    } else {
        magnitude
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityUnit {
    Unspecified,
    Specified(UnitId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity {
    amount: Decimal,
    unit: QuantityUnit,
}

impl Quantity {
    pub const fn new(amount: Decimal, unit: QuantityUnit) -> Self {
        Self { amount, unit }
    }

    pub const fn amount(self) -> Decimal {
        self.amount
    }

    pub const fn unit(self) -> QuantityUnit {
        self.unit
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityRangeError {
    IncompatibleUnits,
    LowerGreaterThanUpper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuantityRange {
    lower: Quantity,
    upper: Quantity,
}

impl QuantityRange {
    pub fn new(lower: Quantity, upper: Quantity) -> Result<Self, QuantityRangeError> {
        if lower.unit != upper.unit {
            return Err(QuantityRangeError::IncompatibleUnits);
        }
        if lower.amount > upper.amount {
            return Err(QuantityRangeError::LowerGreaterThanUpper);
        }
        Ok(Self { lower, upper })
    }

    pub const fn lower(self) -> Quantity {
        self.lower
    }

    pub const fn upper(self) -> Quantity {
        self.upper
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngredientAmount {
    Unspecified,
    Exact(Quantity),
    Range(QuantityRange),
    ToTaste,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YieldType {
    id: YieldTypeId,
    name: String,
    unit_required: bool,
}

impl YieldType {
    pub fn new(
        id: YieldTypeId,
        name: impl Into<String>,
        unit_required: bool,
    ) -> Result<Self, YieldError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(YieldError::EmptyName);
        }
        Ok(Self {
            id,
            name,
            unit_required,
        })
    }

    pub const fn id(&self) -> YieldTypeId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn unit_required(&self) -> bool {
        self.unit_required
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YieldError {
    EmptyName,
    NegativeAmount,
    MissingRequiredUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Yield {
    amount: Decimal,
    yield_type_id: YieldTypeId,
    unit_id: Option<UnitId>,
}

impl Yield {
    pub fn new(
        amount: Decimal,
        yield_type: &YieldType,
        unit_id: Option<UnitId>,
    ) -> Result<Self, YieldError> {
        if amount.is_negative() {
            return Err(YieldError::NegativeAmount);
        }
        if yield_type.unit_required() && unit_id.is_none() {
            return Err(YieldError::MissingRequiredUnit);
        }
        Ok(Self {
            amount,
            yield_type_id: yield_type.id(),
            unit_id,
        })
    }

    pub const fn amount(self) -> Decimal {
        self.amount
    }

    pub const fn yield_type_id(self) -> YieldTypeId {
        self.yield_type_id
    }

    pub const fn unit_id(self) -> Option<UnitId> {
        self.unit_id
    }
}
