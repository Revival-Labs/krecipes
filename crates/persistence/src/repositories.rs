// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use std::collections::HashSet;

use krecipes_application::repositories::{
    CatalogueQuery, CatalogueRepository, RatingRecord, RatingRepository, RecipeDeletePreview,
    RecipeCursor, RecipeCursorValue, RecipeQuery, RecipeRecord, RecipeRepository, RecipeSort,
    RecipeSummary, RecipeSummaryPage, RepositoryError, Revision, SortDirection, Versioned,
};
use krecipes_domain::catalogue::{
    CatalogueSubstitution, Category, IngredientCatalogueItem, PreparationMethod,
};
use krecipes_domain::identity::{
    AuthorId, CategoryId, IngredientCatalogueItemId, IngredientEntryId, IngredientGroupId,
    IngredientPropertyId, InstructionStepId, Position, PreparationMethodId, RatingCriterionId,
    RatingId, RecipeId, UnitId, YieldTypeId,
};
use krecipes_domain::measurement::{
    Dimension, IngredientWeightConversion, Rational, Unit, UnitConversion,
};
use krecipes_domain::properties::{
    IngredientProperty, PropertyKind, PropertyMeasurementBasis, PropertySemanticKind,
};
use krecipes_domain::quantity::{
    Decimal, IngredientAmount, Quantity, QuantityRange, QuantityUnit, Yield, YieldType,
};
use krecipes_domain::ratings::{Rating, RatingCriterion, RatingScore};
use krecipes_domain::recipe::{
    Author, IngredientEntry, IngredientGroup, InstructionStep, PreparationAssignment, Recipe,
    RecipeIngredientAlternative,
};

use crate::{decode_i128, decode_id};

type RecipeRootRow = (
    String,
    Option<Vec<u8>>,
    Option<Vec<u8>>,
    Option<i64>,
    Option<Vec<u8>>,
    Option<i64>,
    i64,
);

type IngredientAmountColumns = (
    &'static str,
    Option<Vec<u8>>,
    Option<i64>,
    Option<Vec<u8>>,
    Option<i64>,
    Option<Vec<u8>>,
    Option<i64>,
    Option<Vec<u8>>,
);

type YieldColumns = (
    Option<Vec<u8>>,
    Option<Vec<u8>>,
    Option<i64>,
    Option<Vec<u8>>,
);

pub(crate) struct SqliteRepositorySession<'a> {
    recipes: SqliteRecipeRepository<'a>,
    catalogues: SqliteCatalogueRepository<'a>,
    ratings: SqliteRatingRepository<'a>,
}

impl<'a> SqliteRepositorySession<'a> {
    pub(crate) fn new(connection: &'a Connection) -> Self {
        Self {
            recipes: SqliteRecipeRepository { connection },
            catalogues: SqliteCatalogueRepository { connection },
            ratings: SqliteRatingRepository { connection },
        }
    }
}

impl krecipes_application::unit_of_work::RepositorySession for SqliteRepositorySession<'_> {
    fn recipes(&mut self) -> &mut dyn RecipeRepository {
        &mut self.recipes
    }

    fn catalogues(&mut self) -> &mut dyn CatalogueRepository {
        &mut self.catalogues
    }

    fn ratings(&mut self) -> &mut dyn RatingRepository {
        &mut self.ratings
    }
}

struct SqliteRecipeRepository<'a> {
    connection: &'a Connection,
}

impl RecipeRepository for SqliteRecipeRepository<'_> {
    fn get(&self, id: RecipeId) -> Result<Option<Versioned<Recipe>>, RepositoryError> {
        load_recipe(self.connection, id)
    }

    fn get_record(&self, id: RecipeId) -> Result<Option<RecipeRecord>, RepositoryError> {
        let Some(recipe) = self.get(id)? else {
            return Ok(None);
        };
        let encoded = encode_u64(id.get());
        let (created_at, updated_at, accessed_at): (String, String, Option<String>) = self
            .connection
            .query_row(
                "SELECT created_at, updated_at, accessed_at FROM recipes WHERE id = ?1",
                [encoded.as_slice()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(storage)?;
        Ok(Some(RecipeRecord::new(
            recipe,
            created_at,
            updated_at,
            accessed_at,
        )))
    }

    fn search(&self, query: &RecipeQuery) -> Result<Vec<RecipeSummary>, RepositoryError> {
        Ok(self.search_page(query)?.items)
    }

    fn search_page(&self, query: &RecipeQuery) -> Result<RecipeSummaryPage, RepositoryError> {
        let mut predicates = Vec::<String>::new();
        let mut values = Vec::<Value>::new();

        if let Some(text) = query.text_contains() {
            if text.chars().count() >= 3 {
                // FTS5 trigram MATCH is a literal substring search when its input
                // is quoted. Double quotes are escaped according to FTS5 syntax.
                let phrase = format!("\"{}\"", text.replace('"', "\"\""));
                predicates.push(
                    "r.id IN (SELECT d.recipe_id FROM recipe_search_fts \
                     JOIN recipe_search_documents d ON d.rowid = recipe_search_fts.rowid \
                     WHERE recipe_search_fts MATCH ?)".to_owned(),
                );
                values.push(Value::Text(phrase));
            } else {
                // FTS5 trigram does not index queries shorter than three Unicode
                // characters. Keep their semantics as literal substring scans.
                predicates.push(
                    "EXISTS (SELECT 1 FROM recipe_search_documents d \
                     WHERE d.recipe_id = r.id AND \
                     (instr(krecipes_lower(d.title), krecipes_lower(?)) > 0 OR \
                      instr(krecipes_lower(d.instructions), krecipes_lower(?)) > 0))".to_owned(),
                );
                values.push(Value::Text(text.to_owned()));
                values.push(Value::Text(text.to_owned()));
            }
        }

        if !query.category_ids().is_empty() {
            let placeholders = std::iter::repeat_n("?", query.category_ids().len())
                .collect::<Vec<_>>().join(", ");
            predicates.push(format!(
                "EXISTS (SELECT 1 FROM recipe_categories rc \
                 WHERE rc.recipe_id = r.id AND rc.category_id IN (\
                   WITH RECURSIVE descendants(id) AS (\
                     SELECT id FROM categories WHERE id IN ({placeholders}) \
                     UNION SELECT c.id FROM categories c \
                     JOIN descendants d ON c.parent_id = d.id\
                   ) SELECT id FROM descendants))"
            ));
            values.extend(query.category_ids().iter().map(|id| {
                Value::Blob(encode_u64(id.get()).to_vec())
            }));
        }

        if !query.author_ids().is_empty() {
            let placeholders = std::iter::repeat_n("?", query.author_ids().len())
                .collect::<Vec<_>>().join(", ");
            predicates.push(format!(
                "EXISTS (SELECT 1 FROM recipe_authors ra WHERE ra.recipe_id = r.id \
                 AND ra.author_id IN ({placeholders}))"
            ));
            values.extend(query.author_ids().iter().map(|id| {
                Value::Blob(encode_u64(id.get()).to_vec())
            }));
        }

        if !query.ingredient_ids().is_empty() {
            let placeholders = std::iter::repeat_n("?", query.ingredient_ids().len())
                .collect::<Vec<_>>().join(", ");
            predicates.push(format!(
                "EXISTS (SELECT 1 FROM ingredient_entries ie WHERE ie.recipe_id = r.id \
                 AND ie.catalogue_item_id IN ({placeholders}))"
            ));
            values.extend(query.ingredient_ids().iter().map(|id| {
                Value::Blob(encode_u64(id.get()).to_vec())
            }));
        }

        let (sort_expression, cursor_kind) = match query.sort() {
            RecipeSort::Title => ("r.title COLLATE NOCASE", 0),
            RecipeSort::UpdatedAt => ("r.updated_at", 0),
            RecipeSort::CreatedAt => ("r.created_at", 0),
            // Missing lifecycle metadata sorts before known values in ascending
            // order; the same sentinel is used by the cursor predicate.
            RecipeSort::PreparationTimeMinutes => ("COALESCE(r.prep_time_minutes, -1)", 1),
        };
        if let Some(cursor) = query.after() {
            if cursor.sort() != query.sort() || cursor.direction() != query.direction() {
                return Err(RepositoryError::InvalidValue(
                    "recipe cursor does not match the query sort and direction",
                ));
            }
            let operator = match query.direction() {
                SortDirection::Ascending => ">",
                SortDirection::Descending => "<",
            };
            let cursor_value = match (cursor_kind, cursor.value()) {
                (0, RecipeCursorValue::Text(value)) => Value::Text(value.clone()),
                (1, RecipeCursorValue::Integer(value)) => Value::Integer(*value),
                _ => return Err(RepositoryError::InvalidValue("recipe cursor key type is invalid")),
            };
            predicates.push(format!(
                "({sort_expression} {operator} ? OR \
                 ({sort_expression} = ? AND r.id > ?))"
            ));
            values.push(cursor_value.clone());
            values.push(cursor_value);
            values.push(Value::Blob(encode_u64(cursor.recipe_id().get()).to_vec()));
        }

        let where_clause = if predicates.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", predicates.join(" AND "))
        };
        let direction = match query.direction() {
            SortDirection::Ascending => "ASC",
            SortDirection::Descending => "DESC",
        };
        let page_size = query.page_size().clamp(1, 200);
        let sql = format!(
            "SELECT r.id, r.title, r.revision, {sort_expression} AS cursor_key \
             FROM recipes r{where_clause} \
             ORDER BY {sort_expression} {direction}, r.id ASC LIMIT ? OFFSET ?"
        );
        values.push(Value::Integer(i64::from(page_size) + 1));
        values.push(Value::Integer(if query.after().is_some() { 0 } else {
            i64::from(query.offset())
        }));

        let mut statement = self.connection.prepare(&sql).map_err(storage)?;
        let rows = statement.query_map(params_from_iter(values), |row| {
            Ok((
                row.get::<_, Vec<u8>>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Value>(3)?,
            ))
        }).map_err(storage)?;
        let mut collected = rows.map(|row| {
            let (encoded_id, title, revision, key) = row.map_err(storage)?;
            let id = recipe_id(&encoded_id)?;
            let cursor_value = match (cursor_kind, key) {
                (0, Value::Text(value)) => RecipeCursorValue::Text(value),
                (1, Value::Integer(value)) => RecipeCursorValue::Integer(value),
                _ => return Err(RepositoryError::InvalidValue("SQLite returned an invalid recipe sort key")),
            };
            Ok((RecipeSummary {
                id,
                title,
                revision: revision_value(revision)?,
            }, cursor_value))
        }).collect::<Result<Vec<_>, RepositoryError>>()?;

        let has_more = collected.len() > page_size as usize;
        if has_more {
            collected.pop();
        }
        let next_cursor = if has_more {
            collected.last().map(|(summary, value)| RecipeCursor::new(
                query.sort(), query.direction(), value.clone(), summary.id,
            ))
        } else { None };
        Ok(RecipeSummaryPage {
            items: collected.into_iter().map(|(summary, _)| summary).collect(),
            next_cursor,
        })
    }

    fn insert(&mut self, recipe: &Recipe) -> Result<Revision, RepositoryError> {
        let id = encode_u64(recipe.id().get());
        let (yield_type, yield_coefficient, yield_scale, yield_unit) = yield_columns(recipe)?;
        let prep_time = recipe.prep_time_minutes().map(i64::from);
        self.connection
            .execute(
                "INSERT INTO recipes \
                 (id, title, yield_type_id, yield_amount_coefficient, yield_amount_scale, yield_unit_id, revision, prep_time_minutes) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)",
                params![
                    id.as_slice(),
                    recipe.title(),
                    yield_type.as_deref(),
                    yield_coefficient.as_deref(),
                    yield_scale,
                    yield_unit.as_deref(),
                    prep_time
                ],
            )
            .map_err(storage)?;
        write_recipe_children(self.connection, recipe)?;
        Ok(Revision::INITIAL)
    }

    fn update(&mut self, recipe: &Recipe, expected: Revision) -> Result<Revision, RepositoryError> {
        let id = encode_u64(recipe.id().get());
        let expected_sql = revision_sql(expected)?;
        let next = next_revision(expected)?;
        let (yield_type, yield_coefficient, yield_scale, yield_unit) = yield_columns(recipe)?;
        let prep_time = recipe.prep_time_minutes().map(i64::from);
        let changed = self
            .connection
            .execute(
                "UPDATE recipes SET title = ?1, yield_type_id = ?2, \
                 yield_amount_coefficient = ?3, yield_amount_scale = ?4, yield_unit_id = ?5, \
                 prep_time_minutes = ?6, revision = revision + 1, \
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') \
                 WHERE id = ?7 AND revision = ?8",
                params![
                    recipe.title(),
                    yield_type.as_deref(),
                    yield_coefficient.as_deref(),
                    yield_scale,
                    yield_unit.as_deref(),
                    prep_time,
                    id.as_slice(),
                    expected_sql
                ],
            )
            .map_err(storage)?;
        if changed != 1 {
            return Err(self.recipe_conflict(recipe.id(), expected)?);
        }
        write_recipe_children(self.connection, recipe)?;
        Ok(next)
    }

    fn delete(&mut self, id: RecipeId, expected: Revision) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let changed = self
            .connection
            .execute(
                "DELETE FROM recipes WHERE id = ?1 AND revision = ?2",
                params![encoded.as_slice(), revision_sql(expected)?],
            )
            .map_err(storage)?;
        if changed == 1 {
            return Ok(());
        }
        Err(self.recipe_conflict(id, expected)?)
    }

    fn mark_accessed(
        &mut self,
        id: RecipeId,
        accessed_at_utc: &str,
    ) -> Result<(), RepositoryError> {
        validate_utc_timestamp(accessed_at_utc)?;
        let encoded = encode_u64(id.get());
        let changed = self
            .connection
            .execute(
                "UPDATE recipes SET accessed_at = ?1 WHERE id = ?2",
                params![accessed_at_utc, encoded.as_slice()],
            )
            .map_err(storage)?;
        if changed == 1 {
            Ok(())
        } else {
            Err(RepositoryError::NotFound {
                entity: "recipe",
                id: id.get(),
            })
        }
    }

    fn delete_preview(&self, id: RecipeId) -> Result<RecipeDeletePreview, RepositoryError> {
        let encoded = encode_u64(id.get());
        let counts: Option<(i64, i64, i64, i64, i64, i64, i64)> = self
            .connection
            .query_row(
                "SELECT \
               (SELECT COUNT(*) FROM instruction_steps WHERE recipe_id = recipes.id), \
               (SELECT COUNT(*) FROM ingredient_entries WHERE recipe_id = recipes.id), \
               (SELECT COUNT(*) FROM ingredient_groups WHERE recipe_id = recipes.id), \
               (SELECT COUNT(*) FROM recipe_categories WHERE recipe_id = recipes.id), \
               (SELECT COUNT(*) FROM recipe_authors WHERE recipe_id = recipes.id), \
               (SELECT COUNT(*) FROM ratings WHERE recipe_id = recipes.id), \
               (SELECT COUNT(*) FROM recipe_attachments WHERE recipe_id = recipes.id) \
             FROM recipes WHERE id = ?1",
                [encoded.as_slice()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                },
            )
            .optional()
            .map_err(storage)?;
        let Some((steps, entries, groups, categories, authors, ratings, attachments)) = counts
        else {
            return Err(RepositoryError::NotFound {
                entity: "recipe",
                id: id.get(),
            });
        };
        let count = |value: i64| {
            u64::try_from(value).map_err(|_| invalid("negative recipe dependency count"))
        };
        Ok(RecipeDeletePreview {
            instruction_steps: count(steps)?,
            ingredient_entries: count(entries)?,
            ingredient_groups: count(groups)?,
            categories: count(categories)?,
            authors: count(authors)?,
            ratings: count(ratings)?,
            attachments: count(attachments)?,
        })
    }

    fn copy_shared_associations(
        &mut self,
        source: RecipeId,
        target: RecipeId,
    ) -> Result<(), RepositoryError> {
        let source_id = encode_u64(source.get());
        let target_id = encode_u64(target.get());
        let exists: bool = self
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM recipes WHERE id = ?1)",
                [source_id.as_slice()],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if !exists {
            return Err(RepositoryError::NotFound {
                entity: "recipe",
                id: source.get(),
            });
        }
        self.connection.execute(
            "INSERT INTO recipe_categories (recipe_id, category_id) SELECT ?1, category_id FROM recipe_categories WHERE recipe_id = ?2",
            params![target_id.as_slice(), source_id.as_slice()],
        ).map_err(storage)?;
        self.connection.execute(
            "INSERT INTO recipe_authors (recipe_id, author_id, credit_position) SELECT ?1, author_id, credit_position FROM recipe_authors WHERE recipe_id = ?2",
            params![target_id.as_slice(), source_id.as_slice()],
        ).map_err(storage)?;
        self.connection.execute(
            "INSERT INTO recipe_attachments (recipe_id, attachment_sha256, position, role, alt_text) SELECT ?1, attachment_sha256, position, role, alt_text FROM recipe_attachments WHERE recipe_id = ?2",
            params![target_id.as_slice(), source_id.as_slice()],
        ).map_err(storage)?;
        Ok(())
    }

    fn replace_categories(
        &mut self,
        recipe: RecipeId,
        categories: &[CategoryId],
    ) -> Result<(), RepositoryError> {
        let recipe_bytes = encode_u64(recipe.get());
        let exists: bool = self
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM recipes WHERE id = ?1)",
                [recipe_bytes.as_slice()],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if !exists {
            return Err(RepositoryError::NotFound {
                entity: "recipe",
                id: recipe.get(),
            });
        }
        if categories.iter().copied().collect::<HashSet<_>>().len() != categories.len() {
            return Err(RepositoryError::InvalidValue(
                "duplicate recipe category association",
            ));
        }
        self.connection
            .execute(
                "DELETE FROM recipe_categories WHERE recipe_id = ?1",
                [recipe_bytes.as_slice()],
            )
            .map_err(storage)?;
        for category in categories {
            let category_bytes = encode_u64(category.get());
            self.connection
                .execute(
                    "INSERT INTO recipe_categories (recipe_id, category_id) VALUES (?1, ?2)",
                    params![recipe_bytes.as_slice(), category_bytes.as_slice()],
                )
                .map_err(storage)?;
        }
        Ok(())
    }

    fn replace_authors(
        &mut self,
        recipe: RecipeId,
        authors: &[AuthorId],
    ) -> Result<(), RepositoryError> {
        let recipe_bytes = encode_u64(recipe.get());
        let exists: bool = self
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM recipes WHERE id = ?1)",
                [recipe_bytes.as_slice()],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if !exists {
            return Err(RepositoryError::NotFound {
                entity: "recipe",
                id: recipe.get(),
            });
        }
        if authors.iter().copied().collect::<HashSet<_>>().len() != authors.len() {
            return Err(RepositoryError::InvalidValue(
                "duplicate recipe author association",
            ));
        }
        self.connection
            .execute(
                "DELETE FROM recipe_authors WHERE recipe_id = ?1",
                [recipe_bytes.as_slice()],
            )
            .map_err(storage)?;
        for (index, author) in authors.iter().enumerate() {
            let position = u32::try_from(index)
                .map_err(|_| RepositoryError::InvalidValue("too many recipe authors"))?;
            let author_bytes = encode_u64(author.get());
            self.connection.execute(
                "INSERT INTO recipe_authors (recipe_id, author_id, credit_position) VALUES (?1, ?2, ?3)",
                params![recipe_bytes.as_slice(), author_bytes.as_slice(), i64::from(position)],
            ).map_err(storage)?;
        }
        Ok(())
    }

    fn allocate_recipe_id(&mut self) -> Result<RecipeId, RepositoryError> {
        RecipeId::try_from_u64(allocated_u64(self.connection, "recipe", "recipes")?)
            .map_err(|_| RepositoryError::InvalidValue("allocated a zero recipe ID"))
    }

    fn allocate_instruction_step_id(&mut self) -> Result<InstructionStepId, RepositoryError> {
        InstructionStepId::try_from_u64(allocated_u64(
            self.connection,
            "instruction_step",
            "instruction_steps",
        )?)
        .map_err(|_| RepositoryError::InvalidValue("allocated a zero instruction-step ID"))
    }

    fn allocate_ingredient_group_id(&mut self) -> Result<IngredientGroupId, RepositoryError> {
        IngredientGroupId::try_from_u64(allocated_u64(
            self.connection,
            "ingredient_group",
            "ingredient_groups",
        )?)
        .map_err(|_| RepositoryError::InvalidValue("allocated a zero ingredient-group ID"))
    }

    fn allocate_ingredient_entry_id(&mut self) -> Result<IngredientEntryId, RepositoryError> {
        IngredientEntryId::try_from_u64(allocated_u64(
            self.connection,
            "ingredient_entry",
            "ingredient_entries",
        )?)
        .map_err(|_| RepositoryError::InvalidValue("allocated a zero ingredient-entry ID"))
    }
}

