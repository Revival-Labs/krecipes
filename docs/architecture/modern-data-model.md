# KRecipes Modern — Conceptual Data Model

- **Status:** `G2 ACCEPTED — DOMAIN SEMANTICS ONLY (2026-12-15); SUBSTITUTE-LINK SCOPE OPEN; PHYSICAL SCHEMA REMAINS SEPARATELY GATED`
- **Related issues:** `KRE-031` (conceptual data model), `KRE-039` (domain types and invariants)
- **Decision records:** [ADR-0005](../adr/ADR-0005-recipe-and-catalogue-domain-model.md), [ADR-0006](../adr/ADR-0006-quantity-and-measurement-semantics.md), [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md)
- **Historical basis:** [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md), [EVIDENCE-0018](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md), [EVIDENCE-0022](../evidence/EVIDENCE-0022-data-ownership-and-persistence-lifecycle.md), `docs/provenance/schema-inventory.tsv`
- **Data rule:** use synthetic fixtures only; no real user database was accessed or used.

## 1. Purpose and interpretation

This is a conceptual target model for KRecipes Modern, not a physical SQLite schema or a claim that the historical application used these exact entities/constraints. The As-Is model is based on 21 source-declared tables at the pinned KDE Invent `master` commit. Historical column groups and application relationships are distinguished from target-state proposals. New constraints, normalization and lifecycle entities are modernization proposals and remain subject to G2.

The model follows the owner-selected application stack: Rust owns domain entities and persistence orchestration; Qt 6 Widgets presents them; CXX-Qt exposes only the narrow UI/application boundary. No SQL or filesystem types cross into the UI layer.

## 2. Logical ER diagram

```mermaid
erDiagram
    RECIPE ||--o{ RECIPE_INSTRUCTION : contains
    RECIPE ||--o{ RECIPE_INGREDIENT : uses
    INGREDIENT ||--o{ RECIPE_INGREDIENT : catalogue_reference
    RECIPE_INGREDIENT ||--o{ RECIPE_INGREDIENT_PREPARATION : prepared_by
    PREPARATION_METHOD ||--o{ RECIPE_INGREDIENT_PREPARATION : selected_method
    INGREDIENT_GROUP ||--o{ RECIPE_INGREDIENT : groups
    UNIT ||--o{ RECIPE_INGREDIENT : quantity_unit
    RECIPE_INGREDIENT ||--o{ RECIPE_INGREDIENT : substitution_parent

    RECIPE ||--o{ RECIPE_CATEGORY : classified_as
    CATEGORY ||--o{ RECIPE_CATEGORY : assigned_to
    CATEGORY ||--o{ CATEGORY : parent_child
    RECIPE ||--o{ RECIPE_AUTHOR : credited_to
    AUTHOR ||--o{ RECIPE_AUTHOR : authored
    RECIPE ||--o{ RATING : receives
    RATING ||--o{ RATING_SCORE : has_score
    RATING_CRITERION ||--o{ RATING_SCORE : criterion
    RECIPE ||--o{ RECIPE_ATTACHMENT : contains
    ATTACHMENT ||--o{ RECIPE_ATTACHMENT : linked_to

    INGREDIENT ||--o{ INGREDIENT_PROPERTY_VALUE : has_property
    INGREDIENT_PROPERTY ||--o{ INGREDIENT_PROPERTY_VALUE : measures
    UNIT ||--o{ INGREDIENT_PROPERTY_VALUE : per_unit
    INGREDIENT ||--o{ INGREDIENT_WEIGHT : has_weight
    UNIT ||--o{ INGREDIENT_WEIGHT : amount_unit
    UNIT ||--o{ INGREDIENT_WEIGHT : weight_unit
    PREPARATION_METHOD ||--o{ INGREDIENT_WEIGHT : preparation_context
    UNIT ||--o{ UNIT_CONVERSION : conversion_from
    UNIT ||--o{ UNIT_CONVERSION : conversion_to
    UNIT ||--o{ INGREDIENT_UNIT : allowed_unit
    INGREDIENT ||--o{ INGREDIENT_UNIT : uses_unit
    YIELD_TYPE ||--o{ RECIPE : yield_type

    MIGRATION_BATCH ||--o{ MIGRATION_ISSUE : reports
    BACKUP_MANIFEST ||--o{ BACKUP_ATTACHMENT : inventories
    ATTACHMENT ||--o{ BACKUP_ATTACHMENT : backed_up
```

