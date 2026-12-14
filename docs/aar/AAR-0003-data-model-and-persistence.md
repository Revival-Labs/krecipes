# AAR-0003 — Recipe Data Model and Persistence Architecture

- **Record status:** `DRAFT`
- **Acceptance:** Not accepted; not a complete G1 As-Is baseline.
- **Project:** KRecipes
- **Baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Source capture:** `20261213T123713Z`; private bundle and capture details are recorded in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).
- **Primary evidence:** [EVIDENCE-0018](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md)
- **Related evidence:** [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md), [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0017](../evidence/EVIDENCE-0017-source-tree-and-component-boundaries.md)
- **Related AAR:** [AAR-0002 — Source Tree and Logical Component Map](AAR-0002-source-tree-and-component-map.md)
- **Author:** AI-assisted source-inspection draft prepared for Human Project Owner review.
- **Created:** `2026-12-13`
- **Human reviewer / approval:** `PENDING`; no G1 acceptance is implied.

## 1. Summary

KRecipes models a recipe as an in-memory aggregate and persists it through a shared database API (`RecipeDB`) implemented by a Qt SQL layer (`QSqlRecipeDB`) and three concrete adapters: SQLite, MySQL and PostgreSQL. The current schema is version `0.97`, recorded in `db_info`.

The relational shape is recognizable, but referential integrity is primarily expressed through integer ID columns, queries and application code. The inspected backend table-creation statements do not declare SQL foreign keys. Several many-to-many and ordered association tables also lack declared composite primary/unique constraints.

The persistence layer contains substantial historical migration logic. It has separate migration implementations for each backend and rebuilds some tables by copying data to temporary tables and dropping the originals. A particularly material finding is that all three `0.95` migration implementations drop and recreate `ingredient_weights` without a visible data-copy step. If a database being migrated contains rows there, the source code provides no preservation path for those rows.

This record is descriptive. It does not recommend a replacement database, schema redesign, or migration implementation.

## 2. Scope and method

This AAR records static inspection of the pinned source revision only. It covers:

- in-memory recipe/domain classes and the `RecipeDB` API;
- current table definitions and application-level relationships;
- SQLite, MySQL and PostgreSQL implementation differences;
- schema versioning and selected migration transformations;
- transaction wrappers and recipe-save flow;
- seed-data initialization, backup/restore and SQLite 2-to-3 conversion paths.

No database was opened, created, modified, backed up, restored or migrated. No database server, SQL client, database driver, legacy program, shell script, build configuration or test was executed.

The companion [schema inventory](../provenance/schema-inventory.tsv) lists all 21 tables named by the inspected backend `createTable()` methods and records the relevant columns, inferred relationships and backend differences.

## 3. In-memory domain model

### 3.1 Recipe aggregate

`src/datablocks/recipe.h` defines `Recipe` with the following public state:

- `recipeID`;
- `Yield yield`;
- `title`, `instructions`, `photo`, `prepTime`;
- `IngredientList ingList`;
- `ElementList categoryList` and `authorList`;
- creation, modification and access timestamps (`ctime`, `mtime`, `atime`);
- `RatingList ratingList`;
- `IngredientPropertyList properties`.

The structure is an in-memory aggregate, not a persistence schema by itself. The SQL save path confirms persistence for the recipe row, photos, ingredient rows, categories, authors and ratings. The purpose and persistence path for `Recipe::properties` were not fully established by the inspected save routine and remain `UNKNOWN`.

### 3.2 Ingredient row versus recipe ingredient entry

The code has a historically important semantic split:

- `IngredientData` represents a recipe ingredient entry: catalogue ingredient ID/name, amount and offset, unit, group and preparation-method list.
- `Ingredient` extends `IngredientData` and adds a list of substitute `IngredientData` entries.
- `Element` is a generic ID/name value used by the legacy API for catalogue rows, including ingredients.
- DTOs `KreIngredient` and `KreIngHeader` appear in the newer API-v2 signals and models.

