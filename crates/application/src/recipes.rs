// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::{SystemTime, UNIX_EPOCH};

use krecipes_domain::identity::{AuthorId, CategoryId, RecipeId};
use krecipes_domain::recipe::Recipe;

use crate::repositories::{
    RecipeDeletePreview, RecipeQuery, RecipeRecord, RecipeSummary, RecipeSummaryPage,
    RepositoryError, Revision,
};
use crate::unit_of_work::UnitOfWork;

/// UTC wall-clock source. Tests should inject a fixed clock rather than sleep.
pub trait UtcClock {
    /// Return an RFC 3339 UTC timestamp ending in `Z` with millisecond precision.
    fn now_utc(&self) -> String;
}

/// Standard-library-only UTC clock implementation; no dependency or local-time conversion.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemUtcClock;

impl UtcClock for SystemUtcClock {
    fn now_utc(&self) -> String {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let seconds = elapsed.as_secs();
        let days = (seconds / 86_400) as i64;
        let day_seconds = seconds % 86_400;
        let (year, month, day) = civil_from_days(days);
        let hour = day_seconds / 3_600;
        let minute = (day_seconds % 3_600) / 60;
        let second = day_seconds % 60;
        format!(
            "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{:03}Z",
            elapsed.subsec_millis()
        )
    }
}

fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let shifted = days_since_epoch + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

/// Application use cases for the KRE-043 recipe lifecycle.
/// The Unit of Work makes every root/child/association write atomic.
pub struct RecipeUseCases<'a, U: UnitOfWork, C: UtcClock> {
    unit_of_work: &'a U,
    clock: &'a C,
}

impl<'a, U: UnitOfWork, C: UtcClock> RecipeUseCases<'a, U, C> {
    pub const fn new(unit_of_work: &'a U, clock: &'a C) -> Self {
        Self {
            unit_of_work,
            clock,
        }
    }

    pub fn list(&self, query: &RecipeQuery) -> Result<Vec<RecipeSummary>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.recipes().search(query))
    }

    pub fn search_page(&self, query: &RecipeQuery) -> Result<RecipeSummaryPage, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.recipes().search_page(query))
    }

    /// Opening a recipe detail records access metadata without advancing its content revision.
    pub fn view(&self, id: RecipeId) -> Result<RecipeRecord, RepositoryError> {
        let accessed_at = self.clock.now_utc();
        self.unit_of_work.transaction(|session| {
            let recipes = session.recipes();
            recipes.mark_accessed(id, &accessed_at)?;
            recipes.get_record(id)?.ok_or(RepositoryError::NotFound {
                entity: "recipe",
                id: id.get(),
            })
        })
    }

    pub fn create(&self, recipe: &Recipe) -> Result<Revision, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.recipes().insert(recipe))
    }

    /// Create a recipe and replace its shared category/author links atomically.
    pub fn create_with_associations(
        &self,
        recipe: &Recipe,
        categories: &[CategoryId],
        authors: &[AuthorId],
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work.transaction(|session| {
            let recipes = session.recipes();
            let revision = recipes.insert(recipe)?;
            recipes.replace_categories(recipe.id(), categories)?;
            recipes.replace_authors(recipe.id(), authors)?;
            Ok(revision)
        })
    }

    pub fn update(&self, recipe: &Recipe, expected: Revision) -> Result<Revision, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.recipes().update(recipe, expected))
    }

    /// Update recipe content and replace shared category/author links atomically.
    pub fn update_with_associations(
        &self,
        recipe: &Recipe,
        expected: Revision,
        categories: &[CategoryId],
        authors: &[AuthorId],
    ) -> Result<Revision, RepositoryError> {
        self.unit_of_work.transaction(|session| {
            let recipes = session.recipes();
            let revision = recipes.update(recipe, expected)?;
            recipes.replace_categories(recipe.id(), categories)?;
            recipes.replace_authors(recipe.id(), authors)?;
            Ok(revision)
        })
    }

    pub fn delete_preview(&self, id: RecipeId) -> Result<RecipeDeletePreview, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.recipes().delete_preview(id))
    }

    /// Call only after the presentation layer has shown the preview and obtained explicit
    /// confirmation. The expected revision protects against a stale confirmation dialog.
    pub fn delete(&self, id: RecipeId, expected: Revision) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.recipes().delete(id, expected))
    }

    /// Duplicate recipe content and owned children with fresh identities. Categories, author
    /// credits and immutable photo references are copied by the repository in the same transaction;
    /// ratings are intentionally not copied. The duplicate receives fresh lifecycle timestamps.
    pub fn duplicate(&self, source_id: RecipeId) -> Result<RecipeId, RepositoryError> {
        self.unit_of_work.transaction(|session| {
            let recipes = session.recipes();
            let source = recipes.get(source_id)?.ok_or(RepositoryError::NotFound {
                entity: "recipe",
                id: source_id.get(),
            })?;
            let new_recipe_id = recipes.allocate_recipe_id()?;
            let step_ids = (0..source.value().instruction_steps().len())
                .map(|_| recipes.allocate_instruction_step_id())
                .collect::<Result<Vec<_>, _>>()?;
            let group_ids = (0..source.value().ingredient_groups().len())
                .map(|_| recipes.allocate_ingredient_group_id())
                .collect::<Result<Vec<_>, _>>()?;
            let entry_ids = (0..source.value().ingredient_entries().len())
                .map(|_| recipes.allocate_ingredient_entry_id())
                .collect::<Result<Vec<_>, _>>()?;

            let duplicate = source
                .value()
                .duplicate_with_ids(new_recipe_id, &step_ids, &group_ids, &entry_ids)
                .map_err(|_| {
                    RepositoryError::InvalidValue(
                        "recipe duplication could not construct a valid identity mapping",
                    )
                })?;
            recipes.insert(&duplicate)?;
            recipes.copy_shared_associations(source_id, new_recipe_id)?;
            Ok(new_recipe_id)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{civil_from_days, SystemUtcClock, UtcClock};

    #[test]
    fn unix_epoch_and_leap_day_convert_to_gregorian_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
    }

    #[test]
    fn system_clock_emits_an_explicit_utc_timestamp() {
        let timestamp = SystemUtcClock.now_utc();
        assert_eq!(timestamp.len(), 24);
        assert!(timestamp.ends_with('Z'));
        assert_eq!(timestamp.as_bytes()[10], b'T');
    }
}
