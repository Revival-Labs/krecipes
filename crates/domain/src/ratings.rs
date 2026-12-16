// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::collections::HashSet;

use crate::identity::{RatingCriterionId, RatingId, RecipeId};
use crate::quantity::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatingCriterion {
    id: RatingCriterionId,
    name: String,
}

impl RatingCriterion {
    pub fn new(id: RatingCriterionId, name: impl Into<String>) -> Result<Self, RatingError> {
        let name = name.into().trim().to_owned();
        if name.is_empty() {
            return Err(RatingError::EmptyName);
        }
        Ok(Self { id, name })
    }

    pub const fn id(&self) -> RatingCriterionId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RatingScore {
    criterion_id: RatingCriterionId,
    value: Decimal,
}

impl RatingScore {
    pub const fn new(criterion_id: RatingCriterionId, value: Decimal) -> Self {
        Self {
            criterion_id,
            value,
        }
    }

    pub const fn criterion_id(self) -> RatingCriterionId {
        self.criterion_id
    }

    pub const fn value(self) -> Decimal {
        self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rating {
    id: RatingId,
    recipe_id: RecipeId,
    rater_label: Option<String>,
    comment: Option<String>,
    scores: Vec<RatingScore>,
}

impl Rating {
    pub fn new(
        id: RatingId,
        recipe_id: RecipeId,
        rater_label: Option<String>,
        comment: Option<String>,
        scores: Vec<RatingScore>,
    ) -> Result<Self, RatingError> {
        let mut criterion_ids = HashSet::with_capacity(scores.len());
        for score in &scores {
            validate_score(score.value)?;
            if !criterion_ids.insert(score.criterion_id) {
                return Err(RatingError::DuplicateCriterion);
            }
        }
        if scores.is_empty() {
            return Err(RatingError::EmptyScores);
        }
        Ok(Self {
            id,
            recipe_id,
            rater_label,
            comment,
            scores,
        })
    }

    pub const fn id(&self) -> RatingId {
        self.id
    }

    pub const fn recipe_id(&self) -> RecipeId {
        self.recipe_id
    }

    pub fn rater_label(&self) -> Option<&str> {
        self.rater_label.as_deref()
    }

    pub fn comment(&self) -> Option<&str> {
        self.comment.as_deref()
    }

    pub fn scores(&self) -> &[RatingScore] {
        &self.scores
    }

    pub fn validate_criteria(&self, criteria: &[RatingCriterion]) -> Result<(), RatingError> {
        let known: HashSet<_> = criteria.iter().map(RatingCriterion::id).collect();
        if self
            .scores
            .iter()
            .any(|score| !known.contains(&score.criterion_id))
        {
            return Err(RatingError::UnknownCriterion);
        }
        Ok(())
    }
}

/// A criterion mean rounded to hundredths using integer arithmetic.
/// `average_hundredths == 375` represents 3.75 stars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CriterionAverage {
    criterion_id: RatingCriterionId,
    sample_count: u64,
    average_hundredths: u16,
}

impl CriterionAverage {
    pub const fn criterion_id(self) -> RatingCriterionId {
        self.criterion_id
    }

    pub const fn sample_count(self) -> u64 {
        self.sample_count
    }

    pub const fn average_hundredths(self) -> u16 {
        self.average_hundredths
    }
}

/// Stable search-facing rating values. Empty collections have no average, not zero.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RatingAggregate {
    rating_count: u64,
    average_hundredths: Option<u16>,
    criteria: Vec<CriterionAverage>,
}

impl RatingAggregate {
    pub const fn rating_count(&self) -> u64 {
        self.rating_count
    }

    pub const fn average_hundredths(&self) -> Option<u16> {
        self.average_hundredths
    }

    pub fn criteria(&self) -> &[CriterionAverage] {
        &self.criteria
    }