The upstream `src/api_v2_design/README` explicitly discusses the confusion between `Ingredient` as a recipe line and `Element` as an ingredient catalogue row. This is a documented source-design observation, not a separately runtime-validated defect. The API-v2 transition is present in the baseline but is not a complete replacement of every API-v1 signal or consumer.

### 3.3 Other value types

- `Unit` stores ID, singular/plural names, abbreviations and a type (`Other`, `Mass`, or `Volume`).
- `Yield` stores the yield amount/range and yield type.
- `Weight` represents a conversion between an amount of an ingredient and a weight, with units and an optional preparation method.
- `IngredientProperty` represents a property/nutrient definition and, when associated with an ingredient, its amount and per-unit reference.
- `Rating` stores comment/rater data and a list of `RatingCriteria` scores.
- `CategoryTree` represents the nested category hierarchy in memory.

These types are declared under `src/datablocks/`; their corresponding SQL rows are spread across the tables listed below.

## 4. Entity and relationship map

The diagram distinguishes declared table columns from inferred application relationships. The arrows are not evidence of SQL foreign-key constraints.

```mermaid
erDiagram
    recipes ||--o{ ingredient_list : "recipe_id (inferred)"
    ingredients ||--o{ ingredient_list : "ingredient_id (inferred)"
    ingredient_list ||--o{ prep_method_list : "ingredient_list_id (inferred)"
    prep_methods ||--o{ prep_method_list : "prep_method_id (inferred)"
    units ||--o{ ingredient_list : "unit_id (inferred)"
    ingredient_groups ||--o{ ingredient_list : "group_id (inferred)"
    ingredients ||--o{ ingredient_info : "ingredient_id (inferred)"
    ingredient_properties ||--o{ ingredient_info : "property_id (inferred)"
    units ||--o{ ingredient_info : "per_units (inferred)"
    ingredients ||--o{ ingredient_weights : "ingredient_id (inferred)"
    units ||--o{ ingredient_weights : "unit_id / weight_unit_id (inferred)"
    prep_methods ||--o{ ingredient_weights : "prep_method_id (inferred)"
    ingredients ||--o{ unit_list : "ingredient_id (inferred)"
    units ||--o{ unit_list : "unit_id (inferred)"
    units ||--o{ units_conversion : "unit1_id / unit2_id (inferred)"
    recipes ||--o{ category_list : "recipe_id (inferred)"
    categories ||--o{ category_list : "category_id (inferred)"
    categories ||--o{ categories : "parent_id (inferred)"
    recipes ||--o{ author_list : "recipe_id (inferred)"
    authors ||--o{ author_list : "author_id (inferred)"
    recipes ||--o{ ratings : "recipe_id (inferred)"
    ratings ||--o{ rating_criterion_list : "rating_id (inferred)"
    rating_criteria ||--o{ rating_criterion_list : "rating_criterion_id (inferred)"
    yield_types ||--o{ recipes : "yield_type_id (inferred)"
```

### Relationship interpretation

- A recipe has ordered recipe ingredient rows in `ingredient_list`. `saveRecipe()` writes substitute ingredients as additional rows and stores the parent ingredient catalogue ID in `substitute_for`.
- Each ingredient-list row may have ordered preparation-method associations in `prep_method_list`.
- `ingredient_info` links ingredient catalogue rows to nutrient/property definitions and their amounts/per-unit values.
- `ingredient_weights` stores ingredient-specific amount-to-weight conversion data, with unit and preparation-method IDs.
- `unit_list` records the units associated with an ingredient; `units_conversion` stores ratios between two units.
- Categories are hierarchical through `categories.parent_id`; `category_list` links recipes to categories. The save path also writes category ID `-1` as the uncategorized marker.
- Authors are linked to recipes through `author_list`.
- Ratings are attached to recipes; each rating can have criterion scores through `rating_criterion_list`.
- `recipes.yield_type_id` refers by application convention to `yield_types`.

**Status:** Column names and application query/write paths are `CONFIRMED`. The depicted relationships are `INFERRED` from those IDs and SQL statements because the inspected DDL does not declare foreign keys.

## 5. Persistence architecture

### 5.1 API and adapters

`RecipeDB` is an abstract `QObject`-based API. It exposes:

