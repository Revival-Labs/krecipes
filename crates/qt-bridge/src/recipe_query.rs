// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;
use std::sync::Arc;

use krecipes_application::catalogues::CatalogueUseCases;
use krecipes_application::recipes::RecipeUseCases;
use krecipes_application::repositories::{
    CatalogueQuery, RecipeCursor, RecipeCursorValue, RecipeQuery, RecipeSort, SortDirection,
};
use krecipes_domain::identity::{
    AuthorId, CategoryId, IngredientCatalogueItemId, RecipeId,
};
use krecipes_persistence::{
    BackupBarrier, ProfileGenerationStore, SqliteBackupPort, SqliteUnitOfWorkFactory,
};
use serde::{Deserialize, Serialize};

#[cxx::bridge(namespace = "krecipes::qt_bridge")]
mod ffi {
    extern "Rust" {
        type RecipeBrowserHandle;

        fn open_recipe_browser(data_directory: &str) -> Result<Box<RecipeBrowserHandle>>;
        fn recipe_filter_options(handle: &RecipeBrowserHandle) -> String;
        fn search_recipes_json(handle: &RecipeBrowserHandle, request_json: &str) -> String;
    }
}

/// A thread-safe query handle. C++ invokes its immutable methods from the
/// QThreadPool; all SQLite access is serialized by the existing Unit of Work.
pub struct RecipeBrowserHandle {
    unit_of_work: Arc<SqliteUnitOfWorkFactory>,
}

pub fn open_recipe_browser(data_directory: &str) -> Result<Box<RecipeBrowserHandle>, String> {
    let root = Path::new(data_directory);
    let barrier = BackupBarrier::new();
    let profile = ProfileGenerationStore::new(root.join("profile"), barrier)
        .map_err(|error| error.to_string())?;
    let port = SqliteBackupPort::open(
        profile,
        root.join("recipes.sqlite"),
        root.join("attachments"),
    ).map_err(|error| error.to_string())?;
    let unit_of_work = port.unit_of_work();
    drop(port);
    Ok(Box::new(RecipeBrowserHandle { unit_of_work }))
}

#[derive(Serialize)]
struct FilterOption {
    id: String,
    label: String,
}

#[derive(Serialize)]
struct FilterOptions {
    categories: Vec<FilterOption>,
    authors: Vec<FilterOption>,
    ingredients: Vec<FilterOption>,
}

pub fn recipe_filter_options(handle: &RecipeBrowserHandle) -> String {
    let result = (|| -> Result<FilterOptions, String> {
        let catalogues = CatalogueUseCases::new(&handle.unit_of_work);
        let categories = catalogues.categories().map_err(|error| error.to_string())?
            .into_iter().map(|row| FilterOption {
                id: row.value().id().get().to_string(),
                label: row.value().name().to_owned(),
            }).collect();
        let authors = catalogues.authors().map_err(|error| error.to_string())?
            .into_iter().map(|row| FilterOption {
                id: row.value().id().get().to_string(),
                label: row.value().display_name().to_owned(),
            }).collect();
        let mut ingredients = Vec::new();
        let mut offset = 0_u32;
        loop {
            let page = catalogues.ingredients(
                &CatalogueQuery::new().with_page(500, offset),
            ).map_err(|error| error.to_string())?;
            let count = page.len() as u32;
            ingredients.extend(page.into_iter().map(|row| FilterOption {
                id: row.value().id().get().to_string(),
                label: row.value().canonical_name().to_owned(),
            }));
            if count < 500 { break; }
            offset = offset.checked_add(count).ok_or("ingredient filter offset exhausted")?;
        }
        Ok(FilterOptions { categories, authors, ingredients })
    })();
    match result {
        Ok(options) => serde_json::to_string(&options).unwrap_or_else(|_| "{}".to_owned()),
        Err(error) => serde_json::json!({"error": error}).to_string(),
    }
}

#[derive(Deserialize)]
struct BrowserRequest {
    #[serde(default)]
    text: String,
    #[serde(default)]
    category_ids: Vec<String>,
    #[serde(default)]
    author_ids: Vec<String>,
    #[serde(default)]
    ingredient_ids: Vec<String>,
    sort: String,
    direction: String,
    page_size: u32,
    cursor: Option<BrowserCursor>,
}

#[derive(Deserialize)]
struct BrowserCursor {
    sort: String,
    direction: String,
    value: String,
    recipe_id: String,
}

#[derive(Serialize)]
struct BrowserRow {
    id: String,
    title: String,
    revision: String,
}

#[derive(Serialize)]
struct BrowserCursorResult {
    sort: String,
    direction: String,
    value: String,
    recipe_id: String,
}