The diagram is logical. The recursive substitution relationship requires detailed schema review before DDL is authored. Schema migration ledgers and backup manifests are system metadata and are not represented as ordinary recipe-domain tables; backup manifests live in the versioned backup package.

## 3. Entity catalogue

| Entity | Purpose | Historical traceability / status | Proposed key relationships |
|---|---|---|---|
| `Recipe` | Recipe header, instructions/metadata, yield, timestamps | Legacy `recipes`; columns source-confirmed | Owns ingredient lines, category/author links, ratings and attachments |
| `RecipeInstruction` | Ordered instruction steps | Historical instructions are stored as recipe text; step granularity is a target proposal | Belongs to one recipe; ordered by stable position |
| `RecipeIngredient` | Ordered ingredient line with amount/range, unit, group and substitution information | Legacy `ingredient_list`; row semantics source-confirmed | References recipe, ingredient catalogue, unit and optional group; owns preparation associations |
| `Ingredient` | Shared ingredient catalogue entry | Legacy `ingredients`; source-confirmed | Referenced by recipe lines, property values, weights and allowed units |
| `IngredientGroup` | Ingredient section/group header | Legacy `ingredient_groups`; source-confirmed | Referenced by recipe ingredient lines |
| `PreparationMethod` | Preparation catalogue entry | Legacy `prep_methods`; source-confirmed | Linked to recipe ingredient lines and ingredient-specific weights |
| `RecipeIngredientPreparation` | Ordered method association for a recipe ingredient line | Legacy `prep_method_list`; source-confirmed columns, relationship inferred | Composite uniqueness over ingredient-line/method/order as required by domain rules |
| `Unit` | Measurement unit, aliases and type | Legacy `units`; source-confirmed | Used by recipe lines, property values, ingredient weights and conversions |
| `IngredientUnit` | Units associated with an ingredient | Legacy `unit_list`; relationship inferred from ID columns | Composite key `(ingredient_id, unit_id)` |
| `UnitConversion` | Directed or normalized conversion relationship/ratio | Legacy `units_conversion`; source-confirmed columns, semantics require tests | References two units; enforce unique canonical pair and valid non-zero ratio |
| `IngredientProperty` | Nutrient/property definition | Legacy `ingredient_properties`; source-confirmed | Referenced by property values |
| `IngredientPropertyValue` | Amount of a property for an ingredient, including basis unit | Legacy `ingredient_info`; source-confirmed columns | Unique `(ingredient_id, property_id, per_unit)` where domain rules permit |
| `IngredientWeight` | Ingredient-specific amount-to-weight conversion with preparation context | Legacy `ingredient_weights`; source-confirmed columns | References ingredient, amount unit, weight unit and optional preparation method |
| `Category` | Hierarchical category | Legacy `categories`; parent relationship inferred | Self-reference with cycle prevention; assigned through `RecipeCategory` |
| `RecipeCategory` | Recipe/category membership | Legacy `category_list`; source-confirmed columns, relationship inferred | Composite key `(recipe_id, category_id)`; no magic negative category IDs |
| `Author` | Recipe author/credit | Legacy `authors`; source-confirmed | Assigned through `RecipeAuthor` |
| `RecipeAuthor` | Recipe/author membership | Legacy `author_list`; source-confirmed columns | Composite key `(recipe_id, author_id)` |
| `YieldType` | Recipe yield type | Legacy `yield_types`; source-confirmed | Referenced by recipe |
| `Rating` | User rating/comment/rater record | Legacy `ratings`; source-confirmed | Belongs to recipe; owns criterion scores |
| `RatingCriterion` | Rating criterion definition | Legacy `rating_criteria`; source-confirmed | Referenced by rating scores |
| `RatingScore` | Score for one rating criterion | Legacy `rating_criterion_list`; source-confirmed columns | Composite key `(rating_id, criterion_id)` |
| `Attachment` | Managed image/file metadata and integrity digest | Legacy photos/sidecars are present; exact ownership/storage details vary | Content metadata and checksum; payload stored under an immutable/content-addressed per-profile path, or protected by an equivalent generation lease |
| `RecipeAttachment` | Association between recipe and attachment role/order | Target model; relation varies in legacy code | Composite/unique relationship with explicit ownership policy |
| `SchemaMigration` | Immutable migration ID/checksum and applied schema sequence | Target-only operational metadata | Ordered application to one database |
| `MigrationBatch` | One legacy import attempt and its preview/report | Target-only operational metadata | Owns migration issues and outcome/status |
| `MigrationIssue` | Orphan, duplicate, unsupported value or lossy mapping detail | Target-only operational metadata | Belongs to migration batch; must not silently discard source records |
| `BackupManifest` | Versioned backup generation metadata and checksums | Target-only operational metadata | Identifies a consistent database/attachment snapshot |
| `BackupAttachment` | Attachment inventory entry within a backup generation | Target-only operational metadata | References manifest and attachment checksum/path metadata |

