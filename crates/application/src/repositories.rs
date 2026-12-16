// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use krecipes_domain::catalogue::{
    CatalogueSubstitution, Category, IngredientCatalogueItem, PreparationMethod,
};
use krecipes_domain::identity::{
    AuthorId, CategoryId, IngredientCatalogueItemId, IngredientEntryId, IngredientGroupId,
    IngredientPropertyId, InstructionStepId, PreparationMethodId, RatingCriterionId, RatingId,
    RecipeId, UnitId, YieldTypeId,
};
use krecipes_domain::measurement::{IngredientWeightConversion, Unit, UnitConversion};
use krecipes_domain::properties::IngredientProperty;
use krecipes_domain::quantity::YieldType;
use krecipes_domain::ratings::{Rating, RatingCriterion};
use krecipes_domain::recipe::{Author, Recipe};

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
    Referenced {
        entity: &'static str,
        dependents: u64,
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
            Self::Referenced { entity, dependents } => write!(
                formatter,
                "{entity} cannot be deleted while {dependents} dependent record(s) exist"
            ),
            Self::InvalidValue(message) => write!(formatter, "invalid repository value: {message}"),
        }
    }
}

impl std::error::Error for RepositoryError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeSort {
    Title,
    UpdatedAt,
    CreatedAt,
    PreparationTimeMinutes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Typed recipe search criteria. No caller-supplied SQL fragments are accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeQuery {
    text_contains: Option<String>,
    category_ids: Vec<krecipes_domain::identity::CategoryId>,
    author_ids: Vec<AuthorId>,
    ingredient_ids: Vec<IngredientCatalogueItemId>,
    sort: RecipeSort,
    direction: SortDirection,
    page_size: u32,
    offset: u32,
    after: Option<RecipeCursor>,
}

impl Default for RecipeQuery {
    fn default() -> Self {
        Self {
            text_contains: None,
            category_ids: Vec::new(),
            author_ids: Vec::new(),
            ingredient_ids: Vec::new(),
            sort: RecipeSort::Title,
            direction: SortDirection::Ascending,
            page_size: 50,
            offset: 0,
            after: None,
        }
    }
}

impl RecipeQuery {
    pub fn with_text_contains(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.text_contains = (!value.trim().is_empty()).then_some(value);
        self.after = None;
        self
    }

    pub fn with_categories(mut self, ids: Vec<krecipes_domain::identity::CategoryId>) -> Self {
        self.category_ids = deduplicate(ids);
        self.after = None;
        self
    }

    pub fn with_authors(mut self, ids: Vec<AuthorId>) -> Self {
        self.author_ids = deduplicate(ids);
        self.after = None;
        self
    }

    pub fn with_ingredients(mut self, ids: Vec<IngredientCatalogueItemId>) -> Self {
        self.ingredient_ids = deduplicate(ids);
        self.after = None;
        self
    }

    pub fn with_category(mut self, id: krecipes_domain::identity::CategoryId) -> Self {
        self.category_ids = vec![id];
        self.after = None;
        self
    }

    pub fn with_ingredient(mut self, id: IngredientCatalogueItemId) -> Self {
        self.ingredient_ids = vec![id];
        self.after = None;
        self
    }

    pub fn with_title_contains(self, value: impl Into<String>) -> Self {
        self.with_text_contains(value)
    }

    pub fn with_sort(mut self, sort: RecipeSort, direction: SortDirection) -> Self {
        self.sort = sort;
        self.direction = direction;
        self.after = None;
        self
    }

    pub fn with_page_size(mut self, page_size: u32) -> Self {
        self.page_size = page_size;
        self.offset = 0;
        self.after = None;
        self
    }

    pub fn with_cursor(mut self, cursor: RecipeCursor) -> Self {
        self.after = Some(cursor);
        self.offset = 0;
        self
    }

    /// Compatibility for callers that still use offset pagination.
    pub fn with_page(mut self, page_size: u32, offset: u32) -> Self {
        self.page_size = page_size;
        self.offset = offset;
        self.after = None;
        self
    }

    pub fn title_contains(&self) -> Option<&str> {
        self.text_contains.as_deref()
    }

    pub fn category_ids(&self) -> &[krecipes_domain::identity::CategoryId] {
        &self.category_ids
    }

    pub fn category_id(&self) -> Option<krecipes_domain::identity::CategoryId> {
        self.category_ids.first().copied()
    }

    pub fn author_ids(&self) -> &[AuthorId] {
        &self.author_ids
    }

    pub fn ingredient_ids(&self) -> &[IngredientCatalogueItemId] {
        &self.ingredient_ids
    }