#[derive(Serialize)]
struct BrowserPage {
    items: Vec<BrowserRow>,
    next_cursor: Option<BrowserCursorResult>,
    error: Option<String>,
}

fn sort_key(sort: RecipeSort) -> &'static str {
    match sort {
        RecipeSort::Title => "title",
        RecipeSort::UpdatedAt => "updated",
        RecipeSort::CreatedAt => "created",
        RecipeSort::PreparationTimeMinutes => "prep",
    }
}

fn parse_sort(value: &str) -> Result<RecipeSort, String> {
    match value {
        "title" => Ok(RecipeSort::Title),
        "updated" => Ok(RecipeSort::UpdatedAt),
        "created" => Ok(RecipeSort::CreatedAt),
        "prep" => Ok(RecipeSort::PreparationTimeMinutes),
        _ => Err("unsupported recipe sort".to_owned()),
    }
}

fn parse_direction(value: &str) -> Result<SortDirection, String> {
    match value {
        "asc" => Ok(SortDirection::Ascending),
        "desc" => Ok(SortDirection::Descending),
        _ => Err("unsupported recipe sort direction".to_owned()),
    }
}

fn parse_typed_id<T>(text: &str, label: &str) -> Result<T, String>
where
    T: TryFrom<u64>,
    T::Error: std::fmt::Debug,
{
    let value = text.parse::<u64>().map_err(|_| format!("invalid {label} ID"))?;
    T::try_from(value).map_err(|error| format!("invalid {label} ID: {error:?}"))
}

fn build_query(request: BrowserRequest) -> Result<RecipeQuery, String> {
    let sort = parse_sort(&request.sort)?;
    let direction = parse_direction(&request.direction)?;
    let categories = request.category_ids.iter()
        .map(|value| parse_typed_id::<CategoryId>(value, "category"))
        .collect::<Result<Vec<_>, _>>()?;
    let authors = request.author_ids.iter()
        .map(|value| parse_typed_id::<AuthorId>(value, "author"))
        .collect::<Result<Vec<_>, _>>()?;
    let ingredients = request.ingredient_ids.iter()
        .map(|value| parse_typed_id::<IngredientCatalogueItemId>(value, "ingredient"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut query = RecipeQuery::default()
        .with_text_contains(request.text)
        .with_categories(categories)
        .with_authors(authors)
        .with_ingredients(ingredients)
        .with_sort(sort, direction)
        .with_page_size(request.page_size.clamp(1, 200));
    if let Some(cursor) = request.cursor {
        if cursor.sort != request.sort || cursor.direction != request.direction {
            return Err("cursor does not match the current sort".to_owned());
        }
        let recipe_id = parse_typed_id::<RecipeId>(&cursor.recipe_id, "recipe")?;
        let value = if sort == RecipeSort::PreparationTimeMinutes {
            RecipeCursorValue::Integer(cursor.value.parse::<i64>()
                .map_err(|_| "invalid preparation-time cursor".to_owned())?)
        } else {
            RecipeCursorValue::Text(cursor.value)
        };
        query = query.with_cursor(RecipeCursor::new(sort, direction, value, recipe_id));
    }
    Ok(query)
}

pub fn search_recipes_json(handle: &RecipeBrowserHandle, request_json: &str) -> String {
    let result = (|| -> Result<BrowserPage, String> {
        let request: BrowserRequest = serde_json::from_str(request_json)
            .map_err(|_| "invalid recipe search request".to_owned())?;
        let query = build_query(request)?;
        let page = RecipeUseCases::new(&handle.unit_of_work)
            .search_page(&query).map_err(|error| error.to_string())?;
        let items = page.items.into_iter().map(|row| BrowserRow {
            id: row.id.get().to_string(),
            title: row.title,
            revision: row.revision.get().to_string(),
        }).collect();
        let next_cursor = page.next_cursor.map(|cursor| BrowserCursorResult {
            sort: sort_key(cursor.sort()).to_owned(),
            direction: match cursor.direction() {
                SortDirection::Ascending => "asc",
                SortDirection::Descending => "desc",
            }.to_owned(),
            value: match cursor.value() {
                RecipeCursorValue::Text(value) => value.clone(),
                RecipeCursorValue::Integer(value) => value.to_string(),
            },
            recipe_id: cursor.recipe_id().get().to_string(),
        });
        Ok(BrowserPage { items, next_cursor, error: None })
    })();
    let page = result.unwrap_or_else(|error| BrowserPage {
        items: Vec::new(), next_cursor: None, error: Some(error),
    });
    serde_json::to_string(&page).unwrap_or_else(|_| "{\"items\":[],\"error\":\"serialization failed\"}".to_owned())
}