- connection and backend factory methods;
- recipe, category, author, ingredient, unit, preparation-method, property and rating load/create/modify/remove/merge operations;
- recipe search and dependency-use queries;
- progress and entity-change signals;
- backup/restore operations;
- transaction methods (`transaction`, `commit`, `enableTransactions`, `disableTransactions`);
- access to ingredient and ingredient-header models.

`RecipeDB::createDatabase()` chooses one concrete backend:

| Backend | Implementation | Qt SQL identifier | Database form |
|---|---|---|---|
| SQLite | `LiteRecipeDB` | `QSQLITE` | Local database file |
| MySQL | `MySQLRecipeDB` | `QMYSQL3` | Server database |
| PostgreSQL | `PSqlRecipeDB` | `QPSQL7` | Server database |

`QSqlRecipeDB` contains the shared SQL implementation. The three concrete classes provide backend-specific connection details, table creation, version reading/porting, ID handling and backup/restore commands. These are adapters inside the same application; they are not independent services.

### 5.2 Current schema

`latestDBVersion()` returns `0.97`. `db_info` stores `ver` and `generated_by`. The current table set is:

| Table | Role |
|---|---|
| `recipes` | Recipe header/content, yield, photo and timestamps |
| `ingredients` | Ingredient catalogue |
| `ingredient_list` | Recipe ingredient entries, quantities, units, groups and substitute marker |
| `unit_list` | Ingredient/unit associations |
| `units` | Unit catalogue and type/abbreviations |
| `prep_methods` | Preparation-method catalogue |
| `prep_method_list` | Ordered preparation methods for ingredient-list rows |
| `ingredient_info` | Ingredient/property amount and per-unit values |
| `ingredient_properties` | Property/nutrient definitions |
| `ingredient_weights` | Ingredient amount-to-weight conversions |
| `units_conversion` | Unit conversion ratios |
| `categories` | Hierarchical category catalogue |
| `category_list` | Recipe/category membership |
| `authors` | Author catalogue |
| `author_list` | Recipe/author membership |
| `ingredient_groups` | Ingredient groups / API-v2 headers |
| `yield_types` | Yield type catalogue |
| `ratings` | Recipe rating/comment records |
| `rating_criteria` | Rating criterion catalogue |
| `rating_criterion_list` | Criterion scores per rating |
| `db_info` | Schema version and generator metadata |

`schema-inventory.tsv` gives the important columns and backend-specific declaration details for every table.

### 5.3 Backend differences

| Concern | SQLite | MySQL | PostgreSQL |
|---|---|---|---|
| ID declarations | `INTEGER ... PRIMARY KEY` in the inspected DDL; no `AUTOINCREMENT` keyword shown | `AUTO_INCREMENT` | `SERIAL` |
| Photo column | `BLOB` | `BLOB` | `TEXT` |
| Schema version | Shared `db_info.ver` read by inherited SQL logic | Shared `db_info.ver` read by inherited SQL logic | Override casts `ver` to varchar because the source comments on a Qt 4.5.1 driver issue |
| Version-0.97 migration | No equivalent charset conversion in this migration | Iterates through the table list and converts tables to UTF-8 | No equivalent charset conversion in this migration |
| Schema SQL | SQLite-specific table/index statements | MySQL-specific types, auto-increment and index syntax | PostgreSQL `SERIAL`, `CHARACTER VARYING` and BTREE index syntax |

Source anomalies requiring compatibility verification are recorded, not silently corrected:

- SQLite declares `categories.parent_id` with the literal type spelling `INGEGER`.
- SQLite's `ingredient_properties` DDL formats the name length using `maxPrepMethodNameLength()` rather than a property-specific length accessor.
- MySQL's `yield_types` DDL string places single quotes around the table and column identifiers.
- PostgreSQL declares `recipes.photo` as `TEXT` while SQLite/MySQL declare it as `BLOB`; the exact byte/text representation equivalence is not established by this static review.

No database was opened to determine how any server version accepts or interprets these declarations.

### 5.4 Referential integrity

