// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::repositories::{CatalogueQuery, RepositoryError, Revision, Versioned};
use crate::unit_of_work::UnitOfWork;
use krecipes_domain::catalogue::{Category, IngredientCatalogueItem, PreparationMethod};
use krecipes_domain::identity::{
    AuthorId, CategoryId, IngredientCatalogueItemId, IngredientPropertyId, PreparationMethodId,
    UnitId, YieldTypeId,
};
use krecipes_domain::measurement::Unit;
use krecipes_domain::properties::IngredientProperty;
use krecipes_domain::quantity::YieldType;
use krecipes_domain::recipe::Author;

/// Application use cases for shared catalogue entities. Each method delegates to a
/// transaction-scoped repository, so failed validation or reference checks leave no partial writes.
pub struct CatalogueUseCases<'a, U: UnitOfWork> {
    unit_of_work: &'a U,
}

impl<'a, U: UnitOfWork> CatalogueUseCases<'a, U> {
    pub const fn new(unit_of_work: &'a U) -> Self {
        Self { unit_of_work }
    }

    pub fn ingredients(
        &self,
        query: &CatalogueQuery,
    ) -> Result<Vec<Versioned<IngredientCatalogueItem>>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().search_ingredients(query))
    }

    pub fn save_ingredient(
        &self,
        value: &IngredientCatalogueItem,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work.transaction(|session| match expected {
            None => session.catalogues().insert_ingredient(value),
            Some(revision) => session.catalogues().update_ingredient(value, revision),
        })
    }

    pub fn delete_ingredient(
        &self,
        id: IngredientCatalogueItemId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().delete_ingredient(id, expected))
    }

    pub fn categories(&self) -> Result<Vec<Versioned<Category>>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().categories())
    }

    pub fn save_category(
        &self,
        category: &Category,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().save_category(category, expected))
    }

    pub fn delete_category(
        &self,
        id: CategoryId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().delete_category(id, expected))
    }

    pub fn authors(&self) -> Result<Vec<Versioned<Author>>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().authors())
    }

    pub fn save_author(
        &self,
        author: &Author,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().save_author(author, expected))
    }

    pub fn delete_author(&self, id: AuthorId, expected: Revision) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().delete_author(id, expected))
    }

    pub fn preparation_methods(
        &self,
    ) -> Result<Vec<Versioned<PreparationMethod>>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().preparation_methods_versioned())
    }

    pub fn save_preparation_method(
        &self,
        method: &PreparationMethod,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work.transaction(|session| {
            session
                .catalogues()
                .save_preparation_method(method, expected)
        })
    }

    pub fn delete_preparation_method(
        &self,
        id: PreparationMethodId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().delete_preparation_method(id, expected))
    }

    pub fn yield_types(&self) -> Result<Vec<Versioned<YieldType>>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().yield_types())
    }

    pub fn save_yield_type(
        &self,
        value: &YieldType,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().save_yield_type(value, expected))
    }

    pub fn delete_yield_type(
        &self,
        id: YieldTypeId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().delete_yield_type(id, expected))
    }

    pub fn ingredient_properties(
        &self,
    ) -> Result<Vec<Versioned<IngredientProperty>>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().ingredient_properties())
    }

    pub fn save_ingredient_property(
        &self,
        value: &IngredientProperty,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work.transaction(|session| {
            session
                .catalogues()
                .save_ingredient_property(value, expected)
        })
    }

    pub fn delete_ingredient_property(
        &self,
        id: IngredientPropertyId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        self.unit_of_work.transaction(|session| {
            session
                .catalogues()
                .delete_ingredient_property(id, expected)
        })
    }

    pub fn units(&self) -> Result<Vec<Versioned<Unit>>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().units())
    }

    pub fn save_unit(
        &self,
        unit: &Unit,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work.transaction(|session| match expected {
            None => session.catalogues().insert_unit(unit),
            Some(revision) => session.catalogues().update_unit(unit, revision),
        })
    }

    pub fn delete_unit(&self, id: UnitId, expected: Revision) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().delete_unit(id, expected))
    }

    pub fn unit_aliases(&self, id: UnitId) -> Result<Vec<String>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.catalogues().unit_aliases(id))
    }

    pub fn replace_unit_aliases(
        &self,
        id: UnitId,
        aliases: &[String],
        expected: Revision,
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work.transaction(|session| {
            session
                .catalogues()
                .replace_unit_aliases(id, aliases, expected)
        })
    }
}