    pub fn ingredient_id(&self) -> Option<IngredientCatalogueItemId> {
        self.ingredient_ids.first().copied()
    }

    pub const fn sort(&self) -> RecipeSort {
        self.sort
    }

    pub const fn direction(&self) -> SortDirection {
        self.direction
    }

    pub const fn limit(&self) -> u32 {
        self.page_size
    }

    pub const fn offset(&self) -> u32 {
        self.offset
    }

    pub const fn page_size(&self) -> u32 {
        self.page_size
    }

    pub fn after(&self) -> Option<&RecipeCursor> {
        self.after.as_ref()
    }
}

fn deduplicate<T: Copy + Eq>(values: Vec<T>) -> Vec<T> {
    let mut result = Vec::with_capacity(values.len());
    for value in values {
        if !result.contains(&value) {
            result.push(value);
        }
    }
    result
}

/// Opaque keyset continuation. A cursor is valid only for the sort and direction
/// that created it; the recipe ID is the stable ascending tie-breaker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeCursor {
    sort: RecipeSort,
    direction: SortDirection,
    value: RecipeCursorValue,
    recipe_id: RecipeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecipeCursorValue {
    Text(String),
    Integer(i64),
}

impl RecipeCursor {
    pub fn new(
        sort: RecipeSort,
        direction: SortDirection,
        value: RecipeCursorValue,
        recipe_id: RecipeId,
    ) -> Self {
        Self { sort, direction, value, recipe_id }
    }

    pub const fn sort(&self) -> RecipeSort { self.sort }
    pub const fn direction(&self) -> SortDirection { self.direction }
    pub fn value(&self) -> &RecipeCursorValue { &self.value }
    pub const fn recipe_id(&self) -> RecipeId { self.recipe_id }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeSummary {
    pub id: RecipeId,
    pub title: String,
    pub revision: Revision,
}

/// Recipe content revision together with lifecycle timestamps persisted in UTC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeRecord {
    recipe: Versioned<Recipe>,
    created_at_utc: String,
    updated_at_utc: String,
    accessed_at_utc: Option<String>,
}

impl RecipeRecord {
    pub fn new(
        recipe: Versioned<Recipe>,
        created_at_utc: String,
        updated_at_utc: String,
        accessed_at_utc: Option<String>,
    ) -> Self {
        Self {
            recipe,
            created_at_utc,
            updated_at_utc,
            accessed_at_utc,
        }
    }

    pub fn recipe(&self) -> &Versioned<Recipe> {
        &self.recipe
    }
    pub fn created_at_utc(&self) -> &str {
        &self.created_at_utc
    }
    pub fn updated_at_utc(&self) -> &str {
        &self.updated_at_utc
    }
    pub fn accessed_at_utc(&self) -> Option<&str> {
        self.accessed_at_utc.as_deref()
    }
}

/// Counts shown in the confirmation step before a destructive recipe delete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RecipeDeletePreview {
    pub instruction_steps: u64,
    pub ingredient_entries: u64,
    pub ingredient_groups: u64,
    pub categories: u64,
    pub authors: u64,
    pub ratings: u64,
    pub attachments: u64,
}

/// A rating aggregate with immutable creation time and mutable update time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatingRecord {
    rating: Versioned<Rating>,
    created_at_utc: String,
    updated_at_utc: String,
}

impl RatingRecord {
    pub const fn rating(&self) -> &Versioned<Rating> {
        &self.rating
    }

    pub fn created_at_utc(&self) -> &str {
        &self.created_at_utc
    }

    pub fn updated_at_utc(&self) -> &str {
        &self.updated_at_utc
    }

    pub fn new(rating: Versioned<Rating>, created_at_utc: String, updated_at_utc: String) -> Self {
        Self {
            rating,
            created_at_utc,
            updated_at_utc,
        }
    }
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
    pub next_cursor: Option<RecipeCursor>,
}