`ShoppingList`, menu plans and other saved planning entities are not included here as confirmed historical persistence: the As-Is evidence does not establish a saved persistence contract for them. If persistence is proposed, it must be explicitly classified as a new target capability rather than inferred from the UI.

## 4. Relationship and deletion policy

- Every modern relationship that represents a required reference must have an explicit foreign key.
- Use `ON DELETE CASCADE` only for aggregate-owned child rows (recipe instructions, ingredient lines, recipe-category/author associations, rating scores and attachment links where payload ownership is controlled by reference counting).
- Use `RESTRICT`/`NO ACTION` for shared catalogue rows referenced by any recipe or conversion. The user must resolve references explicitly before deleting shared catalogue data.
- Represent uncategorized state as an explicit nullable/enum relationship, never a magic negative ID.
- Protect category hierarchy and substitution relationships against cycles and dangling references.
- Use composite keys/unique constraints for association records to prevent duplicate relationships and ambiguous ordering.
- Avoid deleting a shared attachment payload merely because one recipe link is removed; only delete content when no references remain and a user-approved retention policy permits it.

## 5. Historical-to-modern mapping cautions

| Historical item | Modern representation | Caution |
|---|---|---|
| `recipes.instructions` | `RecipeInstruction` or a text-preserving instruction field | Splitting into steps is not a confirmed legacy semantic; preserve original text during migration. |
| `ingredient_list.substitute_for` | Explicit substitution relationship/group | Historical field references an ingredient catalogue ID; do not assume it is a parent row ID. Define exact mapping with synthetic fixtures. |
| `category_list.category_id = -1` | Explicit uncategorized state | Do not import negative sentinel as a valid category ID. |
| `ingredient_weights` | `IngredientWeight` | Historical 0.95 migration hazard is source-confirmed; preserve and compare all source rows. |
| `ingredient_info.per_units` | Property-value basis unit | Check unit semantics and conversion behavior; do not infer missing values. |
| `units_conversion` | Normalized `UnitConversion` | Direction, inverse ratio and rounding semantics require characterization. |
| photos/BLOB/text differences | `Attachment` metadata + managed payload | Legacy SQLite/MySQL/PostgreSQL storage differs; decode/encode rules remain migration-specific and unverified. |
| ratings/rater strings | `Rating` and `RatingScore` | Do not infer authenticated identity or user ownership from free-text rater fields. |

## 6. Data types and constraints (draft)

- Use stable integer surrogate keys for local relational entities unless a tested reason supports another type.
- Store timestamps in a documented UTC representation, preserving source values and timezone uncertainty during migration.
- Use fixed, documented precision/scale for quantities and conversion ratios; avoid binary floating-point for user-entered quantities where exact decimal semantics are required.
- Distinguish unknown, absent and zero values. Do not coerce missing historical data to zero.
- Store photos/attachments as managed immutable/content-addressed files with content digest and metadata, or use an equivalent generation-lease mechanism that prevents mutation/deletion while backup snapshots are captured. Validate the choice with backup/migration tests before implementation.
- Set explicit length/resource limits and validate imported values before persistence.

## 7. Status and validation boundary

- Historical table names/columns: `CONFIRMED` by static source inspection at the pinned baseline.
- Many relationships: `INFERRED` from application queries and ID columns; the historical DDL often lacks foreign keys.
- Modern entities, constraints, attachment model and migration metadata: `PROPOSED`.
- Actual historical user data, deployed schemas and backend versions: `UNKNOWN`.

No DDL or application code is created by KRE-031. The physical schema, decimal policy, attachment ownership strategy and migration mappings require accepted G2 decisions and a separate G3 authorization. All future schema/migration/backup tests must use generated synthetic data; real user recipe collections are excluded.
