// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use krecipes_domain::catalogue::{
    CatalogueSubstitution, IngredientCatalogueItem, PreparationMethod,
};
use krecipes_domain::identity::{IngredientCatalogueItemId, RecipeId, UnitId};
use krecipes_domain::measurement::{IngredientWeightConversion, Unit, UnitConversion};
use krecipes_domain::recipe::Recipe;

/// A positive, monotonically increasing aggregate revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(u64);

impl Revision {
    pub const INITIAL: Self = Self(1);

    pub fn new(value: u64) -> Result<Self, RepositoryError> {
        if value == 0 {
            return Err(RepositoryError::InvalidValue(
                "aggregate revisions must be positive",
            ));
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A domain value paired with the storage revision from which it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versioned<T> {
    value: T,
    revision: Revision,
}

impl<T> Versioned<T> {
    pub const fn new(value: T, revision: Revision) -> Self {
        Self { value, revision }
    }

    pub const fn value(&self) -> &T {
        &self.value
    }

    pub const fn revision(&self) -> Revision {
        self.revision
    }

    pub fn into_value(self) -> T {
        self.value
    }
}

/// Application-facing repository failures. SQL driver errors never cross this boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError {
    Storage(String),
    NotFound {
        entity: &'static str,
        id: u64,
    },
    Conflict {
        expected: Revision,
        actual: Option<Revision>,
    },
    InvalidValue(&'static str),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(message) => write!(formatter, "persistence operation failed: {message}"),
            Self::NotFound { entity, id } => write!(formatter, "{entity} {id} was not found"),
            Self::Conflict { expected, actual } => match actual {
                Some(actual) => write!(
                    formatter,
                    "revision conflict: expected {}, current revision is {}",
                    expected.get(),
                    actual.get()
                ),
                None => write!(
                    formatter,
                    "revision conflict: expected {}, but the entity no longer exists",
                    expected.get()
                ),
            },
            Self::InvalidValue(message) => write!(formatter, "invalid repository value: {message}"),
        }
    }
}

impl std::error::Error for RepositoryError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeSort {
    Title,
    UpdatedAt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Typed recipe search criteria. No caller-supplied SQL fragments are accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeQuery {
    title_contains: Option<String>,
    category_id: Option<krecipes_domain::identity::CategoryId>,
    ingredient_id: Option<IngredientCatalogueItemId>,
    sort: RecipeSort,
    direction: SortDirection,
    limit: u32,
    offset: u32,
}

impl Default for RecipeQuery {
    fn default() -> Self {
        Self {
            title_contains: None,
            category_id: None,
            ingredient_id: None,
            sort: RecipeSort::Title,
            direction: SortDirection::Ascending,
            limit: 50,
            offset: 0,
        }
    }
}

impl RecipeQuery {
    pub fn with_title_contains(mut self, value: impl Into<String>) -> Self {
        self.title_contains = Some(value.into());
        self
    }

    pub const fn with_category(mut self, id: krecipes_domain::identity::CategoryId) -> Self {
        self.category_id = Some(id);
        self
    }

    pub const fn with_ingredient(mut self, id: IngredientCatalogueItemId) -> Self {
        self.ingredient_id = Some(id);
        self
    }

    pub const fn with_sort(mut self, sort: RecipeSort, direction: SortDirection) -> Self {
        self.sort = sort;
        self.direction = direction;
        self
    }

    pub const fn with_page(mut self, limit: u32, offset: u32) -> Self {
        self.limit = limit;
        self.offset = offset;
        self
    }

    pub fn title_contains(&self) -> Option<&str> {
        self.title_contains.as_deref()
    }

    pub const fn category_id(&self) -> Option<krecipes_domain::identity::CategoryId> {
        self.category_id
    }

    pub const fn ingredient_id(&self) -> Option<IngredientCatalogueItemId> {
        self.ingredient_id
    }

    pub const fn sort(&self) -> RecipeSort {
        self.sort
    }

    pub const fn direction(&self) -> SortDirection {
        self.direction
    }

    pub const fn limit(&self) -> u32 {
        self.limit
    }

