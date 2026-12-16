// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;

use crate::identity::{IngredientCatalogueItemId, IngredientPropertyId, UnitId};
use crate::measurement::{Dimension, Unit};
use crate::quantity::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyKind {
    Scalar,
    Measured(Dimension),
}

/// Semantic classification persisted with a shared ingredient-property definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertySemanticKind {
    Nutrient,
    Physical,
    Other,
}

/// Declares the denominator semantics for values belonging to a property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyMeasurementBasis {
    PerUnit,
    Per100g,
    Per100ml,
    Absolute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientProperty {
    id: IngredientPropertyId,
    name: String,
    kind: PropertyKind,
    semantic_kind: PropertySemanticKind,
    measurement_basis: PropertyMeasurementBasis,
}

impl IngredientProperty {
    pub fn new(
        id: IngredientPropertyId,
        name: impl Into<String>,
        kind: PropertyKind,
    ) -> Result<Self, PropertyError> {
        Self::new_with_metadata(
            id,
            name,
            kind,
            PropertySemanticKind::Other,
            PropertyMeasurementBasis::Absolute,
        )
    }

    pub fn new_with_metadata(
        id: IngredientPropertyId,
        name: impl Into<String>,
        kind: PropertyKind,
        semantic_kind: PropertySemanticKind,
        measurement_basis: PropertyMeasurementBasis,
    ) -> Result<Self, PropertyError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(PropertyError::EmptyName);
        }
        Ok(Self {
            id,
            name,
            kind,
            semantic_kind,
            measurement_basis,
        })
    }

    pub const fn id(&self) -> IngredientPropertyId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn kind(&self) -> PropertyKind {
        self.kind
    }

    pub const fn semantic_kind(&self) -> PropertySemanticKind {
        self.semantic_kind
    }

    pub const fn measurement_basis(&self) -> PropertyMeasurementBasis {
        self.measurement_basis
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropertyBasis {
    Absolute,
    PerUnit(UnitId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IngredientPropertyValue {
    ingredient_id: IngredientCatalogueItemId,
    property_id: IngredientPropertyId,
    amount: Decimal,
    unit_id: Option<UnitId>,
    basis: PropertyBasis,
}

impl IngredientPropertyValue {
    pub const fn new(
        ingredient_id: IngredientCatalogueItemId,
        property_id: IngredientPropertyId,
        amount: Decimal,
        unit_id: Option<UnitId>,
        basis: PropertyBasis,
    ) -> Self {
        Self {
            ingredient_id,
            property_id,
            amount,
            unit_id,
            basis,
        }
    }

    pub const fn ingredient_id(self) -> IngredientCatalogueItemId {
        self.ingredient_id
    }

    pub const fn property_id(self) -> IngredientPropertyId {
        self.property_id
    }

    pub const fn amount(self) -> Decimal {
        self.amount
    }

    pub const fn unit_id(self) -> Option<UnitId> {
        self.unit_id
    }

    pub const fn basis(self) -> PropertyBasis {
        self.basis
    }

    pub fn validate_against(
        self,
        property: &IngredientProperty,
        units: &[Unit],
    ) -> Result<(), PropertyError> {
        if self.property_id != property.id() {
            return Err(PropertyError::WrongProperty);
        }
        match (property.kind(), self.unit_id) {
            (PropertyKind::Scalar, None) => {}
            (PropertyKind::Scalar, Some(_)) => return Err(PropertyError::UnexpectedUnit),
            (PropertyKind::Measured(_), None) => return Err(PropertyError::MissingUnit),
            (PropertyKind::Measured(expected), Some(unit_id)) => {
                let unit = units
                    .iter()
                    .find(|unit| unit.id() == unit_id)
                    .ok_or(PropertyError::UnknownUnit)?;
                if unit.dimension() != expected {
                    return Err(PropertyError::IncompatibleDimension);
                }
            }
        }
        if let PropertyBasis::PerUnit(basis_unit_id) = self.basis {
            if !units.iter().any(|unit| unit.id() == basis_unit_id) {
                return Err(PropertyError::UnknownBasisUnit);
            }
        }
        Ok(())
    }
}

/// Validates per-ingredient uniqueness for the combination of property and measurement basis.
pub fn validate_property_values(values: &[IngredientPropertyValue]) -> Result<(), PropertyError> {
    let mut keys = HashSet::with_capacity(values.len());
    for value in values {
        if !keys.insert((value.ingredient_id, value.property_id, value.basis)) {
            return Err(PropertyError::DuplicateValue);
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyError {
    EmptyName,
    WrongProperty,
    UnexpectedUnit,
    MissingUnit,
    UnknownUnit,
    IncompatibleDimension,
    UnknownBasisUnit,
    DuplicateValue,
}
