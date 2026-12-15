// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::num::NonZeroU64;

/// Error returned when a zero value is used as a domain identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidId;

impl std::fmt::Display for InvalidId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("domain identifiers must be non-zero")
    }
}

impl std::error::Error for InvalidId {}

macro_rules! define_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(NonZeroU64);

        impl $name {
            pub const fn new(value: NonZeroU64) -> Self {
                Self(value)
            }

            pub const fn get(self) -> u64 {
                self.0.get()
            }

            pub fn try_from_u64(value: u64) -> Result<Self, InvalidId> {
                NonZeroU64::new(value).map(Self).ok_or(InvalidId)
            }
        }

        impl TryFrom<u64> for $name {
            type Error = InvalidId;

            fn try_from(value: u64) -> Result<Self, Self::Error> {
                Self::try_from_u64(value)
            }
        }

        impl From<$name> for NonZeroU64 {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

define_id!(RecipeId);
define_id!(InstructionStepId);
define_id!(IngredientEntryId);
define_id!(IngredientCatalogueItemId);
define_id!(IngredientGroupId);
define_id!(UnitId);
define_id!(PreparationMethodId);
define_id!(CategoryId);
define_id!(AuthorId);
define_id!(YieldTypeId);
define_id!(RatingId);
define_id!(RatingCriterionId);
define_id!(IngredientPropertyId);

/// Explicit zero-based ordering value. Gaps are valid; duplicates are not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position(u32);

impl Position {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

impl From<u32> for Position {
    fn from(value: u32) -> Self {
        Self::new(value)
    }
}