    pub const fn offset(&self) -> u32 {
        self.offset
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeSummary {
    pub id: RecipeId,
    pub title: String,
    pub revision: Revision,
}

/// Typed ingredient-catalogue search criteria.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CatalogueQuery {
    name_contains: Option<String>,
    limit: u32,
    offset: u32,
}

impl CatalogueQuery {
    pub fn new() -> Self {
        Self {
            name_contains: None,
            limit: 50,
            offset: 0,
        }
    }

    pub fn with_name_contains(mut self, value: impl Into<String>) -> Self {
        self.name_contains = Some(value.into());
        self
    }

    pub const fn with_page(mut self, limit: u32, offset: u32) -> Self {
        self.limit = limit;
        self.offset = offset;
        self
    }

    pub fn name_contains(&self) -> Option<&str> {
        self.name_contains.as_deref()
    }

    pub const fn limit(&self) -> u32 {
        if self.limit == 0 {
            50
        } else {
            self.limit
        }
    }

    pub const fn offset(&self) -> u32 {
        self.offset
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeSummaryPage {
    pub items: Vec<RecipeSummary>,
}

pub trait RecipeRepository {
    fn get(&self, id: RecipeId) -> Result<Option<Versioned<Recipe>>, RepositoryError>;
    fn search(&self, query: &RecipeQuery) -> Result<Vec<RecipeSummary>, RepositoryError>;
    fn insert(&mut self, recipe: &Recipe) -> Result<Revision, RepositoryError>;
    fn update(&mut self, recipe: &Recipe, expected: Revision) -> Result<Revision, RepositoryError>;
    fn delete(&mut self, id: RecipeId, expected: Revision) -> Result<(), RepositoryError>;
}

pub trait CatalogueRepository {
    fn find_ingredient(
        &self,
        id: IngredientCatalogueItemId,
    ) -> Result<Option<Versioned<IngredientCatalogueItem>>, RepositoryError>;
    fn search_ingredients(
        &self,
        query: &CatalogueQuery,
    ) -> Result<Vec<Versioned<IngredientCatalogueItem>>, RepositoryError>;
    fn insert_ingredient(
        &mut self,
        item: &IngredientCatalogueItem,
    ) -> Result<Revision, RepositoryError>;
    fn update_ingredient(
        &mut self,
        item: &IngredientCatalogueItem,
        expected: Revision,
    ) -> Result<Revision, RepositoryError>;
    fn delete_ingredient(
        &mut self,
        id: IngredientCatalogueItemId,
        expected: Revision,
    ) -> Result<(), RepositoryError>;
    fn find_unit(&self, id: UnitId) -> Result<Option<Versioned<Unit>>, RepositoryError>;
    fn insert_unit(&mut self, unit: &Unit) -> Result<Revision, RepositoryError>;
    fn update_unit(&mut self, unit: &Unit, expected: Revision)
        -> Result<Revision, RepositoryError>;
    fn unit_conversions_for(&self, id: UnitId) -> Result<Vec<UnitConversion>, RepositoryError>;
    fn ingredient_weight_conversions(
        &self,
        ingredient_id: IngredientCatalogueItemId,
    ) -> Result<Vec<IngredientWeightConversion>, RepositoryError>;
    fn preparation_methods(&self) -> Result<Vec<PreparationMethod>, RepositoryError>;
    fn catalogue_substitutions(
        &self,
        ingredient_id: IngredientCatalogueItemId,
    ) -> Result<Vec<CatalogueSubstitution>, RepositoryError>;
    fn replace_catalogue_substitutions(
        &mut self,
        ingredient_id: IngredientCatalogueItemId,
        substitutions: &[CatalogueSubstitution],
        expected: Revision,
    ) -> Result<Revision, RepositoryError>;
    fn add_unit_conversion(
        &mut self,
        rule: &UnitConversion,
        expected: Revision,
    ) -> Result<Revision, RepositoryError>;
    fn add_ingredient_weight_conversion(
        &mut self,
        rule: &IngredientWeightConversion,
        expected: Revision,
    ) -> Result<Revision, RepositoryError>;
}