The inspected `createTable()` statements use primary keys and several indexes, but do not declare `FOREIGN KEY` constraints. The relationship graph is therefore an application-level interpretation of ID columns and SQL operations. Several association tables (`unit_list`, `prep_method_list`, `ingredient_info`, `units_conversion`, `category_list`, `author_list` and `rating_criterion_list`) do not declare a primary/unique key in the inspected DDL.

**Implication:** whether all historical databases contain consistent references, unique association rows or orphan cleanup cannot be established from the schema declarations alone. The code includes explicit merge/cleanup operations for selected entities, but no complete integrity proof is available.

## 6. Schema versioning and migration history

### 6.1 Version model

The current source version is `0.97`. `db_info` stores a floating-point `ver` and a `generated_by` label. `QSqlRecipeDB::checkIntegrity()` first checks/creates expected tables, then reads the version and may ask the user to run the backend-specific migration path.

The version readers fall back to `0.2` when the `db_info` query does not return a usable row; PostgreSQL overrides this logic to cast the version to text and also falls back to `0.2`. The first migration thresholds differ by backend:

| Backend | First legacy threshold visible in `portOldDatabases()` |
|---|---|
| SQLite | `< 0.5` |
| MySQL | `< 0.3` |
| PostgreSQL | `< 0.7` marker, then `< 0.81` and later shared thresholds |

### 6.2 Selected migration milestones

This is a summary of source-visible migration steps, not an exhaustive replay specification.

| Version | Source-visible change |
|---|---|
| `0.3` / `0.4` / `0.5` / `0.6` / `0.61` | Early MySQL/SQLite/PG schema evolution: recipe-persons field, ingredient ordering/preparation method, name lengths, category parent and recipe preparation time. Backend implementations differ. |
| `0.62` / `0.63` / `0.7` | Ingredient groups and plural unit names; duplicate unit/plural handling appears in the source. |
| `0.81` | Adds `amount_offset` to ingredient-list quantities. |
| `0.82` | Adds recipe yield amount/offset/type, mapping older `persons` values into the yield representation and removing the old field in the MySQL path. |
| `0.83` | Adds an ID to ingredient-list rows and moves preparation-method associations into `prep_method_list`; table rebuilds occur in several adapters. |
| `0.84` | Adds recipe creation/modification/access timestamps. |
| `0.85` | Records a photo-format migration step. SQLite/MySQL source paths perform photo handling; PostgreSQL comments that its backend already used the newer photo format. |
| `0.86` | Adds/uses an ingredient-group index and merges duplicate group references in ingredient-list rows. |
| `0.87` | Inserts default rating criteria. |
| `0.90` / `0.91` | Advances schema metadata and adds a category-parent index. |
| `0.92` | Adds unit abbreviations; SQLite/PostgreSQL use table recreation, while MySQL uses `ALTER TABLE`. |
| `0.93` | Adds the `substitute_for` field to ingredient-list rows. |
| `0.94` | Adds unit type. |
| `0.95` | Drops and recreates `ingredient_weights` in all three backends; see data-loss risk below. |
| `0.96` | Calls `fixUSDAPropertyUnits()` to update property units by matching property names against bundled USDA property data. |
| `0.97` | MySQL converts the table list to UTF-8; `database_design/Changelog` identifies this as the 2.0.0 schema version change. |

Earlier migration steps often use temporary `*_copy` tables, row-by-row insertion, `DROP TABLE`, and recreation. Later steps mix `ALTER TABLE` with table recreation. These are not implemented through a single declarative migration framework.

### 6.3 Migration failure and atomicity observations

- Some version blocks explicitly call `database->transaction()` and `commit()`; others do not. The `0.95`, `0.96` and `0.97` blocks are not visibly wrapped in an explicit transaction in the reviewed backend code.
- Several commit results are checked and logged, while many `exec()` results in the migration code are not checked before later statements or version updates continue.
- `portOldDatabases()` returns `void`; after invoking it, `checkIntegrity()` does not receive a structured per-step success result before returning `true`.
- `checkIntegrity()` creates every missing table before reading the schema version. The `db_info` table creation statement inserts `latestDBVersion()` (`0.97`); therefore, if `db_info` is absent while older tables remain, the newly inserted version can cause the subsequent comparison to see the schema as current and skip the legacy migration path. This is a source-visible sequence; whether historical installations reach this state is `UNKNOWN`.
- The reviewed migration routines contain no explicit rollback call.
- Older table-copy migrations are potentially sensitive to interruption between table creation, row-copy, original-table drop, replacement-table creation and version update. Whether individual SQL engines roll back the relevant DDL is backend/version dependent and `UNKNOWN`.

