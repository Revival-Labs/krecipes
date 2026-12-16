// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{HashMap, HashSet};

use crate::catalogue::{Category, IngredientCatalogueItem, PreparationMethod};
use crate::identity::{
    AuthorId, CategoryId, IngredientCatalogueItemId, IngredientEntryId, IngredientGroupId,
    InstructionStepId, Position, PreparationMethodId, RecipeId,
};
use crate::measurement::Unit;
use crate::quantity::{IngredientAmount, QuantityUnit, Yield};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionStep {
    id: InstructionStepId,
    recipe_id: RecipeId,
    position: Position,
    text: String,
}

impl InstructionStep {
    pub fn new(
        id: InstructionStepId,
        recipe_id: RecipeId,
        position: Position,
        text: impl Into<String>,
    ) -> Result<Self, RecipeError> {
        let text = text.into();
        if text.trim().is_empty() {
            return Err(RecipeError::EmptyText);
        }
        Ok(Self {
            id,
            recipe_id,
            position,
            text,
        })
    }

    pub const fn id(&self) -> InstructionStepId {
        self.id
    }

    pub const fn recipe_id(&self) -> RecipeId {
        self.recipe_id
    }

    pub const fn position(&self) -> Position {
        self.position
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientGroup {
    id: IngredientGroupId,
    recipe_id: RecipeId,
    position: Position,
    name: String,
}

impl IngredientGroup {
    pub fn new(
        id: IngredientGroupId,
        recipe_id: RecipeId,
        position: Position,
        name: impl Into<String>,
    ) -> Result<Self, RecipeError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(RecipeError::EmptyText);
        }
        Ok(Self {
            id,
            recipe_id,
            position,
            name,
        })
    }

    pub const fn id(&self) -> IngredientGroupId {
        self.id
    }

    pub const fn recipe_id(&self) -> RecipeId {
        self.recipe_id
    }

    pub const fn position(&self) -> Position {
        self.position
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparationAssignment {
    method_id: PreparationMethodId,
    position: Position,
}

impl PreparationAssignment {
    pub const fn new(method_id: PreparationMethodId, position: Position) -> Self {
        Self {
            method_id,
            position,
        }
    }

    pub const fn method_id(self) -> PreparationMethodId {
        self.method_id
    }

    pub const fn position(self) -> Position {
        self.position
    }
}

/// A recipe-specific candidate replacement for one ingredient entry.
/// It is not a catalogue rule and does not change the entry's primary catalogue link or wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecipeIngredientAlternative {
    ingredient_entry_id: IngredientEntryId,
    catalogue_item_id: IngredientCatalogueItemId,
    position: Position,
}

impl RecipeIngredientAlternative {
    pub const fn new(
        ingredient_entry_id: IngredientEntryId,
        catalogue_item_id: IngredientCatalogueItemId,
        position: Position,
    ) -> Self {
        Self {
            ingredient_entry_id,
            catalogue_item_id,
            position,
        }
    }

    pub const fn ingredient_entry_id(self) -> IngredientEntryId {
        self.ingredient_entry_id
    }

    pub const fn catalogue_item_id(self) -> IngredientCatalogueItemId {
        self.catalogue_item_id
    }