    pub fn criterion(&self, id: RatingCriterionId) -> Option<CriterionAverage> {
        self.criteria
            .iter()
            .copied()
            .find(|item| item.criterion_id == id)
    }
}

/// Compute deterministic recipe and per-criterion means.
///
/// Each rating first receives an equal-weight mean of its supplied criterion scores,
/// rounded to two decimal places. The recipe mean is then the equal-weight mean of
/// those per-rating values, also rounded to two places. Criterion means use all
/// ratings that supplied that criterion. Every division uses integer HALF_UP
/// rounding; no floating-point or database aggregate is involved.
pub fn aggregate_ratings(ratings: &[Rating]) -> Result<RatingAggregate, RatingError> {
    if ratings.is_empty() {
        return Ok(RatingAggregate::default());
    }

    let recipe_id = ratings[0].recipe_id;
    let mut rating_ids = HashSet::with_capacity(ratings.len());
    let mut rating_average_sum = 0_u128;
    let mut criterion_sums: BTreeMap<RatingCriterionId, (u128, u128)> = BTreeMap::new();

    for rating in ratings {
        if rating.recipe_id != recipe_id {
            return Err(RatingError::MismatchedRecipe);
        }
        if !rating_ids.insert(rating.id) {
            return Err(RatingError::DuplicateRating);
        }
        if rating.scores.is_empty() {
            return Err(RatingError::EmptyScores);
        }

        let mut rating_score_sum = 0_u128;
        for score in &rating.scores {
            validate_score(score.value)?;
            let points = u128::try_from(score.value.coefficient())
                .map_err(|_| RatingError::AggregationOverflow)?;
            rating_score_sum = rating_score_sum
                .checked_add(points)
                .ok_or(RatingError::AggregationOverflow)?;
            let totals = criterion_sums.entry(score.criterion_id).or_insert((0, 0));
            totals.0 = totals
                .0
                .checked_add(points)
                .ok_or(RatingError::AggregationOverflow)?;
            totals.1 = totals
                .1
                .checked_add(1)
                .ok_or(RatingError::AggregationOverflow)?;
        }

        let within_rating = rounded_hundredths(
            rating_score_sum,
            u128::try_from(rating.scores.len()).map_err(|_| RatingError::AggregationOverflow)?,
        )?;
        rating_average_sum = rating_average_sum
            .checked_add(u128::from(within_rating))
            .ok_or(RatingError::AggregationOverflow)?;
    }

    let rating_count =
        u64::try_from(ratings.len()).map_err(|_| RatingError::AggregationOverflow)?;
    let average_hundredths = Some(rounded_mean_hundredths(
        rating_average_sum,
        u128::from(rating_count),
    )?);
    let mut criteria = Vec::with_capacity(criterion_sums.len());
    for (criterion_id, (sum, count)) in criterion_sums {
        criteria.push(CriterionAverage {
            criterion_id,
            sample_count: u64::try_from(count).map_err(|_| RatingError::AggregationOverflow)?,
            average_hundredths: rounded_hundredths(sum, count)?,
        });
    }

    Ok(RatingAggregate {
        rating_count,
        average_hundredths,
        criteria,
    })
}

fn validate_score(value: Decimal) -> Result<(), RatingError> {
    if value.scale() != 0 || !(1..=5).contains(&value.coefficient()) {
        return Err(RatingError::InvalidScore);
    }
    Ok(())
}

fn rounded_hundredths(numerator: u128, denominator: u128) -> Result<u16, RatingError> {
    if denominator == 0 {
        return Err(RatingError::EmptyScores);
    }
    let scaled = numerator
        .checked_mul(100)
        .and_then(|value| value.checked_add(denominator / 2))
        .ok_or(RatingError::AggregationOverflow)?;
    u16::try_from(scaled / denominator).map_err(|_| RatingError::AggregationOverflow)
}

/// Average values that are already expressed in hundredths, without scaling twice.
fn rounded_mean_hundredths(numerator: u128, denominator: u128) -> Result<u16, RatingError> {
    if denominator == 0 {
        return Err(RatingError::EmptyScores);
    }
    let rounded = numerator
        .checked_add(denominator / 2)
        .ok_or(RatingError::AggregationOverflow)?
        / denominator;
    u16::try_from(rounded).map_err(|_| RatingError::AggregationOverflow)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatingError {
    EmptyName,
    EmptyScores,
    InvalidScore,
    DuplicateCriterion,
    UnknownCriterion,
    MismatchedRecipe,
    DuplicateRating,
    AggregationOverflow,
}