These are source-level failure-handling observations. They are not a claim that a particular existing database has been corrupted.

## 7. Data-handling, backup and conversion

### 7.1 Recipe save path

`QSqlRecipeDB::saveRecipe()` begins a transaction and persists the recipe row and associated records. On update, it removes old preparation-method and ingredient-list rows and reconstructs the associations from the in-memory `Recipe`. It also rewrites category and author memberships and saves ratings and rating-criterion scores. This is a broad multi-table save path, not a single-row update.

The source does not establish whether every SQL statement succeeds on all backend/server versions, nor whether a failed statement is always detected before the final commit. That requires database-backed characterization, which is outside KRE-011.

### 7.2 Backups and restores

Application-level backup:

1. Creates a gzip-filtered output file.
2. Writes application version, schema version and backend metadata.
3. Runs the backend-specific external dump command (`sqlite3`, `mysqldump` or `pg_dump` as configured by the adapter).
4. Streams command output into the backup file and checks process status.
5. Removes partial backup output on cancellation/failure.

Application-level restore:

1. Reads the KRecipes header, schema version and backend name.
2. Rejects a backup from a newer schema version.
3. Rejects a backup whose backend differs from the currently configured backend.
4. Runs the backend-specific restore command (`sqlite3`, `mysql` or `psql`).

The standalone `scripts/backup_*.sh` files are MySQL-specific `mysqldump` wrappers and provide full database, data-only and structure-only variants.

### 7.3 Seed data and SQLite 2-to-3 conversion

`RecipeDB::initializeData()` loads a locale-specific SQL seed file, falling back to `data/data-en_US.sql`. `QSqlRecipeDB::initializeData()` wraps the base initialization in a transaction.

SQLite 2-to-3 conversion is a separate file-format conversion path, not the `db_info` schema migration sequence. The GUI converter dumps the old database with `sqlite`, pipes it into `sqlite3` to produce `<file>.new`, copies the original to `<file>.sqlite2`, replaces the original with the new file and removes the temporary file after success. A standalone shell script implements a similar dump/import/rename flow.

No conversion was executed and no existing database file was accessed.

## 8. Data-handling risk findings

| ID | Status | Finding | Source-backed implication |
|---|---|---|---|
| `RISK-0009` | `CONFIRMED` code path; data-loss outcome `INFERRED` if rows exist | The `0.95` migration drops and recreates `ingredient_weights` without copying existing rows in SQLite, MySQL and PostgreSQL implementations. | Existing weight-conversion records would not be preserved by the visible migration statements. The reason for this reset is not explained by the inspected changelog. |
| `RISK-0010` | `CONFIRMED` code observations; operational impact `INFERRED` | Migration transaction coverage and SQL error propagation are inconsistent. `checkIntegrity()` invokes a `void` migration function and returns success without a migration result. | An error in a migration step may not be surfaced as a single failed migration result; actual engine behavior and consequences are unverified. |
| `RISK-0011` | `CONFIRMED` DDL observation; data-integrity impact `INFERRED` | The inspected table definitions contain ID relationships and indexes but no SQL foreign-key declarations; several association tables have no declared composite primary/unique key. | Referential consistency depends substantially on application code and historical database contents; orphan/duplicate incidence is `UNKNOWN`. |
| `RISK-0012` | `CONFIRMED` initialization order; migration-bypass consequence `INFERRED` | `checkIntegrity()` creates missing tables before reading `db_info.ver`; creating `db_info` inserts the current `latestDBVersion()` value (`0.97`). | A legacy database missing `db_info` but retaining older tables may be treated as current and skip required migrations. Whether such databases exist is `UNKNOWN`. |