    pub const fn position(self) -> Position {
        self.position
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientEntry {
    id: IngredientEntryId,
    recipe_id: RecipeId,
    position: Position,
    wording: String,
    amount: IngredientAmount,
    catalogue_item_id: Option<IngredientCatalogueItemId>,
    group_id: Option<IngredientGroupId>,
    preparations: Vec<PreparationAssignment>,
    alternatives: Vec<RecipeIngredientAlternative>,
}

impl IngredientEntry {
    pub fn new(
        id: IngredientEntryId,
        recipe_id: RecipeId,
        position: Position,
        wording: impl Into<String>,
    ) -> Result<Self, RecipeError> {
        let wording = wording.into();
        if wording.trim().is_empty() {
            return Err(RecipeError::EmptyText);
        }
        Ok(Self {
            id,
            recipe_id,
            position,
            wording,
            amount: IngredientAmount::Unspecified,
            catalogue_item_id: None,
            group_id: None,
            preparations: Vec::new(),
            alternatives: Vec::new(),
        })
    }

    pub fn with_amount(mut self, amount: IngredientAmount) -> Self {
        self.amount = amount;
        self
    }

    pub fn with_catalogue_item(mut self, catalogue_item_id: IngredientCatalogueItemId) -> Self {
        self.catalogue_item_id = Some(catalogue_item_id);
        self
    }

    pub fn with_group(mut self, group_id: IngredientGroupId) -> Self {
        self.group_id = Some(group_id);
        self
    }

    pub fn with_preparations(mut self, preparations: Vec<PreparationAssignment>) -> Self {
        self.preparations = preparations;
        self
    }

    pub fn with_alternatives(mut self, alternatives: Vec<RecipeIngredientAlternative>) -> Self {
        self.alternatives = alternatives;
        self
    }

    pub const fn id(&self) -> IngredientEntryId {
        self.id
    }

    pub const fn recipe_id(&self) -> RecipeId {
        self.recipe_id
    }

    pub const fn position(&self) -> Position {
        self.position
    }

    pub fn wording(&self) -> &str {
        &self.wording
    }

    pub const fn amount(&self) -> IngredientAmount {
        self.amount
    }

    pub const fn catalogue_item_id(&self) -> Option<IngredientCatalogueItemId> {
        self.catalogue_item_id
    }

    pub const fn group_id(&self) -> Option<IngredientGroupId> {
        self.group_id
    }

    pub fn preparations(&self) -> &[PreparationAssignment] {
        &self.preparations
    }

    pub fn alternatives(&self) -> &[RecipeIngredientAlternative] {
        &self.alternatives
    }

    fn validate(&self) -> Result<(), RecipeError> {
        match self.amount {
            IngredientAmount::Exact(quantity) if quantity.amount().is_negative() => {
                return Err(RecipeError::NegativeIngredientAmount);
            }
            IngredientAmount::Range(range)
                if range.lower().amount().is_negative() || range.upper().amount().is_negative() =>
            {
                return Err(RecipeError::NegativeIngredientAmount);
            }
            IngredientAmount::Unspecified
            | IngredientAmount::Exact(_)
            | IngredientAmount::Range(_)
            | IngredientAmount::ToTaste => {}
        }

        let mut method_ids = HashSet::with_capacity(self.preparations.len());
        let mut preparation_positions = HashSet::with_capacity(self.preparations.len());
        for preparation in &self.preparations {
            if !method_ids.insert(preparation.method_id) {
                return Err(RecipeError::DuplicatePreparation);
            }
            if !preparation_positions.insert(preparation.position) {
                return Err(RecipeError::DuplicatePreparationPosition);
            }
        }

        let mut alternative_ids = HashSet::with_capacity(self.alternatives.len());
        let mut alternative_positions = HashSet::with_capacity(self.alternatives.len());
        for alternative in &self.alternatives {
            if alternative.ingredient_entry_id != self.id {
                return Err(RecipeError::WrongAlternativeOwner);
            }
            if Some(alternative.catalogue_item_id) == self.catalogue_item_id {
                return Err(RecipeError::AlternativeIsPrimaryItem);
            }
            if !alternative_ids.insert(alternative.catalogue_item_id) {
                return Err(RecipeError::DuplicateAlternative);
            }
            if !alternative_positions.insert(alternative.position) {
                return Err(RecipeError::DuplicateAlternativePosition);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    id: RecipeId,
    title: String,
    instruction_steps: Vec<InstructionStep>,
    ingredient_groups: Vec<IngredientGroup>,
    ingredient_entries: Vec<IngredientEntry>,
    yield_value: Option<Yield>,
    prep_time_minutes: Option<u32>,
}

impl Recipe {
    pub fn new(
        id: RecipeId,
        title: impl Into<String>,
        instruction_steps: Vec<InstructionStep>,
        ingredient_groups: Vec<IngredientGroup>,
        ingredient_entries: Vec<IngredientEntry>,
    ) -> Result<Self, RecipeError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(RecipeError::EmptyText);
        }
        validate_positions(instruction_steps.iter().map(InstructionStep::position))?;
        validate_positions(ingredient_groups.iter().map(IngredientGroup::position))?;
        validate_positions(ingredient_entries.iter().map(IngredientEntry::position))?;
        validate_unique(instruction_steps.iter().map(InstructionStep::id))?;
        validate_unique(ingredient_groups.iter().map(IngredientGroup::id))?;
        validate_unique(ingredient_entries.iter().map(IngredientEntry::id))?;

        if instruction_steps.iter().any(|step| step.recipe_id != id)
            || ingredient_groups.iter().any(|group| group.recipe_id != id)
            || ingredient_entries.iter().any(|entry| entry.recipe_id != id)
        {
            return Err(RecipeError::WrongAggregateOwner);
        }

        let group_ids: HashSet<_> = ingredient_groups.iter().map(IngredientGroup::id).collect();
        for entry in &ingredient_entries {
            entry.validate()?;
            if entry
                .group_id
                .is_some_and(|group_id| !group_ids.contains(&group_id))
            {
                return Err(RecipeError::GroupNotOwnedByRecipe);
            }
        }

        Ok(Self {
            id,
            title,
            instruction_steps,
            ingredient_groups,
            ingredient_entries,
            yield_value: None,
            prep_time_minutes: None,
        })
    }

    pub fn with_yield(mut self, yield_value: Yield) -> Self {
        self.yield_value = Some(yield_value);
        self
    }

    /// Store a whole-minute preparation duration. `None` means unknown;
    /// `Some(0)` is an explicit zero-minute value.
    pub fn with_prep_time_minutes(mut self, minutes: Option<u32>) -> Self {
        self.prep_time_minutes = minutes;
        self
    }

    pub const fn id(&self) -> RecipeId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn instruction_steps(&self) -> &[InstructionStep] {
        &self.instruction_steps
    }

    pub fn ingredient_groups(&self) -> &[IngredientGroup] {
        &self.ingredient_groups
    }

    pub fn ingredient_entries(&self) -> &[IngredientEntry] {
        &self.ingredient_entries
    }

    pub const fn yield_value(&self) -> Option<Yield> {
        self.yield_value
    }

    pub const fn prep_time_minutes(&self) -> Option<u32> {
        self.prep_time_minutes
    }

    /// Build a duplicate with fresh identities for the recipe and all owned
    /// children. Shared catalogue identities and recipe content are preserved.
    /// The caller must allocate the supplied IDs transactionally.
    pub fn duplicate_with_ids(
        &self,
        recipe_id: RecipeId,
        instruction_step_ids: &[InstructionStepId],
        ingredient_group_ids: &[IngredientGroupId],
        ingredient_entry_ids: &[IngredientEntryId],
    ) -> Result<Self, RecipeError> {
        if recipe_id == self.id
            || instruction_step_ids.len() != self.instruction_steps.len()
            || ingredient_group_ids.len() != self.ingredient_groups.len()
            || ingredient_entry_ids.len() != self.ingredient_entries.len()
            || instruction_step_ids
                .iter()
                .copied()
                .collect::<HashSet<_>>()
                .len()
                != instruction_step_ids.len()
            || ingredient_group_ids
                .iter()
                .copied()
                .collect::<HashSet<_>>()
                .len()
                != ingredient_group_ids.len()
            || ingredient_entry_ids
                .iter()
                .copied()
                .collect::<HashSet<_>>()
                .len()
                != ingredient_entry_ids.len()
            || instruction_step_ids
                .iter()
                .any(|new| self.instruction_steps.iter().any(|old| old.id() == *new))
            || ingredient_group_ids
                .iter()
                .any(|new| self.ingredient_groups.iter().any(|old| old.id() == *new))
            || ingredient_entry_ids
                .iter()
                .any(|new| self.ingredient_entries.iter().any(|old| old.id() == *new))
        {
            return Err(RecipeError::InvalidDuplicateIdentityPlan);
        }

        let group_ids: HashMap<_, _> = self
            .ingredient_groups
            .iter()
            .zip(ingredient_group_ids.iter().copied())
            .map(|(old, new)| (old.id(), new))
            .collect();

        let steps = self
            .instruction_steps
            .iter()
            .zip(instruction_step_ids.iter().copied())
            .map(|(step, id)| InstructionStep::new(id, recipe_id, step.position(), step.text()))
            .collect::<Result<Vec<_>, _>>()?;

        let groups = self
            .ingredient_groups
            .iter()
            .zip(ingredient_group_ids.iter().copied())
            .map(|(group, id)| IngredientGroup::new(id, recipe_id, group.position(), group.name()))
            .collect::<Result<Vec<_>, _>>()?;

        let mut entries = Vec::with_capacity(self.ingredient_entries.len());
        for (entry, id) in self
            .ingredient_entries
            .iter()
            .zip(ingredient_entry_ids.iter().copied())
        {
            let alternatives = entry
                .alternatives()
                .iter()
                .map(|alternative| {
                    RecipeIngredientAlternative::new(
                        id,
                        alternative.catalogue_item_id(),
                        alternative.position(),
                    )
                })
                .collect();
            let mut duplicate =
                IngredientEntry::new(id, recipe_id, entry.position(), entry.wording())?
                    .with_amount(entry.amount())
                    .with_preparations(entry.preparations().to_vec())
                    .with_alternatives(alternatives);

            if let Some(catalogue_item_id) = entry.catalogue_item_id() {
                duplicate = duplicate.with_catalogue_item(catalogue_item_id);
            }
            if let Some(old_group_id) = entry.group_id() {
                let new_group_id = group_ids
                    .get(&old_group_id)
                    .copied()
                    .ok_or(RecipeError::InvalidDuplicateIdentityPlan)?;
                duplicate = duplicate.with_group(new_group_id);
            }
            entries.push(duplicate);
        }

        let mut duplicate = Self::new(recipe_id, self.title.clone(), steps, groups, entries)?
            .with_prep_time_minutes(self.prep_time_minutes);
        if let Some(yield_value) = self.yield_value {
            duplicate = duplicate.with_yield(yield_value);
        }
        Ok(duplicate)
    }

    /// Validates all primary and recipe-specific alternative catalogue links against a snapshot.
    pub fn validate_catalogue_references(
        &self,
        catalogue: &[IngredientCatalogueItem],
    ) -> Result<(), RecipeError> {
        let catalogue_ids: HashSet<_> = catalogue.iter().map(IngredientCatalogueItem::id).collect();
        for entry in &self.ingredient_entries {
            if entry
                .catalogue_item_id
                .is_some_and(|id| !catalogue_ids.contains(&id))
            {
                return Err(RecipeError::MissingCatalogueItem);
            }
            if entry
                .alternatives
                .iter()
                .any(|alternative| !catalogue_ids.contains(&alternative.catalogue_item_id))
            {
                return Err(RecipeError::MissingCatalogueItem);
            }
        }
        Ok(())
    }

    pub fn validate_preparation_references(
        &self,
        methods: &[PreparationMethod],
    ) -> Result<(), RecipeError> {
        let method_ids: HashSet<_> = methods.iter().map(PreparationMethod::id).collect();
        if self.ingredient_entries.iter().any(|entry| {
            entry
                .preparations
                .iter()
                .any(|preparation| !method_ids.contains(&preparation.method_id))
        }) {
            return Err(RecipeError::MissingPreparationMethod);
        }
        Ok(())
    }

    pub fn validate_unit_references(&self, units: &[Unit]) -> Result<(), RecipeError> {
        let unit_ids: HashSet<_> = units.iter().map(Unit::id).collect();
        for entry in &self.ingredient_entries {
            let unit_is_missing = match entry.amount {
                IngredientAmount::Exact(quantity) => match quantity.unit() {
                    QuantityUnit::Unspecified => false,
                    QuantityUnit::Specified(id) => !unit_ids.contains(&id),
                },
                IngredientAmount::Range(range) => match range.lower().unit() {
                    QuantityUnit::Unspecified => false,
                    QuantityUnit::Specified(id) => !unit_ids.contains(&id),
                },
                IngredientAmount::Unspecified | IngredientAmount::ToTaste => false,
            };
            if unit_is_missing {
                return Err(RecipeError::MissingUnit);
            }
        }
        if self
            .yield_value
            .and_then(Yield::unit_id)
            .is_some_and(|id| !unit_ids.contains(&id))
        {
            return Err(RecipeError::MissingUnit);
        }
        Ok(())
    }
}

fn validate_positions(values: impl Iterator<Item = Position>) -> Result<(), RecipeError> {
    let mut positions = HashSet::new();
    if values
        .into_iter()
        .any(|position| !positions.insert(position))
    {
        return Err(RecipeError::DuplicatePosition);
    }
    Ok(())
}

fn validate_unique<T: Eq + std::hash::Hash>(
    values: impl Iterator<Item = T>,
) -> Result<(), RecipeError> {
    let mut ids = HashSet::new();
    if values.into_iter().any(|id| !ids.insert(id)) {
        return Err(RecipeError::DuplicateIdentity);
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    id: AuthorId,
    display_name: String,
}

impl Author {
    pub fn new(id: AuthorId, display_name: impl Into<String>) -> Result<Self, RecipeError> {
        let display_name = display_name.into();
        if display_name.trim().is_empty() {
            return Err(RecipeError::EmptyText);
        }
        Ok(Self { id, display_name })
    }

    pub const fn id(&self) -> AuthorId {
        self.id
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecipeCategory {
    recipe_id: RecipeId,
    category_id: CategoryId,
}

impl RecipeCategory {
    pub const fn new(recipe_id: RecipeId, category_id: CategoryId) -> Self {
        Self {
            recipe_id,
            category_id,
        }
    }

    pub const fn recipe_id(self) -> RecipeId {
        self.recipe_id
    }

    pub const fn category_id(self) -> CategoryId {
        self.category_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecipeAuthor {
    recipe_id: RecipeId,
    author_id: AuthorId,
}

impl RecipeAuthor {
    pub const fn new(recipe_id: RecipeId, author_id: AuthorId) -> Self {
        Self {
            recipe_id,
            author_id,
        }
    }

    pub const fn recipe_id(self) -> RecipeId {
        self.recipe_id
    }

    pub const fn author_id(self) -> AuthorId {
        self.author_id
    }
}

pub fn validate_recipe_categories(
    recipe_id: RecipeId,
    categories: &[RecipeCategory],
) -> Result<(), RecipeError> {
    let mut ids = HashSet::new();
    for link in categories {
        if link.recipe_id != recipe_id {
            return Err(RecipeError::WrongAggregateOwner);
        }
        if !ids.insert(link.category_id) {
            return Err(RecipeError::DuplicateAssociation);
        }
    }
    Ok(())
}

pub fn validate_recipe_author_references(
    recipe_id: RecipeId,
    links: &[RecipeAuthor],
    authors: &[Author],
) -> Result<(), RecipeError> {
    validate_recipe_authors(recipe_id, links)?;
    let known: HashSet<_> = authors.iter().map(Author::id).collect();
    if links.iter().any(|link| !known.contains(&link.author_id)) {
        return Err(RecipeError::MissingAuthor);
    }
    Ok(())
}

pub fn validate_recipe_category_references(
    recipe_id: RecipeId,
    links: &[RecipeCategory],
    categories: &[Category],
) -> Result<(), RecipeError> {
    validate_recipe_categories(recipe_id, links)?;
    let known: HashSet<_> = categories.iter().map(Category::id).collect();
    if links.iter().any(|link| !known.contains(&link.category_id)) {
        return Err(RecipeError::MissingCategory);
    }
    Ok(())
}

pub fn validate_recipe_authors(
    recipe_id: RecipeId,
    authors: &[RecipeAuthor],
) -> Result<(), RecipeError> {
    let mut ids = HashSet::new();
    for link in authors {
        if link.recipe_id != recipe_id {
            return Err(RecipeError::WrongAggregateOwner);
        }
        if !ids.insert(link.author_id) {
            return Err(RecipeError::DuplicateAssociation);
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeError {
    EmptyText,
    DuplicatePosition,
    DuplicateIdentity,
    WrongAggregateOwner,
    GroupNotOwnedByRecipe,
    DuplicatePreparation,
    DuplicatePreparationPosition,
    DuplicateAlternative,
    DuplicateAlternativePosition,
    AlternativeIsPrimaryItem,
    WrongAlternativeOwner,
    NegativeIngredientAmount,
    MissingCatalogueItem,
    MissingPreparationMethod,
    MissingUnit,
    MissingCategory,
    MissingAuthor,
    DuplicateAssociation,
    InvalidDuplicateIdentityPlan,
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    fn recipe_id(value: u64) -> RecipeId {
        RecipeId::try_from_u64(value).expect("non-zero recipe ID")
    }

    fn step_id(value: u64) -> InstructionStepId {
        InstructionStepId::try_from_u64(value).expect("non-zero step ID")
    }

    fn group_id(value: u64) -> IngredientGroupId {
        IngredientGroupId::try_from_u64(value).expect("non-zero group ID")
    }

    fn entry_id(value: u64) -> IngredientEntryId {
        IngredientEntryId::try_from_u64(value).expect("non-zero entry ID")
    }

    #[test]
    fn duplicate_rekeys_owned_rows_and_preserves_recipe_content() {
        let original_id = recipe_id(1);
        let group = IngredientGroup::new(group_id(2), original_id, Position::new(0), "Sauce")
            .expect("valid group");
        let entry = IngredientEntry::new(entry_id(3), original_id, Position::new(0), "tomatoes")
            .expect("valid entry")
            .with_group(group.id());
        let step = InstructionStep::new(step_id(4), original_id, Position::new(0), "Cook gently")
            .expect("valid step");
        let original = Recipe::new(
            original_id,
            "Tomato sauce",
            vec![step],
            vec![group],
            vec![entry],
        )
        .expect("valid recipe")
        .with_prep_time_minutes(Some(0));

        let copy = original
            .duplicate_with_ids(
                recipe_id(10),
                &[step_id(11)],
                &[group_id(12)],
                &[entry_id(13)],
            )
            .expect("duplicate");

        assert_eq!(copy.id(), recipe_id(10));
        assert_eq!(copy.title(), "Tomato sauce");
        assert_eq!(copy.prep_time_minutes(), Some(0));
        assert_eq!(copy.instruction_steps()[0].id(), step_id(11));
        assert_eq!(copy.ingredient_groups()[0].id(), group_id(12));
        assert_eq!(copy.ingredient_entries()[0].id(), entry_id(13));
        assert_eq!(copy.ingredient_entries()[0].group_id(), Some(group_id(12)));
    }

    #[test]
    fn duplicate_rejects_an_incomplete_identity_plan() {
        let original = Recipe::new(recipe_id(1), "Tea", Vec::new(), Vec::new(), Vec::new())
            .expect("valid recipe");
        assert_eq!(
            original.duplicate_with_ids(recipe_id(2), &[step_id(3)], &[], &[]),
            Err(RecipeError::InvalidDuplicateIdentityPlan)
        );
    }

    #[test]
    fn duplicate_rejects_reuse_of_owned_child_identity() {
        let source_id = recipe_id(1);
        let step = InstructionStep::new(step_id(4), source_id, Position::new(0), "Boil")
            .expect("valid step");
        let original = Recipe::new(source_id, "Tea", vec![step], Vec::new(), Vec::new())
            .expect("valid recipe");
        assert_eq!(
            original.duplicate_with_ids(recipe_id(2), &[step_id(4)], &[], &[]),
            Err(RecipeError::InvalidDuplicateIdentityPlan)
        );
    }
}
