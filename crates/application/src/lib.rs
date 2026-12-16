// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod backup;
pub mod catalogues;
pub mod ratings;
pub mod recipes;
pub mod repositories;
pub mod unit_of_work;

pub use backup::{ActiveGeneration, BackupPort, BackupSummary, BackupUseCases, RestorePreview};
pub use catalogues::CatalogueUseCases;
pub use recipes::{RecipeUseCases, SystemUtcClock, UtcClock};
pub use repositories::{
    CatalogueQuery, RecipeCursor, RecipeCursorValue, RecipeDeletePreview, RecipeQuery,
    RecipeRecord, RecipeSort, RecipeSummaryPage, RepositoryError, Revision, SortDirection,
    Versioned,
};
pub use unit_of_work::{RepositorySession, UnitOfWork};

use krecipes_domain::product_identity;

/// Returns neutral startup text for the desktop shell.
///
/// This deliberately does not open a database, inspect user files, or contact a service.
pub fn startup_message() -> String {
    let identity = product_identity();
    format!(
        "{} — {} desktop shell",
        identity.name, identity.release_line
    )
}

#[cfg(test)]
mod tests {
    use super::startup_message;

    #[test]
    fn startup_message_uses_domain_identity() {
        assert_eq!(startup_message(), "KRecipes Modern — 0.x desktop shell");
    }
}