Additional source anomalies and open compatibility questions are listed in Section 10. Risks do not imply that a real database has been examined or found damaged.

## 9. Claims and status

- `CONFIRMED` — the pinned source defines the `Recipe` aggregate and associated data-block types described above.
- `CONFIRMED` — `RecipeDB`, `QSqlRecipeDB` and three concrete SQL adapters are present; the factory selects among the adapters.
- `CONFIRMED` — the current source schema version is `0.97`, with `db_info` version metadata.
- `CONFIRMED` — the inspected current DDL declares 21 tables and uses ID columns/indexes to represent associations.
- `CONFIRMED` — the inspected `createTable()` implementations do not include SQL foreign-key clauses.
- `CONFIRMED` — each backend's `0.95` migration drops and recreates `ingredient_weights` without a visible copy operation.
- `CONFIRMED` — `checkIntegrity()` creates missing tables before reading `db_info.ver`, and the `db_info` table definition seeds the current schema version.
- `INFERRED` — application-level relationships in the ER diagram follow from DDL column names and the source's save/load queries.
- `INFERRED` — existing rows in `ingredient_weights` would be lost if the `0.95` migration executes against a database containing those rows.
- `INFERRED` — inconsistent transaction/error handling increases migration recovery risk.
- `INFERRED` — a legacy database missing `db_info` may be marked as schema `0.97` before its older remaining tables are ported.
- `UNKNOWN` — the structure, contents, server/version, constraints and integrity state of any real KRecipes database.
- `UNKNOWN` — whether the in-memory `Recipe::properties` collection has a complete persistence path in all workflows.
- `UNKNOWN` — whether the backend-specific DDL anomalies are accepted by the historical database engines and SQL modes.
- `UNKNOWN` — whether backups/restores and each migration complete successfully on representative historical databases.
- `UNKNOWN` — whether out-of-band constraints or triggers exist in databases created or modified outside the inspected code.

## 10. Open questions

1. What are the exact schema snapshots and application versions associated with real historical KRecipes database files, if any become available under an approved handling plan?
2. Was the `0.95` `ingredient_weights` reset intentional, and was any external export/re-import path expected to preserve weight records?
3. Which MySQL, PostgreSQL and SQLite engine versions were used for the last supported releases, and do they accept every literal DDL statement in this baseline?
4. Is PostgreSQL's `TEXT` photo storage byte-for-byte equivalent to SQLite/MySQL BLOB storage in the application conversion methods?
5. Are `yield_types` MySQL identifiers intentionally single-quoted, or is this an unverified schema-generation defect?
6. Does any historical installation contain foreign keys, unique constraints, triggers or indexes not declared by the application `createTable()` methods?
7. Does `Recipe::properties` have a persistence role beyond ingredient property lookup/display?
8. Can each migration be safely interrupted and resumed for each backend/version, and what rollback/backup procedure was historically expected?
9. Are there legacy installations where `db_info` is absent while older schema tables remain, causing the `checkIntegrity()` bootstrap order to seed version `0.97` before migration? The control flow is source-confirmed; incidence is unknown.
10. How does the runtime report a partially failed migration when individual `exec()` calls fail but later version metadata updates continue?

## 11. Implications for preservation and future review

- Preserve all three backend implementations and their historical migration logic unchanged as part of the As-Is baseline.
- Treat the `0.95` `ingredient_weights` reset as a critical item for any future database-compatibility assessment.
- Do not use a real recipe database for characterization without a separate authorization and privacy/sanitization plan.
- If a database sample is later approved, use a copy, retain an untouched original, record its source/schema version and checksum, and validate migrations against synthetic or explicitly sanitized data in an isolated environment.
- Do not infer a replacement schema, database choice, migration sequence or repair strategy from this AAR. Such proposals belong in an ADR after G1 review.

## 12. Review state

`AAR-0003` is `DRAFT INPUT`. It does not accept the As-Is baseline, change G1/G2/G3/G4, authorize database access, or permit source modification, migration, import or redistribution.

No code, database, SQL statement, backup/restore command, conversion, build or test was executed for this record.
