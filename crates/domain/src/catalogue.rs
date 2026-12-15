// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{HashMap, HashSet};

use crate::identity::{CategoryId, IngredientCatalogueItemId, Position, PreparationMethodId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientCatalogueItem {
    id: IngredientCatalogueItemId,
    canonical_name: String,
    aliases: Vec<String>,
}

impl IngredientCatalogueItem {
    pub fn new(
        id: IngredientCatalogueItemId,
        canonical_name: impl Into<String>,
        aliases: Vec<String>,
    ) -> Result<Self, CatalogueError> {
        let canonical_name = canonical_name.into();
        if canonical_name.trim().is_empty() {
            return Err(CatalogueError::EmptyName);
        }
        let mut seen = HashSet::new();
        seen.insert(canonical_name.trim().to_lowercase());
        for alias in &aliases {
            if alias.trim().is_empty() {
                return Err(CatalogueError::EmptyAlias);
            }
            if !seen.insert(alias.trim().to_lowercase()) {
                return Err(CatalogueError::DuplicateAlias);
            }
        }
        Ok(Self {
            id,
            canonical_name,
            aliases,
        })
    }

    pub const fn id(&self) -> IngredientCatalogueItemId {
        self.id
    }

    pub fn canonical_name(&self) -> &str {
        &self.canonical_name
    }

    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparationMethod {
    id: PreparationMethodId,
    name: String,
}

impl PreparationMethod {
    pub fn new(id: PreparationMethodId, name: impl Into<String>) -> Result<Self, CatalogueError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(CatalogueError::EmptyName);
        }
        Ok(Self { id, name })
    }

    pub const fn id(&self) -> PreparationMethodId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    id: CategoryId,
    name: String,
    parent_id: Option<CategoryId>,
}

impl Category {
    pub fn new(
        id: CategoryId,
        name: impl Into<String>,
        parent_id: Option<CategoryId>,
    ) -> Result<Self, CatalogueError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(CatalogueError::EmptyName);
        }
        if parent_id == Some(id) {
            return Err(CatalogueError::CategoryCycle);
        }
        Ok(Self {
            id,
            name,
            parent_id,
        })
    }

    pub const fn id(&self) -> CategoryId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn parent_id(&self) -> Option<CategoryId> {
        self.parent_id
    }
}

/// Validates parent existence and rejects cycles, including cycles spanning multiple rows.
pub fn validate_category_hierarchy(categories: &[Category]) -> Result<(), CatalogueError> {
    let mut parents = HashMap::with_capacity(categories.len());
    for category in categories {
        if parents.insert(category.id, category.parent_id).is_some() {
            return Err(CatalogueError::DuplicateCategory);
        }
    }
    for parent in parents.values().flatten() {
        if !parents.contains_key(parent) {
            return Err(CatalogueError::MissingCategoryParent);
        }
    }

    for start in parents.keys() {
        let mut visited = HashSet::new();
        let mut current = Some(*start);
        while let Some(category_id) = current {
            if !visited.insert(category_id) {
                return Err(CatalogueError::CategoryCycle);
            }
            current = parents.get(&category_id).copied().flatten();
        }
    }
    Ok(())
}

/// A directed catalogue-level recommendation: `ingredient` may be replaced by `substitute`.
/// It is independent of any particular recipe. The association has no surrogate identity;
/// `(ingredient, substitute)` is its identity and `position` is display order for that source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogueSubstitution {
    ingredient: IngredientCatalogueItemId,
    substitute: IngredientCatalogueItemId,
    position: Position,
}

impl CatalogueSubstitution {
    pub fn new(
        ingredient: IngredientCatalogueItemId,
        substitute: IngredientCatalogueItemId,
        position: Position,
    ) -> Result<Self, CatalogueError> {
        if ingredient == substitute {
            return Err(CatalogueError::SelfSubstitution);
        }
        Ok(Self {
            ingredient,
            substitute,
            position,
        })
    }

    pub const fn ingredient(&self) -> IngredientCatalogueItemId {
        self.ingredient
    }

    pub const fn substitute(&self) -> IngredientCatalogueItemId {
        self.substitute
    }

    pub const fn position(&self) -> Position {
        self.position
    }
}

/// Validates one catalogue snapshot: each source has unique candidates and unique positions.
/// Reciprocal and multi-hop links are allowed because links are direct recommendations only;
/// callers must not compute transitive substitutability from this relation.
pub fn validate_catalogue_substitutions(
    substitutions: &[CatalogueSubstitution],
) -> Result<(), CatalogueError> {
    let mut pairs = HashSet::with_capacity(substitutions.len());
    let mut positions = HashSet::with_capacity(substitutions.len());
    for substitution in substitutions {
        if substitution.ingredient == substitution.substitute {
            return Err(CatalogueError::SelfSubstitution);
        }
        if !pairs.insert((substitution.ingredient, substitution.substitute)) {
            return Err(CatalogueError::DuplicateSubstitution);
        }
        if !positions.insert((substitution.ingredient, substitution.position)) {
            return Err(CatalogueError::DuplicateSubstitutionPosition);
        }
    }
    Ok(())
}

pub fn validate_catalogue_substitution_references(
    substitutions: &[CatalogueSubstitution],
    catalogue: &[IngredientCatalogueItem],
) -> Result<(), CatalogueError> {
    let ids: HashSet<_> = catalogue.iter().map(IngredientCatalogueItem::id).collect();
    if substitutions
        .iter()
        .any(|link| !ids.contains(&link.ingredient) || !ids.contains(&link.substitute))
    {
        return Err(CatalogueError::MissingCatalogueItem);
    }
    validate_catalogue_substitutions(substitutions)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueError {
    EmptyName,
    EmptyAlias,
    DuplicateAlias,
    DuplicateCategory,
    MissingCategoryParent,
    CategoryCycle,
    SelfSubstitution,
    DuplicateSubstitution,
    DuplicateSubstitutionPosition,
    MissingCatalogueItem,
}