impl SqliteRecipeRepository<'_> {
    fn recipe_conflict(
        &self,
        id: RecipeId,
        expected: Revision,
    ) -> Result<RepositoryError, RepositoryError> {
        let encoded = encode_u64(id.get());
        let actual: Option<i64> = self
            .connection
            .query_row(
                "SELECT revision FROM recipes WHERE id = ?1",
                [encoded.as_slice()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage)?;
        Ok(RepositoryError::Conflict {
            expected,
            actual: actual.map(revision_value).transpose()?,
        })
    }
}

struct SqliteRatingRepository<'a> {
    connection: &'a Connection,
}

impl RatingRepository for SqliteRatingRepository<'_> {
    fn criteria(&self) -> Result<Vec<RatingCriterion>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare("SELECT id, name FROM rating_criteria ORDER BY name COLLATE NOCASE, id")
            .map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(storage)?;
        let mut result = Vec::new();
        for row in rows {
            let (id, name) = row.map_err(storage)?;
            let id = rating_criterion_id(&id)?;
            result.push(
                RatingCriterion::new(id, name)
                    .map_err(|_| invalid("stored rating criterion name is empty"))?,
            );
        }
        Ok(result)
    }

    fn insert_criterion(&mut self, criterion: &RatingCriterion) -> Result<(), RepositoryError> {
        let id = encode_u64(criterion.id().get());
        self.connection
            .execute(
                "INSERT INTO rating_criteria(id, name) VALUES (?1, ?2)",
                params![id.as_slice(), criterion.name()],
            )
            .map_err(storage)?;
        Ok(())
    }

    fn ratings_for_recipe(&self, recipe: RecipeId) -> Result<Vec<RatingRecord>, RepositoryError> {
        let recipe_bytes = encode_u64(recipe.get());
        let mut statement = self
            .connection
            .prepare("SELECT id FROM ratings WHERE recipe_id = ?1 ORDER BY created_at, id")
            .map_err(storage)?;
        let rows = statement
            .query_map([recipe_bytes.as_slice()], |row| row.get::<_, Vec<u8>>(0))
            .map_err(storage)?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(rating_id(&row.map_err(storage)?)?);
        }
        ids.into_iter()
            .map(|id| {
                self.find_rating(recipe, id)?
                    .ok_or(RepositoryError::NotFound {
                        entity: "rating",
                        id: id.get(),
                    })
            })
            .collect()
    }

    fn find_rating(
        &self,
        recipe: RecipeId,
        id: RatingId,
    ) -> Result<Option<RatingRecord>, RepositoryError> {
        let id_bytes = encode_u64(id.get());
        let recipe_bytes = encode_u64(recipe.get());
        let header: Option<(Option<String>, Option<String>, String, String, i64)> = self.connection
            .query_row(
                "SELECT rater_label, comment, created_at, updated_at, revision FROM ratings WHERE id = ?1 AND recipe_id = ?2",
                params![id_bytes.as_slice(), recipe_bytes.as_slice()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
            ).optional().map_err(storage)?;
        let Some((rater, comment, created_at, updated_at, revision)) = header else {
            return Ok(None);
        };

        let mut statement = self.connection.prepare(
            "SELECT criterion_id, score FROM rating_scores WHERE rating_id = ?1 ORDER BY criterion_id"
        ).map_err(storage)?;
        let rows = statement
            .query_map([id_bytes.as_slice()], |row| {
                Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(storage)?;
        let mut scores = Vec::new();
        for row in rows {
            let (criterion, score) = row.map_err(storage)?;
            let score =
                i64::try_from(score).map_err(|_| invalid("stored rating score is invalid"))?;
            let score_decimal = Decimal::new(i128::from(score), 0)
                .map_err(|_| invalid("stored rating score is invalid"))?;
            scores.push(RatingScore::new(
                rating_criterion_id(&criterion)?,
                score_decimal,
            ));
        }
        let value = Rating::new(id, recipe, rater, comment, scores)
            .map_err(|_| invalid("stored rating violates rating invariants"))?;
        Ok(Some(RatingRecord::new(
            Versioned::new(value, revision_value(revision)?),
            created_at,
            updated_at,
        )))
    }

    fn insert_rating(
        &mut self,
        rating: &Rating,
        created_at_utc: &str,
    ) -> Result<Revision, RepositoryError> {
        validate_utc_timestamp(created_at_utc)?;
        let id = encode_u64(rating.id().get());
        let recipe = encode_u64(rating.recipe_id().get());
        self.connection.execute(
            "INSERT INTO ratings(id, recipe_id, rater_label, comment, created_at, updated_at, revision) VALUES (?1, ?2, ?3, ?4, ?5, ?5, 1)",
            params![id.as_slice(), recipe.as_slice(), rating.rater_label(), rating.comment(), created_at_utc],
        ).map_err(storage)?;
        for score in rating.scores() {
            let criterion = encode_u64(score.criterion_id().get());
            let score_value = score.value();
            if score_value.scale() != 0 || !(1..=5).contains(&score_value.coefficient()) {
                return Err(invalid("rating score must be an integer from 1 to 5"));
            }
            let score_integer = i64::try_from(score_value.coefficient())
                .map_err(|_| invalid("rating score exceeds SQLite INTEGER range"))?;
            self.connection
                .execute(
                    "INSERT INTO rating_scores(rating_id, criterion_id, score) VALUES (?1, ?2, ?3)",
                    params![id.as_slice(), criterion.as_slice(), score_integer],
                )
                .map_err(storage)?;
        }
        Ok(Revision::INITIAL)
    }

    fn update_rating(
        &mut self,
        rating: &Rating,
        expected: Revision,
        updated_at_utc: &str,
    ) -> Result<Revision, RepositoryError> {
        validate_utc_timestamp(updated_at_utc)?;
        let id = encode_u64(rating.id().get());
        let recipe = encode_u64(rating.recipe_id().get());
        let changed = self.connection.execute(
            "UPDATE ratings SET rater_label = ?1, comment = ?2, updated_at = ?3, revision = revision + 1 WHERE id = ?4 AND recipe_id = ?5 AND revision = ?6",
            params![rating.rater_label(), rating.comment(), updated_at_utc, id.as_slice(), recipe.as_slice(), revision_sql(expected)?],
        ).map_err(storage)?;
        if changed != 1 {
            let actual: Option<i64> = self
                .connection
                .query_row(
                    "SELECT revision FROM ratings WHERE id = ?1 AND recipe_id = ?2",
                    params![id.as_slice(), recipe.as_slice()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(storage)?;
            return match actual {
                None => Err(RepositoryError::NotFound {
                    entity: "rating",
                    id: rating.id().get(),
                }),
                Some(value) => Err(RepositoryError::Conflict {
                    expected,
                    actual: Some(revision_value(value)?),
                }),
            };
        }
        self.connection
            .execute(
                "DELETE FROM rating_scores WHERE rating_id = ?1",
                [id.as_slice()],
            )
            .map_err(storage)?;
        for score in rating.scores() {
            let criterion = encode_u64(score.criterion_id().get());
            let value = score.value();
            if value.scale() != 0 || !(1..=5).contains(&value.coefficient()) {
                return Err(invalid("rating score must be an integer from 1 to 5"));
            }
            let score_integer = i64::try_from(value.coefficient())
                .map_err(|_| invalid("rating score exceeds SQLite INTEGER range"))?;
            self.connection
                .execute(
                    "INSERT INTO rating_scores(rating_id, criterion_id, score) VALUES (?1, ?2, ?3)",
                    params![id.as_slice(), criterion.as_slice(), score_integer],
                )
                .map_err(storage)?;
        }
        next_revision(expected)
    }

    fn delete_rating(
        &mut self,
        recipe: RecipeId,
        id: RatingId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        let id_bytes = encode_u64(id.get());
        let recipe_bytes = encode_u64(recipe.get());
        let changed = self
            .connection
            .execute(
                "DELETE FROM ratings WHERE id = ?1 AND recipe_id = ?2 AND revision = ?3",
                params![
                    id_bytes.as_slice(),
                    recipe_bytes.as_slice(),
                    revision_sql(expected)?
                ],
            )
            .map_err(storage)?;
        if changed == 1 {
            return Ok(());
        }
        let actual: Option<i64> = self
            .connection
            .query_row(
                "SELECT revision FROM ratings WHERE id = ?1 AND recipe_id = ?2",
                params![id_bytes.as_slice(), recipe_bytes.as_slice()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage)?;
        match actual {
            None => Err(RepositoryError::NotFound {
                entity: "rating",
                id: id.get(),
            }),
            Some(value) => Err(RepositoryError::Conflict {
                expected,
                actual: Some(revision_value(value)?),
            }),
        }
    }

    fn allocate_rating_id(&mut self) -> Result<RatingId, RepositoryError> {
        RatingId::try_from_u64(allocated_u64(self.connection, "rating", "ratings")?)
            .map_err(|_| invalid("allocated a zero rating ID"))
    }

    fn allocate_criterion_id(&mut self) -> Result<RatingCriterionId, RepositoryError> {
        RatingCriterionId::try_from_u64(allocated_u64(
            self.connection,
            "rating_criterion",
            "rating_criteria",
        )?)
        .map_err(|_| invalid("allocated a zero rating criterion ID"))
    }
}

struct SqliteCatalogueRepository<'a> {
    connection: &'a Connection,
}

impl CatalogueRepository for SqliteCatalogueRepository<'_> {
    fn find_ingredient(
        &self,
        id: IngredientCatalogueItemId,
    ) -> Result<Option<Versioned<IngredientCatalogueItem>>, RepositoryError> {
        load_ingredient(self.connection, id)
    }

    fn search_ingredients(
        &self,
        query: &CatalogueQuery,
    ) -> Result<Vec<Versioned<IngredientCatalogueItem>>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT id FROM ingredient_catalogue_items \
             WHERE (?1 IS NULL OR instr(lower(canonical_name), lower(?1)) > 0) \
             ORDER BY canonical_name COLLATE NOCASE, id LIMIT ?2 OFFSET ?3",
            )
            .map_err(storage)?;
        let ids = statement
            .query_map(
                params![
                    query.name_contains(),
                    i64::from(query.limit().clamp(1, 500)),
                    i64::from(query.offset())
                ],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .map_err(storage)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(storage)?;
        ids.iter()
            .map(|encoded| {
                let id = ingredient_id(encoded)?;
                load_ingredient(self.connection, id)?.ok_or(RepositoryError::NotFound {
                    entity: "ingredient catalogue item",
                    id: id.get(),
                })
            })
            .collect()
    }

    fn insert_ingredient(
        &mut self,
        item: &IngredientCatalogueItem,
    ) -> Result<Revision, RepositoryError> {
        let id = encode_u64(item.id().get());
        self.connection
            .execute(
                "INSERT INTO ingredient_catalogue_items (id, canonical_name, revision) VALUES (?1, ?2, 1)",
                params![id.as_slice(), item.canonical_name()],
            )
            .map_err(storage)?;
        replace_aliases(self.connection, item)?;
        Ok(Revision::INITIAL)
    }

    fn update_ingredient(
        &mut self,
        item: &IngredientCatalogueItem,
        expected: Revision,
    ) -> Result<Revision, RepositoryError> {
        let id = encode_u64(item.id().get());
        let next = next_revision(expected)?;
        let changed = self
            .connection
            .execute(
                "UPDATE ingredient_catalogue_items SET canonical_name = ?1, revision = revision + 1 \
                 WHERE id = ?2 AND revision = ?3",
                params![item.canonical_name(), id.as_slice(), revision_sql(expected)?],
            )
            .map_err(storage)?;
        if changed != 1 {
            let actual: Option<i64> = self
                .connection
                .query_row(
                    "SELECT revision FROM ingredient_catalogue_items WHERE id = ?1",
                    [id.as_slice()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(storage)?;
            return Err(RepositoryError::Conflict {
                expected,
                actual: actual.map(revision_value).transpose()?,
            });
        }
        replace_aliases(self.connection, item)?;
        Ok(next)
    }

    fn delete_ingredient(
        &mut self,
        id: IngredientCatalogueItemId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let dependents: i64 = self.connection.query_row(
            "SELECT (SELECT COUNT(*) FROM ingredient_entries WHERE catalogue_item_id = ?1) + \
             (SELECT COUNT(*) FROM recipe_ingredient_alternatives WHERE catalogue_item_id = ?1) + \
             (SELECT COUNT(*) FROM catalogue_substitutions WHERE ingredient_id = ?1 OR substitute_id = ?1) + \
             (SELECT COUNT(*) FROM ingredient_weight_conversions WHERE catalogue_item_id = ?1) + \
             (SELECT COUNT(*) FROM ingredient_property_values WHERE catalogue_item_id = ?1)",
            [encoded.as_slice()], |row| row.get(0),
        ).map_err(storage)?;
        if dependents != 0 {
            return Err(RepositoryError::Referenced {
                entity: "ingredient catalogue item",
                dependents: dependents as u64,
            });
        }
        let changed = self
            .connection
            .execute(
                "DELETE FROM ingredient_catalogue_items WHERE id = ?1 AND revision = ?2",
                params![encoded.as_slice(), revision_sql(expected)?],
            )
            .map_err(storage)?;
        if changed == 1 {
            return Ok(());
        }
        let actual: Option<i64> = self
            .connection
            .query_row(
                "SELECT revision FROM ingredient_catalogue_items WHERE id = ?1",
                [encoded.as_slice()],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage)?;
        Err(RepositoryError::Conflict {
            expected,
            actual: actual.map(revision_value).transpose()?,
        })
    }

    fn find_unit(&self, id: UnitId) -> Result<Option<Versioned<Unit>>, RepositoryError> {
        load_unit_versioned(self.connection, id)
    }

    fn insert_unit(&mut self, unit: &Unit) -> Result<Revision, RepositoryError> {
        let id = encode_u64(unit.id().get());
        self.connection.execute(
            "INSERT INTO units (id, canonical_name, symbol, dimension, revision) VALUES (?1, ?2, ?3, ?4, 1)",
            params![id.as_slice(), unit.name(), unit.symbol(), dimension_sql(unit.dimension())],
        ).map_err(storage)?;
        // Aliases are rewritten only inside this Unit of Work transaction. A failure
        // therefore restores the prior unit row and its complete alias set.
        write_unit_aliases(self.connection, unit.id(), unit.aliases())?;
        Ok(Revision::INITIAL)
    }

    fn update_unit(
        &mut self,
        unit: &Unit,
        expected: Revision,
    ) -> Result<Revision, RepositoryError> {
        let id = encode_u64(unit.id().get());
        let next = next_revision(expected)?;
        let _current = load_unit(self.connection, unit.id())?.ok_or(RepositoryError::NotFound {
            entity: "unit",
            id: unit.id().get(),
        })?;
        validate_unit_aliases(unit, unit.aliases())?;
        self.connection
            .execute(
                "DELETE FROM unit_aliases WHERE unit_id = ?1",
                [id.as_slice()],
            )
            .map_err(storage)?;
        let changed = self.connection.execute(
            "UPDATE units SET canonical_name = ?1, symbol = ?2, dimension = ?3, revision = revision + 1 \
             WHERE id = ?4 AND revision = ?5",
            params![unit.name(), unit.symbol(), dimension_sql(unit.dimension()), id.as_slice(), revision_sql(expected)?],
        ).map_err(storage)?;
        if changed != 1 {
            let actual: Option<i64> = self
                .connection
                .query_row(
                    "SELECT revision FROM units WHERE id = ?1",
                    [id.as_slice()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(storage)?;
            return Err(RepositoryError::Conflict {
                expected,
                actual: actual.map(revision_value).transpose()?,
            });
        }
        write_unit_aliases(self.connection, unit.id(), unit.aliases())?;
        Ok(next)
    }

    fn units(&self) -> Result<Vec<Versioned<Unit>>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare("SELECT id FROM units ORDER BY canonical_name COLLATE NOCASE, id")
            .map_err(storage)?;
        let ids = statement
            .query_map([], |row| row.get::<_, Vec<u8>>(0))
            .map_err(storage)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(storage)?;
        ids.iter()
            .map(|bytes| {
                let id = unit_id(bytes)?;
                load_unit_versioned(self.connection, id)?.ok_or(RepositoryError::NotFound {
                    entity: "unit",
                    id: id.get(),
                })
            })
            .collect()
    }

    fn unit_aliases(&self, id: UnitId) -> Result<Vec<String>, RepositoryError> {
        if load_unit(self.connection, id)?.is_none() {
            return Err(RepositoryError::NotFound {
                entity: "unit",
                id: id.get(),
            });
        }
        load_unit_aliases(self.connection, id)
    }

    fn replace_unit_aliases(
        &mut self,
        id: UnitId,
        aliases: &[String],
        expected: Revision,
    ) -> Result<Revision, RepositoryError> {
        let unit = load_unit(self.connection, id)?.ok_or(RepositoryError::NotFound {
            entity: "unit",
            id: id.get(),
        })?;
        validate_unit_aliases(&unit, aliases)?;
        let next = next_revision(expected)?;
        let encoded = encode_u64(id.get());
        let changed = self
            .connection
            .execute(
                "UPDATE units SET revision = revision + 1 WHERE id = ?1 AND revision = ?2",
                params![encoded.as_slice(), revision_sql(expected)?],
            )
            .map_err(storage)?;
        if changed != 1 {
            let actual: Option<i64> = self
                .connection
                .query_row(
                    "SELECT revision FROM units WHERE id = ?1",
                    [encoded.as_slice()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(storage)?;
            return Err(RepositoryError::Conflict {
                expected,
                actual: actual.map(revision_value).transpose()?,
            });
        }
        write_unit_aliases(self.connection, id, aliases)?;
        Ok(next)
    }

    fn delete_unit(&mut self, id: UnitId, expected: Revision) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let dependents: i64 = self.connection.query_row(
            "SELECT (SELECT COUNT(*) FROM recipes WHERE yield_unit_id = ?1) + \
             (SELECT COUNT(*) FROM ingredient_entries WHERE unit_id = ?1) + \
             (SELECT COUNT(*) FROM unit_conversions WHERE source_unit_id = ?1 OR target_unit_id = ?1) + \
             (SELECT COUNT(*) FROM ingredient_weight_conversions WHERE source_unit_id = ?1 OR target_unit_id = ?1) + \
             (SELECT COUNT(*) FROM ingredient_property_values WHERE unit_id = ?1 OR basis_unit_id = ?1)",
            [encoded.as_slice()], |row| row.get(0),
        ).map_err(storage)?;
        if dependents != 0 {
            return Err(RepositoryError::Referenced {
                entity: "unit",
                dependents: dependents as u64,
            });
        }
        delete_revisioned(self.connection, "units", "unit", encoded, expected)
    }

    fn categories(&self) -> Result<Vec<Versioned<Category>>, RepositoryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, parent_id, name, revision FROM categories ORDER BY name COLLATE NOCASE, id",
        ).map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, Option<Vec<u8>>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(storage)?;
        let mut values = Vec::new();
        for row in rows {
            let (id_bytes, parent_bytes, name, revision) = row.map_err(storage)?;
            let id = category_id(&id_bytes)?;
            let parent = parent_bytes.as_deref().map(category_id).transpose()?;
            let value = Category::new(id, name, parent)
                .map_err(|error| invalid(format!("stored category is invalid: {error:?}")))?;
            values.push(Versioned::new(value, revision_value(revision)?));
        }
        let plain = values
            .iter()
            .map(|item| item.value().clone())
            .collect::<Vec<_>>();
        krecipes_domain::catalogue::validate_category_hierarchy(&plain)
            .map_err(|error| invalid(format!("stored category hierarchy is invalid: {error:?}")))?;
        Ok(values)
    }

    fn save_category(
        &mut self,
        value: &Category,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        let mut hierarchy = self
            .categories()?
            .into_iter()
            .map(Versioned::into_value)
            .filter(|item| item.id() != value.id())
            .collect::<Vec<_>>();
        hierarchy.push(value.clone());
        krecipes_domain::catalogue::validate_category_hierarchy(&hierarchy)
            .map_err(|error| invalid(format!("category hierarchy is invalid: {error:?}")))?;
        let id = encode_u64(value.id().get());
        let parent = value.parent_id().map(|parent| encode_u64(parent.get()));
        match expected {
            None => {
                self.connection.execute(
                    "INSERT INTO categories (id, parent_id, name, revision) VALUES (?1, ?2, ?3, 1)",
                    params![id.as_slice(), parent.as_ref().map(|bytes| &bytes[..]), value.name()],
                ).map_err(storage)?;
                Ok(Revision::INITIAL)
            }
            Some(expected) => {
                let next = next_revision(expected)?;
                let changed = self
                    .connection
                    .execute(
                        "UPDATE categories SET parent_id = ?1, name = ?2, revision = revision + 1 \
                     WHERE id = ?3 AND revision = ?4",
                        params![
                            parent.as_ref().map(|bytes| &bytes[..]),
                            value.name(),
                            id.as_slice(),
                            revision_sql(expected)?
                        ],
                    )
                    .map_err(storage)?;
                if changed != 1 {
                    let actual: Option<i64> = self
                        .connection
                        .query_row(
                            "SELECT revision FROM categories WHERE id = ?1",
                            [id.as_slice()],
                            |row| row.get(0),
                        )
                        .optional()
                        .map_err(storage)?;
                    return Err(RepositoryError::Conflict {
                        expected,
                        actual: actual.map(revision_value).transpose()?,
                    });
                }
                Ok(next)
            }
        }
    }

    fn delete_category(
        &mut self,
        id: CategoryId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let dependents: i64 = self
            .connection
            .query_row(
                "SELECT (SELECT COUNT(*) FROM categories WHERE parent_id = ?1) + \
             (SELECT COUNT(*) FROM recipe_categories WHERE category_id = ?1)",
                [encoded.as_slice()],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if dependents != 0 {
            return Err(RepositoryError::Referenced {
                entity: "category",
                dependents: dependents as u64,
            });
        }
        delete_revisioned(self.connection, "categories", "category", encoded, expected)
    }

    fn authors(&self) -> Result<Vec<Versioned<Author>>, RepositoryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, display_name, revision FROM authors ORDER BY display_name COLLATE NOCASE, id",
        ).map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (id, name, revision) = row.map_err(storage)?;
            let id = author_id(&id)?;
            let value = Author::new(id, name)
                .map_err(|error| invalid(format!("stored author is invalid: {error:?}")))?;
            Ok(Versioned::new(value, revision_value(revision)?))
        })
        .collect()
    }

    fn save_author(
        &mut self,
        value: &Author,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        let id = encode_u64(value.id().get());
        match expected {
            None => {
                self.connection
                    .execute(
                        "INSERT INTO authors (id, display_name, revision) VALUES (?1, ?2, 1)",
                        params![id.as_slice(), value.display_name()],
                    )
                    .map_err(storage)?;
                Ok(Revision::INITIAL)
            }
            Some(expected) => {
                let next = next_revision(expected)?;
                let changed = self.connection.execute(
                    "UPDATE authors SET display_name = ?1, revision = revision + 1 WHERE id = ?2 AND revision = ?3",
                    params![value.display_name(), id.as_slice(), revision_sql(expected)?],
                ).map_err(storage)?;
                if changed != 1 {
                    let actual: Option<i64> = self
                        .connection
                        .query_row(
                            "SELECT revision FROM authors WHERE id = ?1",
                            [id.as_slice()],
                            |row| row.get(0),
                        )
                        .optional()
                        .map_err(storage)?;
                    return Err(RepositoryError::Conflict {
                        expected,
                        actual: actual.map(revision_value).transpose()?,
                    });
                }
                Ok(next)
            }
        }
    }

    fn delete_author(&mut self, id: AuthorId, expected: Revision) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let dependents: i64 = self
            .connection
            .query_row(
                "SELECT COUNT(*) FROM recipe_authors WHERE author_id = ?1",
                [encoded.as_slice()],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if dependents != 0 {
            return Err(RepositoryError::Referenced {
                entity: "author",
                dependents: dependents as u64,
            });
        }
        delete_revisioned(self.connection, "authors", "author", encoded, expected)
    }

    fn preparation_methods_versioned(
        &self,
    ) -> Result<Vec<Versioned<PreparationMethod>>, RepositoryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, revision FROM preparation_methods ORDER BY name COLLATE NOCASE, id",
        ).map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (id, name, revision) = row.map_err(storage)?;
            let id = preparation_id(&id)?;
            let value = PreparationMethod::new(id, name).map_err(|error| {
                invalid(format!("stored preparation method is invalid: {error:?}"))
            })?;
            Ok(Versioned::new(value, revision_value(revision)?))
        })
        .collect()
    }

    fn save_preparation_method(
        &mut self,
        value: &PreparationMethod,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        let id = encode_u64(value.id().get());
        match expected {
            None => {
                self.connection
                    .execute(
                        "INSERT INTO preparation_methods (id, name, revision) VALUES (?1, ?2, 1)",
                        params![id.as_slice(), value.name()],
                    )
                    .map_err(storage)?;
                Ok(Revision::INITIAL)
            }
            Some(expected) => {
                let next = next_revision(expected)?;
                let changed = self.connection.execute(
                    "UPDATE preparation_methods SET name = ?1, revision = revision + 1 WHERE id = ?2 AND revision = ?3",
                    params![value.name(), id.as_slice(), revision_sql(expected)?],
                ).map_err(storage)?;
                if changed != 1 {
                    let actual: Option<i64> = self
                        .connection
                        .query_row(
                            "SELECT revision FROM preparation_methods WHERE id = ?1",
                            [id.as_slice()],
                            |row| row.get(0),
                        )
                        .optional()
                        .map_err(storage)?;
                    return Err(RepositoryError::Conflict {
                        expected,
                        actual: actual.map(revision_value).transpose()?,
                    });
                }
                Ok(next)
            }
        }
    }

    fn delete_preparation_method(
        &mut self,
        id: PreparationMethodId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let dependents: i64 = self.connection.query_row(
            "SELECT (SELECT COUNT(*) FROM ingredient_entry_preparations WHERE preparation_method_id = ?1) + \
             (SELECT COUNT(*) FROM ingredient_weight_conversions WHERE preparation_method_id = ?1)",
            [encoded.as_slice()], |row| row.get(0),
        ).map_err(storage)?;
        if dependents != 0 {
            return Err(RepositoryError::Referenced {
                entity: "preparation method",
                dependents: dependents as u64,
            });
        }
        delete_revisioned(
            self.connection,
            "preparation_methods",
            "preparation method",
            encoded,
            expected,
        )
    }

    fn yield_types(&self) -> Result<Vec<Versioned<YieldType>>, RepositoryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, requires_unit, revision FROM yield_types ORDER BY name COLLATE NOCASE, id",
        ).map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (id, name, requires_unit, revision) = row.map_err(storage)?;
            let id = parse_yield_type_id(&id)?;
            let value = YieldType::new(id, name, requires_unit != 0)
                .map_err(|error| invalid(format!("stored yield type is invalid: {error:?}")))?;
            Ok(Versioned::new(value, revision_value(revision)?))
        })
        .collect()
    }

    fn save_yield_type(
        &mut self,
        value: &YieldType,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        let id = encode_u64(value.id().get());
        match expected {
            None => {
                self.connection.execute(
                    "INSERT INTO yield_types (id, name, requires_unit, revision) VALUES (?1, ?2, ?3, 1)",
                    params![id.as_slice(), value.name(), if value.unit_required() { 1_i64 } else { 0_i64 }],
                ).map_err(storage)?;
                Ok(Revision::INITIAL)
            }
            Some(expected) => {
                let next = next_revision(expected)?;
                let changed = self.connection.execute(
                    "UPDATE yield_types SET name = ?1, requires_unit = ?2, revision = revision + 1 WHERE id = ?3 AND revision = ?4",
                    params![value.name(), if value.unit_required() { 1_i64 } else { 0_i64 }, id.as_slice(), revision_sql(expected)?],
                ).map_err(storage)?;
                if changed != 1 {
                    let actual: Option<i64> = self
                        .connection
                        .query_row(
                            "SELECT revision FROM yield_types WHERE id = ?1",
                            [id.as_slice()],
                            |row| row.get(0),
                        )
                        .optional()
                        .map_err(storage)?;
                    return Err(RepositoryError::Conflict {
                        expected,
                        actual: actual.map(revision_value).transpose()?,
                    });
                }
                Ok(next)
            }
        }
    }

    fn delete_yield_type(
        &mut self,
        id: YieldTypeId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let dependents: i64 = self
            .connection
            .query_row(
                "SELECT COUNT(*) FROM recipes WHERE yield_type_id = ?1",
                [encoded.as_slice()],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if dependents != 0 {
            return Err(RepositoryError::Referenced {
                entity: "yield type",
                dependents: dependents as u64,
            });
        }
        delete_revisioned(
            self.connection,
            "yield_types",
            "yield type",
            encoded,
            expected,
        )
    }

    fn ingredient_properties(&self) -> Result<Vec<Versioned<IngredientProperty>>, RepositoryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, semantic_kind, dimension, measurement_basis, revision FROM ingredient_properties ORDER BY name COLLATE NOCASE, id",
        ).map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (id, name, semantic, dimension, basis, revision) = row.map_err(storage)?;
            let id = property_id(&id)?;
            let kind = if dimension == "dimensionless" {
                PropertyKind::Scalar
            } else {
                PropertyKind::Measured(dimension_value(&dimension)?)
            };
            let value = IngredientProperty::new_with_metadata(
                id,
                name,
                kind,
                property_semantic_value(&semantic)?,
                property_basis_value(&basis)?,
            )
            .map_err(|error| {
                invalid(format!("stored ingredient property is invalid: {error:?}"))
            })?;
            Ok(Versioned::new(value, revision_value(revision)?))
        })
        .collect()
    }

    fn save_ingredient_property(
        &mut self,
        value: &IngredientProperty,
        expected: Option<Revision>,
    ) -> Result<Revision, RepositoryError> {
        let id = encode_u64(value.id().get());
        let (dimension, semantic, basis) = property_columns(value);
        match expected {
            None => {
                self.connection.execute(
                    "INSERT INTO ingredient_properties (id, name, semantic_kind, dimension, measurement_basis, revision) VALUES (?1, ?2, ?3, ?4, ?5, 1)",
                    params![id.as_slice(), value.name(), semantic, dimension, basis],
                ).map_err(storage)?;
                Ok(Revision::INITIAL)
            }
            Some(expected) => {
                let next = next_revision(expected)?;
                let changed = self.connection.execute(
                    "UPDATE ingredient_properties SET name = ?1, semantic_kind = ?2, dimension = ?3, measurement_basis = ?4, \
                     revision = revision + 1 WHERE id = ?5 AND revision = ?6",
                    params![value.name(), semantic, dimension, basis, id.as_slice(), revision_sql(expected)?],
                ).map_err(storage)?;
                if changed != 1 {
                    let actual: Option<i64> = self
                        .connection
                        .query_row(
                            "SELECT revision FROM ingredient_properties WHERE id = ?1",
                            [id.as_slice()],
                            |row| row.get(0),
                        )
                        .optional()
                        .map_err(storage)?;
                    return Err(RepositoryError::Conflict {
                        expected,
                        actual: actual.map(revision_value).transpose()?,
                    });
                }
                Ok(next)
            }
        }
    }

    fn delete_ingredient_property(
        &mut self,
        id: IngredientPropertyId,
        expected: Revision,
    ) -> Result<(), RepositoryError> {
        let encoded = encode_u64(id.get());
        let dependents: i64 = self
            .connection
            .query_row(
                "SELECT COUNT(*) FROM ingredient_property_values WHERE property_id = ?1",
                [encoded.as_slice()],
                |row| row.get(0),
            )
            .map_err(storage)?;
        if dependents != 0 {
            return Err(RepositoryError::Referenced {
                entity: "ingredient property",
                dependents: dependents as u64,
            });
        }
        delete_revisioned(
            self.connection,
            "ingredient_properties",
            "ingredient property",
            encoded,
            expected,
        )
    }

    fn unit_conversions_for(&self, id: UnitId) -> Result<Vec<UnitConversion>, RepositoryError> {
        let encoded = encode_u64(id.get());
        let mut statement = self.connection.prepare(
            "SELECT source_unit_id, target_unit_id, factor_numerator, factor_denominator, offset_numerator, offset_denominator \
             FROM unit_conversions WHERE source_unit_id = ?1 OR target_unit_id = ?1 ORDER BY source_unit_id, target_unit_id",
        ).map_err(storage)?;
        let rows = statement
            .query_map([encoded.as_slice()], |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, Vec<u8>>(2)?,
                    row.get::<_, Vec<u8>>(3)?,
                    row.get::<_, Vec<u8>>(4)?,
                    row.get::<_, Vec<u8>>(5)?,
                ))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (source, target, factor_num, factor_den, offset_num, offset_den) =
                row.map_err(storage)?;
            let source = unit_id(&source)?;
            let target = unit_id(&target)?;
            let factor = Rational::non_zero(
                decode_i128(&factor_num).map_err(storage)?,
                decode_i128(&factor_den).map_err(storage)?,
            )
            .map_err(|error| invalid(format!("invalid stored unit factor: {error:?}")))?;
            let offset = Rational::new(
                decode_i128(&offset_num).map_err(storage)?,
                decode_i128(&offset_den).map_err(storage)?,
            )
            .map_err(|error| invalid(format!("invalid stored unit offset: {error:?}")))?;
            UnitConversion::new(source, target, factor, offset)
                .map_err(|error| invalid(format!("invalid stored unit conversion: {error:?}")))
        })
        .collect()
    }

    fn ingredient_weight_conversions(
        &self,
        ingredient_id: IngredientCatalogueItemId,
    ) -> Result<Vec<IngredientWeightConversion>, RepositoryError> {
        let ingredient = encode_u64(ingredient_id.get());
        let mut statement = self.connection.prepare(
            "SELECT source_unit_id, target_unit_id, preparation_method_id, factor_numerator, factor_denominator \
             FROM ingredient_weight_conversions WHERE catalogue_item_id = ?1 \
             ORDER BY source_unit_id, target_unit_id, preparation_method_id",
        ).map_err(storage)?;
        let rows = statement
            .query_map([ingredient.as_slice()], |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, Option<Vec<u8>>>(2)?,
                    row.get::<_, Vec<u8>>(3)?,
                    row.get::<_, Vec<u8>>(4)?,
                ))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (source, target, preparation, numerator, denominator) = row.map_err(storage)?;
            let factor = Rational::non_zero(
                decode_i128(&numerator).map_err(storage)?,
                decode_i128(&denominator).map_err(storage)?,
            )
            .map_err(|error| {
                invalid(format!(
                    "invalid stored ingredient weight factor: {error:?}"
                ))
            })?;
            IngredientWeightConversion::new(
                ingredient_id,
                unit_id(&source)?,
                unit_id(&target)?,
                preparation.as_deref().map(preparation_id).transpose()?,
                factor,
            )
            .map_err(|error| {
                invalid(format!(
                    "invalid stored ingredient weight conversion: {error:?}"
                ))
            })
        })
        .collect()
    }

    fn preparation_methods(&self) -> Result<Vec<PreparationMethod>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare("SELECT id, name FROM preparation_methods ORDER BY name COLLATE NOCASE, id")
            .map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (id, name) = row.map_err(storage)?;
            PreparationMethod::new(preparation_id(&id)?, name).map_err(|error| {
                invalid(format!("stored preparation method is invalid: {error:?}"))
            })
        })
        .collect()
    }

    fn catalogue_substitutions(
        &self,
        ingredient_id: IngredientCatalogueItemId,
    ) -> Result<Vec<CatalogueSubstitution>, RepositoryError> {
        let source = encode_u64(ingredient_id.get());
        let mut statement = self
            .connection
            .prepare(
                "SELECT substitute_id, position FROM catalogue_substitutions \
             WHERE ingredient_id = ?1 ORDER BY position",
            )
            .map_err(storage)?;
        let rows = statement
            .query_map([source.as_slice()], |row| {
                Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(storage)?;
        rows.map(|row| {
            let (target, position) = row.map_err(storage)?;
            CatalogueSubstitution::new(
                ingredient_id,
                ingredient_id_from_bytes(&target)?,
                Position::new(position_value(position)?),
            )
            .map_err(|error| {
                invalid(format!(
                    "stored catalogue substitution is invalid: {error:?}"
                ))
            })
        })
        .collect()
    }

    fn replace_catalogue_substitutions(
        &mut self,
        ingredient_id: IngredientCatalogueItemId,
        substitutions: &[CatalogueSubstitution],
        expected: Revision,
    ) -> Result<Revision, RepositoryError> {
        for substitution in substitutions {
            if substitution.ingredient() != ingredient_id {
                return Err(RepositoryError::InvalidValue(
                    "all catalogue substitutions must belong to the requested source ingredient",
                ));
            }
        }
        krecipes_domain::catalogue::validate_catalogue_substitutions(substitutions).map_err(
            |error| {
                invalid(format!(
                    "catalogue substitutions violate domain invariants: {error:?}"
                ))
            },
        )?;

        let source = encode_u64(ingredient_id.get());
        let next = next_revision(expected)?;
        let changed = self
            .connection
            .execute(
                "UPDATE ingredient_catalogue_items SET revision = revision + 1 \
             WHERE id = ?1 AND revision = ?2",
                params![source.as_slice(), revision_sql(expected)?],
            )
            .map_err(storage)?;
        if changed != 1 {
            let actual: Option<i64> = self
                .connection
                .query_row(
                    "SELECT revision FROM ingredient_catalogue_items WHERE id = ?1",
                    [source.as_slice()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(storage)?;
            return Err(RepositoryError::Conflict {
                expected,
                actual: actual.map(revision_value).transpose()?,
            });
        }

        self.connection
            .execute(
                "DELETE FROM catalogue_substitutions WHERE ingredient_id = ?1",
                [source.as_slice()],
            )
            .map_err(storage)?;
        for substitution in substitutions {
            let target = encode_u64(substitution.substitute().get());
            let exists: bool = self
                .connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM ingredient_catalogue_items WHERE id = ?1)",
                    [target.as_slice()],
                    |row| row.get(0),
                )
                .map_err(storage)?;
            if !exists {
                return Err(RepositoryError::NotFound {
                    entity: "substitution catalogue item",
                    id: substitution.substitute().get(),
                });
            }
            self.connection
                .execute(
                    "INSERT INTO catalogue_substitutions (ingredient_id, substitute_id, position) \
                 VALUES (?1, ?2, ?3)",
                    params![
                        source.as_slice(),
                        target.as_slice(),
                        i64::from(substitution.position().get())
                    ],
                )
                .map_err(storage)?;
        }
        Ok(next)
    }

    fn add_unit_conversion(
        &mut self,
        rule: &UnitConversion,
        expected: Revision,
    ) -> Result<Revision, RepositoryError> {
        if rule.from() == rule.to() {
            return Err(RepositoryError::InvalidValue(
                "unit conversion endpoints must differ",
            ));
        }
        let source = load_unit(self.connection, rule.from())?.ok_or(RepositoryError::NotFound {
            entity: "source unit",
            id: rule.from().get(),
        })?;
        let target = load_unit(self.connection, rule.to())?.ok_or(RepositoryError::NotFound {
            entity: "target unit",
            id: rule.to().get(),
        })?;
        rule.validate_units(&source, &target)
            .map_err(|error| invalid(format!("unit conversion is invalid: {error:?}")))?;
        let next = next_revision(expected)?;

        let source_id = encode_u64(rule.from().get());
        let target_id = encode_u64(rule.to().get());
        let factor_num = rule.factor().numerator().to_be_bytes();
        let factor_den = rule.factor().denominator().to_be_bytes();
        let offset_num = rule.offset().numerator().to_be_bytes();
        let offset_den = rule.offset().denominator().to_be_bytes();
        let changed = self
            .connection
            .execute(
                "UPDATE units SET revision = revision + 1 WHERE id = ?1 AND revision = ?2",
                params![source_id.as_slice(), revision_sql(expected)?],
            )
            .map_err(storage)?;
        if changed != 1 {
            let actual: Option<i64> = self
                .connection
                .query_row(
                    "SELECT revision FROM units WHERE id = ?1",
                    [source_id.as_slice()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(storage)?;
            return Err(RepositoryError::Conflict {
                expected,
                actual: actual.map(revision_value).transpose()?,
            });
        }
        self.connection.execute(
            "INSERT INTO unit_conversions \
             (source_unit_id, target_unit_id, factor_numerator, factor_denominator, offset_numerator, offset_denominator) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                source_id.as_slice(), target_id.as_slice(), factor_num.as_slice(), factor_den.as_slice(),
                offset_num.as_slice(), offset_den.as_slice()
            ],
        ).map_err(storage)?;
        Ok(next)
    }

    fn add_ingredient_weight_conversion(
        &mut self,
        rule: &IngredientWeightConversion,
        expected: Revision,
    ) -> Result<Revision, RepositoryError> {
        let ingredient = load_ingredient(self.connection, rule.ingredient_id())?.ok_or(
            RepositoryError::NotFound {
                entity: "ingredient catalogue item",
                id: rule.ingredient_id().get(),
            },
        )?;
        let source =
            load_unit(self.connection, rule.amount_unit())?.ok_or(RepositoryError::NotFound {
                entity: "source unit",
                id: rule.amount_unit().get(),
            })?;
        let target =
            load_unit(self.connection, rule.weight_unit())?.ok_or(RepositoryError::NotFound {
                entity: "weight unit",
                id: rule.weight_unit().get(),
            })?;
        if rule.amount_unit() == rule.weight_unit() {
            return Err(RepositoryError::InvalidValue(
                "ingredient weight conversion endpoints must differ",
            ));
        }
        let preparations = match rule.preparation_method() {
            Some(id) => vec![load_preparation_method(self.connection, id)?.ok_or(
                RepositoryError::NotFound {
                    entity: "preparation method",
                    id: id.get(),
                },
            )?],
            None => Vec::new(),
        };
        rule.validate_units(&source, &target).map_err(|error| {
            invalid(format!(
                "ingredient weight conversion units are invalid: {error:?}"
            ))
        })?;
        rule.validate_references(std::slice::from_ref(ingredient.value()), &preparations)
            .map_err(|error| {
                invalid(format!(
                    "ingredient weight conversion references are invalid: {error:?}"
                ))
            })?;
        let next = next_revision(expected)?;

        let id = allocate_auxiliary_id(self.connection, "ingredient_weight_conversion")?;
        let ingredient_id = encode_u64(rule.ingredient_id().get());
        let source_id = encode_u64(rule.amount_unit().get());
        let target_id = encode_u64(rule.weight_unit().get());
        let preparation = rule
            .preparation_method()
            .map(|value| encode_u64(value.get()));
        let numerator = rule.factor().numerator().to_be_bytes();
        let denominator = rule.factor().denominator().to_be_bytes();
        let changed = self
            .connection
            .execute(
                "UPDATE ingredient_catalogue_items SET revision = revision + 1 \
             WHERE id = ?1 AND revision = ?2",
                params![ingredient_id.as_slice(), revision_sql(expected)?],
            )
            .map_err(storage)?;
        if changed != 1 {
            let actual: Option<i64> = self
                .connection
                .query_row(
                    "SELECT revision FROM ingredient_catalogue_items WHERE id = ?1",
                    [ingredient_id.as_slice()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(storage)?;
            return Err(RepositoryError::Conflict {
                expected,
                actual: actual.map(revision_value).transpose()?,
            });
        }
        self.connection.execute(
            "INSERT INTO ingredient_weight_conversions \
             (id, catalogue_item_id, source_unit_id, target_unit_id, preparation_method_id, factor_numerator, factor_denominator) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id.as_slice(), ingredient_id.as_slice(), source_id.as_slice(), target_id.as_slice(),
                preparation.as_ref().map(|bytes| &bytes[..]), numerator.as_slice(), denominator.as_slice()
            ],
        ).map_err(storage)?;
        Ok(next)
    }
}

fn load_recipe(
    connection: &Connection,
    id: RecipeId,
) -> Result<Option<Versioned<Recipe>>, RepositoryError> {
    let encoded = encode_u64(id.get());
    let root: Option<RecipeRootRow> = connection
        .query_row(
            "SELECT title, yield_type_id, yield_amount_coefficient, yield_amount_scale, yield_unit_id, prep_time_minutes, revision \
             FROM recipes WHERE id = ?1",
            [encoded.as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?)),
        )
        .optional()
        .map_err(storage)?;
    let Some((
        title,
        yield_type_id,
        yield_coefficient,
        yield_scale,
        yield_unit,
        prep_time,
        revision,
    )) = root
    else {
        return Ok(None);
    };

    if yield_type_id.is_none()
        && (yield_coefficient.is_some() || yield_scale.is_some() || yield_unit.is_some())
    {
        return Err(invalid("recipe yield columns are inconsistent"));
    }
    let yield_value = match (yield_type_id, yield_coefficient, yield_scale) {
        (None, None, None) => None,
        (Some(type_bytes), Some(coefficient), Some(scale)) => {
            let type_id = parse_yield_type_id(&type_bytes)?;
            let (type_name, requires_unit): (String, i64) = connection
                .query_row(
                    "SELECT name, requires_unit FROM yield_types WHERE id = ?1",
                    [type_bytes.as_slice()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .map_err(storage)?;
            let kind = YieldType::new(type_id, type_name, requires_unit != 0)
                .map_err(|error| invalid(format!("stored yield type is invalid: {error:?}")))?;
            let amount = Decimal::new(
                decode_i128(&coefficient).map_err(storage)?,
                u8::try_from(scale).map_err(|_| invalid("invalid stored yield scale"))?,
            )
            .map_err(|error| invalid(format!("stored yield amount is invalid: {error:?}")))?;
            let unit = yield_unit.as_deref().map(unit_id).transpose()?;
            Some(
                Yield::new(amount, &kind, unit)
                    .map_err(|error| invalid(format!("stored yield is invalid: {error:?}")))?,
            )
        }
        _ => return Err(invalid("recipe yield columns are incomplete")),
    };

    let mut steps_statement = connection.prepare(
        "SELECT id, position, instruction FROM instruction_steps WHERE recipe_id = ?1 ORDER BY position",
    ).map_err(storage)?;
    let step_rows = steps_statement
        .query_map([encoded.as_slice()], |row| {
            Ok((
                row.get::<_, Vec<u8>>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(storage)?;
    let mut steps = Vec::new();
    for row in step_rows {
        let (step_id, position, instruction) = row.map_err(storage)?;
        steps.push(
            InstructionStep::new(
                instruction_id(&step_id)?,
                id,
                Position::new(position_value(position)?),
                instruction,
            )
            .map_err(|error| invalid(format!("stored instruction step is invalid: {error:?}")))?,
        );
    }

    let mut groups_statement = connection.prepare(
        "SELECT id, position, name FROM ingredient_groups WHERE recipe_id = ?1 ORDER BY position",
    ).map_err(storage)?;
    let group_rows = groups_statement
        .query_map([encoded.as_slice()], |row| {
            Ok((
                row.get::<_, Vec<u8>>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(storage)?;
    let mut groups = Vec::new();
    for row in group_rows {
        let (group_id, position, name) = row.map_err(storage)?;
        let name = name.ok_or_else(|| invalid("stored ingredient group name is missing"))?;
        groups.push(
            IngredientGroup::new(
                group_id_from_bytes(&group_id)?,
                id,
                Position::new(position_value(position)?),
                name,
            )
            .map_err(|error| invalid(format!("stored ingredient group is invalid: {error:?}")))?,
        );
    }

    let mut entries_statement = connection
        .prepare(
            "SELECT id, position, catalogue_item_id, display_text, quantity_mode, \
         amount_coefficient, amount_scale, lower_coefficient, lower_scale, \
         upper_coefficient, upper_scale, unit_id \
         FROM ingredient_entries WHERE recipe_id = ?1 ORDER BY position",
        )
        .map_err(storage)?;
    let entry_rows = entries_statement
        .query_map([encoded.as_slice()], |row| {
            Ok((
                row.get::<_, Vec<u8>>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<Vec<u8>>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<Vec<u8>>>(5)?,
                row.get::<_, Option<i64>>(6)?,
                row.get::<_, Option<Vec<u8>>>(7)?,
                row.get::<_, Option<i64>>(8)?,
                row.get::<_, Option<Vec<u8>>>(9)?,
                row.get::<_, Option<i64>>(10)?,
                row.get::<_, Option<Vec<u8>>>(11)?,
            ))
        })
        .map_err(storage)?;
    let mut entries = Vec::new();
    for row in entry_rows {
        let (
            entry_bytes,
            position,
            catalogue,
            wording,
            mode,
            amount,
            amount_scale,
            lower,
            lower_scale,
            upper,
            upper_scale,
            unit,
        ) = row.map_err(storage)?;
        let entry_id = ingredient_entry_id(&entry_bytes)?;
        let quantity_unit = unit
            .as_deref()
            .map(unit_id)
            .transpose()?
            .map(QuantityUnit::Specified)
            .unwrap_or(QuantityUnit::Unspecified);
        let amount = match mode.as_str() {
            "unspecified" => IngredientAmount::Unspecified,
            "to_taste" => IngredientAmount::ToTaste,
            "exact" => IngredientAmount::Exact(Quantity::new(
                decimal_columns(amount.as_deref(), amount_scale)?,
                quantity_unit,
            )),
            "range" => {
                let lower = Quantity::new(
                    decimal_columns(lower.as_deref(), lower_scale)?,
                    quantity_unit,
                );
                let upper = Quantity::new(
                    decimal_columns(upper.as_deref(), upper_scale)?,
                    quantity_unit,
                );
                IngredientAmount::Range(QuantityRange::new(lower, upper).map_err(|error| {
                    invalid(format!("stored quantity range is invalid: {error:?}"))
                })?)
            }
            _ => return Err(invalid("unknown stored ingredient quantity mode")),
        };

        let group_bytes: Option<Vec<u8>> = connection.query_row(
            "SELECT group_id FROM ingredient_group_members WHERE recipe_id = ?1 AND ingredient_entry_id = ?2",
            params![encoded.as_slice(), entry_bytes.as_slice()],
            |row| row.get(0),
        ).optional().map_err(storage)?;
        let group = group_bytes
            .as_deref()
            .map(group_id_from_bytes)
            .transpose()?;

        let mut prep_statement = connection
            .prepare(
                "SELECT preparation_method_id, position FROM ingredient_entry_preparations \
             WHERE ingredient_entry_id = ?1 ORDER BY position",
            )
            .map_err(storage)?;
        let prep_rows = prep_statement
            .query_map([entry_bytes.as_slice()], |row| {
                Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(storage)?;
        let mut preparations = Vec::new();
        for prep in prep_rows {
            let (method, prep_position) = prep.map_err(storage)?;
            preparations.push(PreparationAssignment::new(
                preparation_id(&method)?,
                Position::new(position_value(prep_position)?),
            ));
        }

        let mut alternative_statement = connection
            .prepare(
                "SELECT catalogue_item_id, position FROM recipe_ingredient_alternatives \
             WHERE ingredient_entry_id = ?1 ORDER BY position",
            )
            .map_err(storage)?;
        let alternative_rows = alternative_statement
            .query_map([entry_bytes.as_slice()], |row| {
                Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(storage)?;
        let mut alternatives = Vec::new();
        for alternative in alternative_rows {
            let (catalogue_item, alternative_position) = alternative.map_err(storage)?;
            alternatives.push(RecipeIngredientAlternative::new(
                entry_id,
                ingredient_id(&catalogue_item)?,
                Position::new(position_value(alternative_position)?),
            ));
        }

        let mut entry = IngredientEntry::new(
            entry_id,
            id,
            Position::new(position_value(position)?),
            wording,
        )
        .map_err(|error| invalid(format!("stored ingredient entry is invalid: {error:?}")))?
        .with_amount(amount)
        .with_preparations(preparations)
        .with_alternatives(alternatives);
        if let Some(catalogue) = catalogue.as_deref() {
            entry = entry.with_catalogue_item(ingredient_id(catalogue)?);
        }
        if let Some(group) = group {
            entry = entry.with_group(group);
        }
        entries.push(entry);
    }

    let prep_time = prep_time
        .map(|value| {
            u32::try_from(value)
                .map_err(|_| invalid("stored preparation time is outside u32 range"))
        })
        .transpose()?;
    let mut recipe = Recipe::new(id, title, steps, groups, entries)
        .map_err(|error| {
            invalid(format!(
                "stored recipe violates domain invariants: {error:?}"
            ))
        })?
        .with_prep_time_minutes(prep_time);
    if let Some(yield_value) = yield_value {
        recipe = recipe.with_yield(yield_value);
    }

    // Repository-loaded values are untrusted until the same cross-aggregate
    // checks used by application commands have succeeded.
    let mut catalogue_ids = HashSet::new();
    let mut preparation_ids = HashSet::new();
    let mut unit_ids = HashSet::new();
    for entry in recipe.ingredient_entries() {
        if let Some(id) = entry.catalogue_item_id() {
            catalogue_ids.insert(id);
        }
        for alternative in entry.alternatives() {
            catalogue_ids.insert(alternative.catalogue_item_id());
        }
        for preparation in entry.preparations() {
            preparation_ids.insert(preparation.method_id());
        }
        match entry.amount() {
            IngredientAmount::Exact(quantity) => {
                if let QuantityUnit::Specified(id) = quantity.unit() {
                    unit_ids.insert(id);
                }
            }
            IngredientAmount::Range(range) => {
                if let QuantityUnit::Specified(id) = range.lower().unit() {
                    unit_ids.insert(id);
                }
            }
            IngredientAmount::Unspecified | IngredientAmount::ToTaste => {}
        }
    }
    if let Some(unit) = yield_value.and_then(Yield::unit_id) {
        unit_ids.insert(unit);
    }
    let catalogue = catalogue_ids
        .into_iter()
        .map(|catalogue_id| {
            load_ingredient(connection, catalogue_id)?
                .map(Versioned::into_value)
                .ok_or(RepositoryError::NotFound {
                    entity: "ingredient catalogue item",
                    id: catalogue_id.get(),
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let preparations = preparation_ids
        .into_iter()
        .map(|preparation_id| {
            load_preparation_method(connection, preparation_id)?.ok_or(RepositoryError::NotFound {
                entity: "preparation method",
                id: preparation_id.get(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let units = unit_ids
        .into_iter()
        .map(|unit_id| {
            load_unit(connection, unit_id)?.ok_or(RepositoryError::NotFound {
                entity: "unit",
                id: unit_id.get(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    recipe
        .validate_catalogue_references(&catalogue)
        .map_err(|error| {
            invalid(format!(
                "stored recipe catalogue links are invalid: {error:?}"
            ))
        })?;
    recipe
        .validate_preparation_references(&preparations)
        .map_err(|error| {
            invalid(format!(
                "stored recipe preparation links are invalid: {error:?}"
            ))
        })?;
    recipe
        .validate_unit_references(&units)
        .map_err(|error| invalid(format!("stored recipe unit links are invalid: {error:?}")))?;

    Ok(Some(Versioned::new(recipe, revision_value(revision)?)))
}

fn write_recipe_children(connection: &Connection, recipe: &Recipe) -> Result<(), RepositoryError> {
    let recipe_id = encode_u64(recipe.id().get());
    connection
        .execute(
            "DELETE FROM ingredient_entries WHERE recipe_id = ?1",
            [recipe_id.as_slice()],
        )
        .map_err(storage)?;
    connection
        .execute(
            "DELETE FROM ingredient_groups WHERE recipe_id = ?1",
            [recipe_id.as_slice()],
        )
        .map_err(storage)?;
    connection
        .execute(
            "DELETE FROM instruction_steps WHERE recipe_id = ?1",
            [recipe_id.as_slice()],
        )
        .map_err(storage)?;

    for step in recipe.instruction_steps() {
        let id = encode_u64(step.id().get());
        connection.execute(
            "INSERT INTO instruction_steps (id, recipe_id, position, instruction) VALUES (?1, ?2, ?3, ?4)",
            params![id.as_slice(), recipe_id.as_slice(), i64::from(step.position().get()), step.text()],
        ).map_err(storage)?;
    }
    for group in recipe.ingredient_groups() {
        let id = encode_u64(group.id().get());
        connection.execute(
            "INSERT INTO ingredient_groups (id, recipe_id, position, name) VALUES (?1, ?2, ?3, ?4)",
            params![id.as_slice(), recipe_id.as_slice(), i64::from(group.position().get()), group.name()],
        ).map_err(storage)?;
    }
    for entry in recipe.ingredient_entries() {
        let id = encode_u64(entry.id().get());
        let (mode, amount, amount_scale, lower, lower_scale, upper, upper_scale, unit) =
            ingredient_amount_columns(entry.amount());
        let catalogue = entry
            .catalogue_item_id()
            .map(|value| encode_u64(value.get()));
        connection.execute(
            "INSERT INTO ingredient_entries (id, recipe_id, position, catalogue_item_id, display_text, \
             quantity_mode, amount_coefficient, amount_scale, lower_coefficient, lower_scale, \
             upper_coefficient, upper_scale, unit_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                id.as_slice(), recipe_id.as_slice(), i64::from(entry.position().get()),
                catalogue.as_ref().map(|bytes| &bytes[..]), entry.wording(), mode, amount.as_deref(), amount_scale,
                lower.as_deref(), lower_scale, upper.as_deref(), upper_scale, unit.as_deref()
            ],
        ).map_err(storage)?;

        if let Some(group) = entry.group_id() {
            let group = encode_u64(group.get());
            connection.execute(
                "INSERT INTO ingredient_group_members (recipe_id, group_id, ingredient_entry_id) VALUES (?1, ?2, ?3)",
                params![recipe_id.as_slice(), group.as_slice(), id.as_slice()],
            ).map_err(storage)?;
        }
        for preparation in entry.preparations() {
            let method = encode_u64(preparation.method_id().get());
            connection.execute(
                "INSERT INTO ingredient_entry_preparations (ingredient_entry_id, position, preparation_method_id) VALUES (?1, ?2, ?3)",
                params![id.as_slice(), i64::from(preparation.position().get()), method.as_slice()],
            ).map_err(storage)?;
        }
        for alternative in entry.alternatives() {
            let catalogue_item = encode_u64(alternative.catalogue_item_id().get());
            connection.execute(
                "INSERT INTO recipe_ingredient_alternatives (ingredient_entry_id, catalogue_item_id, position) VALUES (?1, ?2, ?3)",
                params![id.as_slice(), catalogue_item.as_slice(), i64::from(alternative.position().get())],
            ).map_err(storage)?;
        }
    }
    Ok(())
}

fn ingredient_amount_columns(amount: IngredientAmount) -> IngredientAmountColumns {
    match amount {
        IngredientAmount::Unspecified => ("unspecified", None, None, None, None, None, None, None),
        IngredientAmount::ToTaste => ("to_taste", None, None, None, None, None, None, None),
        IngredientAmount::Exact(quantity) => {
            let decimal = quantity.amount();
            let unit = match quantity.unit() {
                QuantityUnit::Unspecified => None,
                QuantityUnit::Specified(id) => Some(encode_u64(id.get()).to_vec()),
            };
            (
                "exact",
                Some(decimal.coefficient().to_be_bytes().to_vec()),
                Some(i64::from(decimal.scale())),
                None,
                None,
                None,
                None,
                unit,
            )
        }
        IngredientAmount::Range(range) => {
            let lower = range.lower();
            let upper = range.upper();
            let unit = match lower.unit() {
                QuantityUnit::Unspecified => None,
                QuantityUnit::Specified(id) => Some(encode_u64(id.get()).to_vec()),
            };
            (
                "range",
                None,
                None,
                Some(lower.amount().coefficient().to_be_bytes().to_vec()),
                Some(i64::from(lower.amount().scale())),
                Some(upper.amount().coefficient().to_be_bytes().to_vec()),
                Some(i64::from(upper.amount().scale())),
                unit,
            )
        }
    }
}

fn yield_columns(recipe: &Recipe) -> Result<YieldColumns, RepositoryError> {
    Ok(match recipe.yield_value() {
        Some(value) => (
            Some(encode_u64(value.yield_type_id().get()).to_vec()),
            Some(value.amount().coefficient().to_be_bytes().to_vec()),
            Some(i64::from(value.amount().scale())),
            value.unit_id().map(|unit| encode_u64(unit.get()).to_vec()),
        ),
        None => (None, None, None, None),
    })
}

fn decimal_columns(
    coefficient: Option<&[u8]>,
    scale: Option<i64>,
) -> Result<Decimal, RepositoryError> {
    let coefficient =
        coefficient.ok_or_else(|| invalid("stored decimal coefficient is missing"))?;
    let scale = scale.ok_or_else(|| invalid("stored decimal scale is missing"))?;
    Decimal::new(
        decode_i128(coefficient).map_err(storage)?,
        u8::try_from(scale).map_err(|_| invalid("stored decimal scale is out of range"))?,
    )
    .map_err(|error| invalid(format!("stored decimal is invalid: {error:?}")))
}

fn load_ingredient(
    connection: &Connection,
    id: IngredientCatalogueItemId,
) -> Result<Option<Versioned<IngredientCatalogueItem>>, RepositoryError> {
    let encoded = encode_u64(id.get());
    let root: Option<(String, i64)> = connection
        .query_row(
            "SELECT canonical_name, revision FROM ingredient_catalogue_items WHERE id = ?1",
            [encoded.as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(storage)?;
    let Some((name, revision)) = root else {
        return Ok(None);
    };
    let mut statement = connection.prepare(
        "SELECT alias FROM catalogue_aliases WHERE catalogue_item_id = ?1 ORDER BY alias COLLATE NOCASE",
    ).map_err(storage)?;
    let aliases = statement
        .query_map([encoded.as_slice()], |row| row.get::<_, String>(0))
        .map_err(storage)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(storage)?;
    let item = IngredientCatalogueItem::new(id, name, aliases).map_err(|error| {
        invalid(format!(
            "stored ingredient catalogue item is invalid: {error:?}"
        ))
    })?;
    Ok(Some(Versioned::new(item, revision_value(revision)?)))
}

fn replace_aliases(
    connection: &Connection,
    item: &IngredientCatalogueItem,
) -> Result<(), RepositoryError> {
    let id = encode_u64(item.id().get());
    connection
        .execute(
            "DELETE FROM catalogue_aliases WHERE catalogue_item_id = ?1",
            [id.as_slice()],
        )
        .map_err(storage)?;
    for alias in item.aliases() {
        let alias_id = allocate_auxiliary_id(connection, "catalogue_alias")?;
        connection
            .execute(
                "INSERT INTO catalogue_aliases (id, catalogue_item_id, alias) VALUES (?1, ?2, ?3)",
                params![alias_id.as_slice(), id.as_slice(), alias],
            )
            .map_err(storage)?;
    }
    Ok(())
}

/// Allocate an implementation-owned association ID inside the caller's current transaction.
fn allocate_auxiliary_id(
    connection: &Connection,
    sequence: &str,
) -> Result<[u8; 8], RepositoryError> {
    let row: Option<(Vec<u8>, i64)> = connection
        .query_row(
            "SELECT next_value, exhausted FROM id_sequences WHERE sequence_name = ?1",
            [sequence],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(storage)?;
    let (current, exhausted) = match row {
        None => {
            let first = 1_u64.to_be_bytes();
            let second = 2_u64.to_be_bytes();
            connection.execute(
                "INSERT INTO id_sequences (sequence_name, next_value, exhausted) VALUES (?1, ?2, 0)",
                params![sequence, second.as_slice()],
            ).map_err(storage)?;
            (first, 0)
        }
        Some((next, exhausted)) => {
            let decoded = decode_id(&next).map_err(storage)?;
            if exhausted != 0 {
                return Err(RepositoryError::InvalidValue(
                    "auxiliary ID sequence is exhausted",
                ));
            }
            if decoded.get() == u64::MAX {
                connection
                    .execute(
                        "UPDATE id_sequences SET exhausted = 1 WHERE sequence_name = ?1",
                        [sequence],
                    )
                    .map_err(storage)?;
            } else {
                let following = (decoded.get() + 1).to_be_bytes();
                connection
                    .execute(
                        "UPDATE id_sequences SET next_value = ?2 WHERE sequence_name = ?1",
                        params![sequence, following.as_slice()],
                    )
                    .map_err(storage)?;
            }
            (decoded.get().to_be_bytes(), exhausted)
        }
    };
    if exhausted != 0 {
        return Err(RepositoryError::InvalidValue(
            "auxiliary ID sequence is exhausted",
        ));
    }
    Ok(current)
}

fn load_unit(connection: &Connection, id: UnitId) -> Result<Option<Unit>, RepositoryError> {
    let encoded = encode_u64(id.get());
    let row: Option<(String, String, String)> = connection
        .query_row(
            "SELECT canonical_name, symbol, dimension FROM units WHERE id = ?1",
            [encoded.as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(storage)?;

    row.map(|(name, symbol, dimension)| {
        Unit::new_with_aliases(
            id,
            name,
            symbol,
            dimension_value(&dimension)?,
            load_unit_aliases(connection, id)?,
        )
        .map_err(|error| invalid(format!("stored unit is invalid: {error:?}")))
    })
    .transpose()
}

fn load_preparation_method(
    connection: &Connection,
    id: PreparationMethodId,
) -> Result<Option<PreparationMethod>, RepositoryError> {
    let encoded = encode_u64(id.get());
    let name: Option<String> = connection
        .query_row(
            "SELECT name FROM preparation_methods WHERE id = ?1",
            [encoded.as_slice()],
            |row| row.get(0),
        )
        .optional()
        .map_err(storage)?;
    name.map(|value| {
        PreparationMethod::new(id, value)
            .map_err(|error| invalid(format!("stored preparation method is invalid: {error:?}")))
    })
    .transpose()
}

fn load_unit_versioned(
    connection: &Connection,
    id: UnitId,
) -> Result<Option<Versioned<Unit>>, RepositoryError> {
    let encoded = encode_u64(id.get());
    let row: Option<(String, String, String, i64)> = connection
        .query_row(
            "SELECT canonical_name, symbol, dimension, revision FROM units WHERE id = ?1",
            [encoded.as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()
        .map_err(storage)?;
    row.map(|(name, symbol, dimension, revision)| {
        let value = Unit::new_with_aliases(
            id,
            name,
            symbol,
            dimension_value(&dimension)?,
            load_unit_aliases(connection, id)?,
        )
        .map_err(|error| invalid(format!("stored unit is invalid: {error:?}")))?;
        Ok(Versioned::new(value, revision_value(revision)?))
    })
    .transpose()
}

fn dimension_sql(value: Dimension) -> &'static str {
    match value {
        Dimension::Mass => "mass",
        Dimension::Volume => "volume",
        Dimension::Count => "count",
        Dimension::Length => "length",
        Dimension::Time => "time",
        Dimension::Temperature => "temperature",
    }
}

fn dimension_value(value: &str) -> Result<Dimension, RepositoryError> {
    match value {
        "mass" => Ok(Dimension::Mass),
        "volume" => Ok(Dimension::Volume),
        "count" => Ok(Dimension::Count),
        "length" => Ok(Dimension::Length),
        "time" => Ok(Dimension::Time),
        "temperature" => Ok(Dimension::Temperature),
        _ => Err(invalid("unknown stored measurement dimension")),
    }
}

fn load_unit_aliases(connection: &Connection, id: UnitId) -> Result<Vec<String>, RepositoryError> {
    let encoded = encode_u64(id.get());
    let mut statement = connection
        .prepare("SELECT alias FROM unit_aliases WHERE unit_id = ?1 ORDER BY alias COLLATE NOCASE")
        .map_err(storage)?;
    let aliases = statement
        .query_map([encoded.as_slice()], |row| row.get::<_, String>(0))
        .map_err(storage)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(storage)?;
    Ok(aliases)
}

fn validate_unit_aliases(unit: &Unit, aliases: &[String]) -> Result<(), RepositoryError> {
    let mut names = HashSet::new();
    names.insert(unit.name().trim().to_ascii_lowercase());
    names.insert(unit.symbol().trim().to_ascii_lowercase());
    for alias in aliases {
        let normalized = alias.trim().to_ascii_lowercase();
        if normalized.is_empty() || !names.insert(normalized) {
            return Err(RepositoryError::InvalidValue(
                "unit aliases must be non-empty and unique from the canonical name and symbol",
            ));
        }
    }
    Ok(())
}

fn write_unit_aliases(
    connection: &Connection,
    id: UnitId,
    aliases: &[String],
) -> Result<(), RepositoryError> {
    let encoded = encode_u64(id.get());
    connection
        .execute(
            "DELETE FROM unit_aliases WHERE unit_id = ?1",
            [encoded.as_slice()],
        )
        .map_err(storage)?;
    for alias in aliases {
        connection
            .execute(
                "INSERT INTO unit_aliases (unit_id, alias) VALUES (?1, ?2)",
                params![encoded.as_slice(), alias.trim()],
            )
            .map_err(storage)?;
    }
    Ok(())
}

fn delete_revisioned(
    connection: &Connection,
    table: &str,
    entity: &'static str,
    id: [u8; 8],
    expected: Revision,
) -> Result<(), RepositoryError> {
    // `table` is supplied only by the closed set of repository methods above; it is
    // never caller-controlled SQL or an identifier from UI input.
    let sql = format!("DELETE FROM {table} WHERE id = ?1 AND revision = ?2");
    let changed = connection
        .execute(&sql, params![id.as_slice(), revision_sql(expected)?])
        .map_err(storage)?;
    if changed == 1 {
        return Ok(());
    }
    let query = format!("SELECT revision FROM {table} WHERE id = ?1");
    let actual: Option<i64> = connection
        .query_row(&query, [id.as_slice()], |row| row.get(0))
        .optional()
        .map_err(storage)?;
    if actual.is_none() {
        return Err(RepositoryError::NotFound {
            entity,
            id: u64::from_be_bytes(id),
        });
    }
    Err(RepositoryError::Conflict {
        expected,
        actual: actual.map(revision_value).transpose()?,
    })
}

fn property_columns(value: &IngredientProperty) -> (&'static str, &'static str, &'static str) {
    let dimension = match value.kind() {
        PropertyKind::Scalar => "dimensionless",
        PropertyKind::Measured(value) => dimension_sql(value),
    };
    let semantic = match value.semantic_kind() {
        PropertySemanticKind::Nutrient => "nutrient",
        PropertySemanticKind::Physical => "physical",
        PropertySemanticKind::Other => "other",
    };
    let basis = match value.measurement_basis() {
        PropertyMeasurementBasis::PerUnit => "per_unit",
        PropertyMeasurementBasis::Per100g => "per_100g",
        PropertyMeasurementBasis::Per100ml => "per_100ml",
        PropertyMeasurementBasis::Absolute => "absolute",
    };
    (dimension, semantic, basis)
}

fn property_semantic_value(value: &str) -> Result<PropertySemanticKind, RepositoryError> {
    match value {
        "nutrient" => Ok(PropertySemanticKind::Nutrient),
        "physical" => Ok(PropertySemanticKind::Physical),
        "other" => Ok(PropertySemanticKind::Other),
        _ => Err(invalid("unknown stored ingredient property semantic kind")),
    }
}

fn property_basis_value(value: &str) -> Result<PropertyMeasurementBasis, RepositoryError> {
    match value {
        "per_unit" => Ok(PropertyMeasurementBasis::PerUnit),
        "per_100g" => Ok(PropertyMeasurementBasis::Per100g),
        "per_100ml" => Ok(PropertyMeasurementBasis::Per100ml),
        "absolute" => Ok(PropertyMeasurementBasis::Absolute),
        _ => Err(invalid(
            "unknown stored ingredient property measurement basis",
        )),
    }
}

fn encode_u64(value: u64) -> [u8; 8] {
    value.to_be_bytes()
}

fn revision_sql(value: Revision) -> Result<i64, RepositoryError> {
    i64::try_from(value.get())
        .map_err(|_| RepositoryError::InvalidValue("revision exceeds SQLite INTEGER range"))
}

fn next_revision(value: Revision) -> Result<Revision, RepositoryError> {
    let next = value
        .get()
        .checked_add(1)
        .filter(|next| *next <= i64::MAX as u64)
        .ok_or(RepositoryError::InvalidValue(
            "aggregate revision is exhausted",
        ))?;
    Revision::new(next)
}

fn revision_value(value: i64) -> Result<Revision, RepositoryError> {
    let value = u64::try_from(value).map_err(|_| invalid("stored revision is negative"))?;
    Revision::new(value)
}

fn position_value(value: i64) -> Result<u32, RepositoryError> {
    u32::try_from(value).map_err(|_| invalid("stored position is outside the u32 range"))
}

fn recipe_id(bytes: &[u8]) -> Result<RecipeId, RepositoryError> {
    RecipeId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero recipe ID"))
}
fn instruction_id(bytes: &[u8]) -> Result<InstructionStepId, RepositoryError> {
    InstructionStepId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero instruction ID"))
}
fn group_id_from_bytes(bytes: &[u8]) -> Result<IngredientGroupId, RepositoryError> {
    IngredientGroupId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero ingredient group ID"))
}
fn ingredient_entry_id(bytes: &[u8]) -> Result<IngredientEntryId, RepositoryError> {
    IngredientEntryId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero ingredient entry ID"))
}
fn ingredient_id_from_bytes(bytes: &[u8]) -> Result<IngredientCatalogueItemId, RepositoryError> {
    ingredient_id(bytes)
}
fn ingredient_id(bytes: &[u8]) -> Result<IngredientCatalogueItemId, RepositoryError> {
    IngredientCatalogueItemId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero catalogue item ID"))
}
fn category_id(bytes: &[u8]) -> Result<CategoryId, RepositoryError> {
    CategoryId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero category ID"))
}
fn author_id(bytes: &[u8]) -> Result<AuthorId, RepositoryError> {
    AuthorId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero author ID"))
}
fn property_id(bytes: &[u8]) -> Result<IngredientPropertyId, RepositoryError> {
    IngredientPropertyId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero ingredient property ID"))
}
fn unit_id(bytes: &[u8]) -> Result<UnitId, RepositoryError> {
    UnitId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero unit ID"))
}
fn preparation_id(bytes: &[u8]) -> Result<PreparationMethodId, RepositoryError> {
    PreparationMethodId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero preparation ID"))
}
fn parse_yield_type_id(bytes: &[u8]) -> Result<YieldTypeId, RepositoryError> {
    YieldTypeId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero yield type ID"))
}

fn rating_id(bytes: &[u8]) -> Result<RatingId, RepositoryError> {
    RatingId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero rating ID"))
}
fn rating_criterion_id(bytes: &[u8]) -> Result<RatingCriterionId, RepositoryError> {
    RatingCriterionId::try_from_u64(decode_id(bytes).map_err(storage)?.get())
        .map_err(|_| invalid("zero rating criterion ID"))
}

fn storage(error: impl std::fmt::Display) -> RepositoryError {
    RepositoryError::Storage(error.to_string())
}

fn allocated_u64(
    connection: &Connection,
    sequence: &str,
    table: &str,
) -> Result<u64, RepositoryError> {
    // Domain IDs share the existing unsigned big-endian BLOB representation.
    // Seed each sequence above the largest persisted ID to prevent collisions.
    let sql = format!("SELECT id FROM {table} ORDER BY id DESC LIMIT 1");
    let maximum: Option<Vec<u8>> = connection
        .query_row(&sql, [], |row| row.get(0))
        .optional()
        .map_err(storage)?;
    let first_unused = match maximum {
        Some(bytes) => decode_id(&bytes)
            .map_err(storage)?
            .get()
            .checked_add(1)
            .ok_or(RepositoryError::InvalidValue(
                "domain ID space is exhausted",
            ))?,
        None => 1,
    };
    let row: Option<(Vec<u8>, i64)> = connection
        .query_row(
            "SELECT next_value, exhausted FROM id_sequences WHERE sequence_name = ?1",
            [sequence],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(storage)?;
    let (current, exhausted) = match &row {
        Some((bytes, exhausted)) => (
            decode_id(bytes).map_err(storage)?.get().max(first_unused),
            *exhausted,
        ),
        None => (first_unused, 0),
    };
    if exhausted != 0 {
        return Err(RepositoryError::InvalidValue(
            "domain ID sequence is exhausted",
        ));
    }
    if current == u64::MAX {
        connection.execute(
                "INSERT INTO id_sequences (sequence_name, next_value, exhausted) VALUES (?1, ?2, 1)                  ON CONFLICT(sequence_name) DO UPDATE SET exhausted = 1",
                rusqlite::params![sequence, current.to_be_bytes().as_slice()],
            ).map_err(storage)?;
    } else {
        let following = (current + 1).to_be_bytes();
        connection.execute(
                "INSERT INTO id_sequences (sequence_name, next_value, exhausted) VALUES (?1, ?2, 0)                  ON CONFLICT(sequence_name) DO UPDATE SET next_value = excluded.next_value, exhausted = 0",
                rusqlite::params![sequence, following.as_slice()],
            ).map_err(storage)?;
    }
    Ok(current)
}

fn validate_utc_timestamp(value: &str) -> Result<(), RepositoryError> {
    let bytes = value.as_bytes();
    let shape_is_valid = bytes.len() == 24
        && [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18, 20, 21, 22]
            .iter()
            .all(|index| bytes[*index].is_ascii_digit())
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[19] == b'.'
        && bytes[23] == b'Z';
    if !shape_is_valid {
        return Err(RepositoryError::InvalidValue(
            "access timestamp must use UTC RFC 3339 with milliseconds",
        ));
    }
    let number = |start: usize, length: usize| -> u32 {
        value[start..start + length]
            .parse()
            .expect("validated timestamp digits")
    };
    let year = number(0, 4);
    let month = number(5, 2);
    let day = number(8, 2);
    let hour = number(11, 2);
    let minute = number(14, 2);
    let second = number(17, 2);
    let leap_year = year % 400 == 0 || (year % 4 == 0 && year % 100 != 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => 0,
    };
    if year == 0 || day == 0 || day > days_in_month || hour > 23 || minute > 59 || second > 59 {
        return Err(RepositoryError::InvalidValue(
            "access timestamp contains an invalid UTC date or time",
        ));
    }
    Ok(())
}

fn invalid(message: impl Into<String>) -> RepositoryError {
    RepositoryError::Storage(format!("invalid persisted value: {}", message.into()))
}
