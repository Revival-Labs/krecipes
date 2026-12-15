// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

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
        let name = name.into();
        if name.trim().is_empty() {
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
            if !criterion_ids.insert(score.criterion_id) {
                return Err(RatingError::DuplicateCriterion);
            }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatingError {
    EmptyName,
    DuplicateCriterion,
    UnknownCriterion,
}