pub trait RecipeRepository {
    fn get(&self, id: RecipeId) -> Result<Option<Versioned<Recipe>>, RepositoryError>;
    fn get_record(&self, id: RecipeId) -> Result<Option<RecipeRecord>, RepositoryError>;
    fn search(&self, query: &RecipeQuery) -> Result<Vec<RecipeSummary>, RepositoryError>;
    fn search_page(&self, query: &RecipeQuery) -> Result<RecipeSummaryPage, RepositoryError>;
    fn insert(&mut self, recipe: &Recipe) -> Result<Revision, RepositoryError>;
    fn update(&mut self, recipe: &Recipe, expected: Revision) -> Result<Revision, RepositoryError>;
    fn delete(&mut self, id: RecipeId, expected: Revision) -> Result<(), RepositoryError>;
    /// Store a detail-open timestamp without changing content revision or updated_at.
    fn mark_accessed(&mut self, id: RecipeId, accessed_at_utc: &str)
        -> Result<(), RepositoryError>;
    fn delete_preview(&self, id: RecipeId) -> Result<RecipeDeletePreview, RepositoryError>;
    /// Copy categories, author credits and immutable attachment links, but never ratings.
    fn copy_shared_associations(
        &mut self,
        source: RecipeId,
        target: RecipeId,
    ) -> Result<(), RepositoryError>;
    fn replace_categories(
        &mut self,
        recipe: RecipeId,
        categories: &[CategoryId],
    ) -> Result<(), RepositoryError>;
    fn replace_authors(
        &mut self,
        recipe: RecipeId,
        authors: &[AuthorId],
    ) -> Result<(), RepositoryError>;
    fn allocate_recipe_id(&mut self) -> Result<RecipeId, RepositoryError>;
    fn allocate_instruction_step_id(&mut self) -> Result<InstructionStepId, RepositoryError>;
    fn allocate_ingredient_group_id(&mut self) -> Result<IngredientGroupId, RepositoryError>;
    fn allocate_ingredient_entry_id(&mut self) -> Result<IngredientEntryId, RepositoryError>;
}

/// Persistence contract for recipe ratings and shared named criteria.
pub trait RatingRepository {
    fn criteria(&self) -> Result<Vec<RatingCriterion>, RepositoryError>;
    fn insert_criterion(&mut self, criterion: &RatingCriterion) -> Result<(), RepositoryError>;
    fn ratings_for_recipe(&self, recipe: RecipeId) -> Result<Vec<RatingRecord>, RepositoryError>;
    fn find_rating(
        &self,
        recipe: RecipeId,
        id: RatingId,
    ) -> Result<Option<RatingRecord>, RepositoryError>;
    fn insert_rating(
        &mut self,
        rating: &Rating,
        created_at_utc: &str,
    ) -> Result<Revision, RepositoryError>;
    fn update_rating(
        &mut self,
        rating: &Rating,
        expected: Revision,
        updated_at_utc: &str,
    ) -> Result<Revision, RepositoryError>;
    fn delete_rating(
        &mut self,
        recipe: RecipeId,
        id: RatingId,
        expected: Revision,
    ) -> Result<(), RepositoryError>;
    fn allocate_rating_id(&mut self) -> Result<RatingId, RepositoryError>;
    fn allocate_criterion_id(&mut self) -> Result<RatingCriterionId, RepositoryError>;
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
    fn units(&self) -> Result<Vec<Versioned<Unit>>, RepositoryError>;
    fn unit_aliases(&self, id: UnitId) -> Result<Vec<String>, RepositoryError>;
    fn replace_unit_aliases(
        &mut self,
        id: UnitId,
        aliases: &[String],
        expected: Revision,
    ) -> Result<Revision, RepositoryError>;
    fn delete_unit(&mut self, id: UnitId, expected: Revision) -> Result<(), RepositoryError>;
    fn categories(&self) -> Result<Vec<Versioned<Category>>, RepositoryError>;
    fn save_category(
        &mut self,
        value: &Category,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError>;
    fn delete_category(
        &mut self,
        id: CategoryId,
        expected: Revision,
    ) -> Result<(), RepositoryError>;
    fn authors(&self) -> Result<Vec<Versioned<Author>>, RepositoryError>;
    fn save_author(
        &mut self,
        value: &Author,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError>;
    fn delete_author(&mut self, id: AuthorId, expected: Revision) -> Result<(), RepositoryError>;
    fn preparation_methods_versioned(
        &self,
    ) -> Result<Vec<Versioned<PreparationMethod>>, RepositoryError>;
    fn save_preparation_method(
        &mut self,
        value: &PreparationMethod,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError>;
    fn delete_preparation_method(
        &mut self,
        id: PreparationMethodId,
        expected: Revision,
    ) -> Result<(), RepositoryError>;
    fn yield_types(&self) -> Result<Vec<Versioned<YieldType>>, RepositoryError>;
    fn save_yield_type(
        &mut self,
        value: &YieldType,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError>;
    fn delete_yield_type(
        &mut self,
        id: YieldTypeId,
        expected: Revision,
    ) -> Result<(), RepositoryError>;
    fn ingredient_properties(&self) -> Result<Vec<Versioned<IngredientProperty>>, RepositoryError>;
    fn save_ingredient_property(
        &mut self,
        value: &IngredientProperty,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError>;
    fn delete_ingredient_property(
        &mut self,
        id: IngredientPropertyId,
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
