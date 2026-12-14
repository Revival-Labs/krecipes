# EVIDENCE-0018 — Recipe Data Model and Persistence Source Inspection

- **Evidence ID:** `EVIDENCE-0018`
- **Type:** `SOURCE_CODE / DATA_MODEL / PERSISTENCE / MIGRATION`
- **Source:** KDE Invent KRecipes source, exposed through the readable GitHub reference copy after the exact `master` commit and tree were matched to the captured KDE Invent baseline.
- **Canonical source locator:** <https://invent.kde.org/unmaintained/krecipes>
- **Readable source view:** <https://github.com/KDE/krecipes>
- **Immutable revision:** commit `d67998d70c2544d4d869b636558d9283215757ad`
- **Tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Capture date:** `2026-12-13`
- **Responsible inspection tool:** GitHub read-only source connector; source files retrieved by immutable commit and path. Local repository snapshot used to identify the project documentation baseline.
- **Related work:** KRE-011
- **Related architecture record:** [AAR-0003 — Recipe Data Model and Persistence](../aar/AAR-0003-data-model-and-persistence.md)
- **Integrity / provenance:** The commit and tree are the same captured KDE Invent `master` identifiers recorded in [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md) and [EVIDENCE-0014](EVIDENCE-0014-kde-invent-file-level-license-inventory.md). The KRE-006 bundle remains in owner-controlled private storage; it is not copied into this repository.

## Direct observations

### In-memory model and API

1. `src/datablocks/recipe.h:26-55` defines `Recipe` with a recipe ID, yield, title, instructions, photo, ingredient list, category and author lists, preparation time, timestamps, ratings and an `IngredientPropertyList`.
2. `src/datablocks/ingredient.h:28-88` defines `IngredientData` with ingredient ID/name, amount and offset, unit, group, preparation methods and range helpers. `Ingredient` derives from `IngredientData` and adds a substitutes list.
3. `src/datablocks/element.h:22-48` defines a generic name/ID `Element`. `src/api_v2_design/README` explains that the historical data-block `Ingredient` represents an ingredient entry in a recipe, whereas `Element` had been used for an ingredient catalogue row. The same design notes describe a partial transition to `KreIngredient` and `KreIngHeader` DTOs.
4. `src/datablocks/unit.h`, `yield.h`, `weight.h`, `ingredientproperty.h`, `rating.h`, and `ratingcriteria.h` define the corresponding in-memory values and their fields/accessors.
5. `src/backends/recipedb.h` declares the abstract `RecipeDB` API, database factory, CRUD/load/merge/search methods, signals, model accessors, and transaction interface.

### Persistence interface and backend selection

1. `src/backends/recipedb.cpp` reports `latestDBVersion()` as `0.97`.
2. `RecipeDB::createDatabase()` selects `LiteRecipeDB`, `MySQLRecipeDB`, or `PSqlRecipeDB` according to the configured backend.
3. `QSqlRecipeDB` is the shared Qt SQL implementation. `QSqlRecipeDB::connect()` resolves a built-in driver or plugin, configures the connection, opens it, checks the schema version, and invokes `checkIntegrity()` when table creation/checking is requested.
4. The three backend `createTable()` methods define the current schema independently:
   - `src/backends/SQLite/literecipedb.cpp:71-165`
   - `src/backends/MySQL/mysqlrecipedb.cpp:100-178`
   - `src/backends/PostgreSQL/psqlrecipedb.cpp:81-165`
5. The inspected DDL encodes relationships with ID columns and indexes. No `FOREIGN KEY` clause was observed in the inspected `createTable()` definitions.

### Recipe persistence and transaction handling

1. `QSqlRecipeDB::saveRecipe()` in `src/backends/qsqlrecipedb.cpp:791-1099` writes the recipe row, photos, ingredient rows and substitutes, preparation-method links, category links, author links, ratings and rating-criterion links.
2. On recipe update, the implementation removes prior preparation-method links and ingredient-list rows for the recipe, then rebuilds those rows from the in-memory `Recipe`.
3. `QSqlRecipeDB` initializes its transaction-enable flag to `true`; its `transaction()` and `commit()` wrappers call the driver transaction methods only while that flag is enabled.
4. `saveRecipe()` begins and commits a transaction. It temporarily disables the wrapper while creating missing ingredient, ingredient-group and preparation-method catalogue entries, then re-enables it. The exact backend transaction behavior was not runtime-tested.
5. `QSqlRecipeDB::checkIntegrity()` creates missing tables, reads the database version, asks whether to port older schemas, and invokes the backend migration method. The method returns a boolean but the backend `portOldDatabases()` methods return `void`.
6. `checkIntegrity()` creates missing tables before reading the version. The `db_info` table DDL inserts `latestDBVersion()` when the table is created; a missing `db_info` table can therefore seed the current version before the older schema is evaluated. The effect on an actual legacy database is not known.
7. The migration implementations use transaction/commit calls for some, but not all, version steps. The reviewed routines contain no explicit rollback call.

