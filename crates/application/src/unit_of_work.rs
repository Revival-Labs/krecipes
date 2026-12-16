// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::repositories::{
    CatalogueRepository, RatingRepository, RecipeRepository, RepositoryError,
};

/// The repositories visible during one transaction. Implementations are scoped to the
/// transaction lifetime and must not escape the callback that receives this value.
pub trait RepositorySession {
    fn recipes(&mut self) -> &mut dyn RecipeRepository;
    fn catalogues(&mut self) -> &mut dyn CatalogueRepository;
    fn ratings(&mut self) -> &mut dyn RatingRepository;
}

/// Executes one application operation with transaction-scoped repositories.
///
/// The Unit of Work commits when the callback returns `Ok` and rolls back when it
/// returns `Err`. Repository handles are not available outside this callback.
pub trait UnitOfWork {
    fn transaction<T, F>(&self, operation: F) -> Result<T, RepositoryError>
    where
        F: FnOnce(&mut dyn RepositorySession) -> Result<T, RepositoryError>;
}
