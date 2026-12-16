// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use krecipes_domain::identity::{RatingCriterionId, RatingId, RecipeId};
use krecipes_domain::quantity::Decimal;
use krecipes_domain::ratings::{
    aggregate_ratings, Rating, RatingAggregate, RatingCriterion, RatingScore,
};

use crate::recipes::UtcClock;
use crate::repositories::{RatingRecord, RepositoryError, Revision};
use crate::unit_of_work::UnitOfWork;

/// Account-free recipe rating use cases. A rater label is attribution text, never an identity key.
pub struct RatingUseCases<'a, U: UnitOfWork, C: UtcClock> {
    unit_of_work: &'a U,
    clock: &'a C,
}

impl<'a, U: UnitOfWork, C: UtcClock> RatingUseCases<'a, U, C> {
    pub const fn new(unit_of_work: &'a U, clock: &'a C) -> Self {
        Self {
            unit_of_work,
            clock,
        }
    }

    pub fn criteria(&self) -> Result<Vec<RatingCriterion>, RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.ratings().criteria())
    }

    pub fn add_criterion(
        &self,
        name: impl Into<String>,
    ) -> Result<RatingCriterion, RepositoryError> {
        let name = name.into();
        self.unit_of_work.transaction(|session| {
            let existing = session.ratings().criteria()?;
            let normalized = name.trim();
            if existing
                .iter()
                .any(|item| item.name().eq_ignore_ascii_case(normalized))
            {
                return Err(RepositoryError::InvalidValue(
                    "rating criterion name already exists",
                ));
            }
            let id = session.ratings().allocate_criterion_id()?;
            let criterion = RatingCriterion::new(id, normalized).map_err(|_| {
                RepositoryError::InvalidValue("rating criterion name must not be empty")
            })?;
            session.ratings().insert_criterion(&criterion)?;
            Ok(criterion)
        })
    }

    pub fn list(&self, recipe: RecipeId) -> Result<Vec<RatingRecord>, RepositoryError> {
        self.unit_of_work.transaction(|session| {
            session
                .recipes()
                .get(recipe)?
                .ok_or(RepositoryError::NotFound {
                    entity: "recipe",
                    id: recipe.get(),
                })?;
            session.ratings().ratings_for_recipe(recipe)
        })
    }

    /// Add a rating with at least one criterion score. The initial revision is one.
    pub fn create(
        &self,
        recipe: RecipeId,
        rater_label: Option<String>,
        comment: Option<String>,
        scores: Vec<RatingScore>,
    ) -> Result<RatingRecord, RepositoryError> {
        let created_at = self.clock.now_utc();
        self.unit_of_work.transaction(|session| {
            session
                .recipes()
                .get(recipe)?
                .ok_or(RepositoryError::NotFound {
                    entity: "recipe",
                    id: recipe.get(),
                })?;
            let criteria = session.ratings().criteria()?;
            let id = session.ratings().allocate_rating_id()?;
            let rating = Rating::new(id, recipe, rater_label, comment, scores).map_err(|_| {
                RepositoryError::InvalidValue(
                    "rating must contain unique criteria and integer scores from 1 to 5",
                )
            })?;
            rating.validate_criteria(&criteria).map_err(|_| {
                RepositoryError::InvalidValue("rating references an unknown criterion")
            })?;
            session.ratings().insert_rating(&rating, &created_at)?;
            session
                .ratings()
                .find_rating(recipe, id)?
                .ok_or(RepositoryError::NotFound {
                    entity: "rating",
                    id: id.get(),
                })
        })
    }

    /// Save an edited rating using optimistic concurrency; `created_at` is never rewritten.
    pub fn update(&self, rating: &Rating, expected: Revision) -> Result<Revision, RepositoryError> {
        let updated_at = self.clock.now_utc();
        self.unit_of_work.transaction(|session| {
            let criteria = session.ratings().criteria()?;
            rating.validate_criteria(&criteria).map_err(|_| {
                RepositoryError::InvalidValue("rating references an unknown criterion")
            })?;
            session
                .ratings()
                .update_rating(rating, expected, &updated_at)
        })
    }

    /// Remove one recipe-owned rating only when the caller's observed revision is current.
    pub fn remove(
        &self,
        recipe: RecipeId,
        rating: RatingId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        self.unit_of_work
            .transaction(|session| session.ratings().delete_rating(recipe, rating, expected))
    }

    /// Stable search-facing values derived from the same persisted ratings shown by the editor.
    pub fn aggregate(&self, recipe: RecipeId) -> Result<RatingAggregate, RepositoryError> {
        let records = self.list(recipe)?;
        let ratings = records
            .into_iter()
            .map(|record| record.rating().value().clone())
            .collect::<Vec<_>>();
        aggregate_ratings(&ratings)
            .map_err(|_| RepositoryError::InvalidValue("stored ratings cannot be aggregated"))
    }
}

/// Build an exact whole-star score from the editor's selected value.
pub fn score(criterion: RatingCriterionId, stars: u8) -> Result<RatingScore, RepositoryError> {
    if !(1..=5).contains(&stars) {
        return Err(RepositoryError::InvalidValue(
            "rating score must be an integer from 1 to 5",
        ));
    }
    let value = Decimal::new(i128::from(stars), 0)
        .map_err(|_| RepositoryError::InvalidValue("rating score is out of range"))?;
    Ok(RatingScore::new(criterion, value))
}