### Schema and migration history

1. The schema version is stored in `db_info.ver`, with `generated_by` metadata. Current source declares version `0.97`.
2. SQLite, MySQL, and PostgreSQL have distinct `portOldDatabases(float)` implementations:
   - `src/backends/SQLite/literecipedb.cpp:216-930`
   - `src/backends/MySQL/mysqlrecipedb.cpp:236-604`
   - `src/backends/PostgreSQL/psqlrecipedb.cpp:250-523`
3. The starting-version handling differs: SQLite begins with the `< 0.5` path, MySQL with `< 0.3`, and PostgreSQL contains a `< 0.7` version marker before shared later version thresholds. The common SQL version reader treats an empty/unreadable version table as `0.2`; PostgreSQL overrides the reader and also falls back to `0.2`.
4. The `0.95` migration in all three backends drops `ingredient_weights` and calls `createTable("ingredient_weights")`. The inspected code does not copy existing rows before the drop.
5. Earlier migrations rebuild selected tables via `*_copy` tables and `DROP TABLE`, while some later migrations use `ALTER TABLE`. The individual migration blocks differ by backend.
6. `database_design/Changelog` records the 0.96-to-0.97 change as the adoption of UTF-8 by MySQL tables; the MySQL 0.97 migration iterates over tables and converts them to UTF-8.

### Backup, restore, initialization and conversion

1. `RecipeDB::backup()` creates a gzip-filtered output, writes application/schema/backend header lines, and runs the backend-provided external dump command. It checks the child process exit state and removes a partial backup on failure/cancellation.
2. `RecipeDB::restore()` checks the KRecipes backup header, schema version and backend identity before running the backend restore command.
3. `RecipeDB::initializeData()` loads `data/data-<locale>.sql`, falling back to `data/data-en_US.sql`; `QSqlRecipeDB::initializeData()` wraps the initialization call in a transaction.
4. `src/convert_sqlite3.cpp` and `scripts/convert_sqlite3.sh` implement a separate SQLite 2.x-to-3 conversion using `sqlite` dump output piped to `sqlite3`. The GUI converter creates a `.new` file, copies the original to a `.sqlite2` backup, replaces the original with the converted file, and removes `.new` after successful replacement.
5. `scripts/backup_database.sh`, `backup_data.sh`, and `backup_table_structure.sh` are standalone MySQL `mysqldump` wrappers with differing schema/data selections.

## Immutable source locations

All links below are pinned to commit `d67998d70c2544d4d869b636558d9283215757ad`:

- [Recipe model](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/recipe.h#L26-L55)
- [Ingredient and substitute model](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/ingredient.h#L28-L88)
- [Element model](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/element.h#L22-L48)
- [Unit model](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/unit.h)
- [Weight model](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/weight.h)
- [Property model](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/ingredientproperty.h)
- [Rating models](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/rating.h)
- [RecipeDB interface](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.h#L54-L245)
- [Shared SQL connection and transaction logic](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L75-L285)
- [Recipe save path](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L791-L1099)
- [Schema integrity and version gate](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L2307-L2395)
- [Backend `db_info` table creation and current-version seed](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/SQLite/literecipedb.cpp#L142-L145) (equivalent version-seed pattern is present in the MySQL and PostgreSQL DDL methods)
- [SQLite schema and migrations](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/SQLite/literecipedb.cpp#L71-L930)
- [MySQL schema and migrations](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/MySQL/mysqlrecipedb.cpp#L100-L604)
- [PostgreSQL schema and migrations](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/PostgreSQL/psqlrecipedb.cpp#L81-L523)
- [Backup and restore orchestration](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L276-L490)
- [Seed data initialization](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L422-L444)
- [SQLite 2-to-3 converter](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/convert_sqlite3.cpp#L39-L142)
- [Standalone backup and conversion scripts](https://invent.kde.org/unmaintained/krecipes/-/tree/d67998d70c2544d4d869b636558d9283215757ad/scripts)
- [Database schema changelog](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/database_design/Changelog)

## Limitations

- This is static source inspection only. No database was opened, created, modified, backed up, restored, or migrated.
- No SQL statement was executed; no database server, SQLite client, or database driver was installed or invoked.
- No application code, shell script, CMake configuration, build, or test was executed.
- DDL and queries establish declared columns and application-level references, not the actual structure or contents of any historical user database.
- The absence of foreign-key clauses is limited to the inspected backend `createTable()` definitions; no claim is made about out-of-band constraints in user databases.
- Backup/restore and migration success, rollback behavior, database-specific SQL compatibility, and data preservation are not runtime-verified.
- Any behavior not directly visible in the pinned source remains `UNKNOWN` or `INFERRED`, as identified in AAR-0003.
