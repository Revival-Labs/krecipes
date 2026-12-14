# EVIDENCE-0022 — Data Ownership and Persistence Lifecycle

- **Evidence ID:** `EVIDENCE-0022`
- **Type:** `SOURCE_CODE / DATA_MODEL / PERSISTENCE / DATA_HANDLING / SECURITY_REVIEW`
- **Status:** `CAPTURED — STATIC SOURCE OBSERVATIONS`
- **Project:** KRecipes
- **Canonical source:** <https://invent.kde.org/unmaintained/krecipes>
- **Exact source commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Exact source tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Capture context:** Owner-recorded private KDE Invent preservation capture `20261213T123713Z`; baseline identity and private artifact digest are documented in [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md) and [the source manifest](../provenance/source-manifest.md).
- **Related record:** [AAR-0003 — Data and Persistence As-Is Architecture Record](../aar/AAR-0003-data-model-and-persistence.md)
- **Related evidence:** [EVIDENCE-0018 — Recipe Data Model and Persistence Inspection](EVIDENCE-0018-recipe-data-model-and-persistence.md), [EVIDENCE-0021 — System Context and Runtime Entry Points](EVIDENCE-0021-system-context-and-runtime-entrypoints.md)
- **Capture date:** `2026-12-13`
- **Responsible tool/process:** AI-assisted, read-only static inspection using the GitHub connector against the exact commit object/tree already matched to the canonical KDE Invent owner capture. No local upstream source checkout was created.
- **Integrity / locator:** Immutable source URLs below pin all observations to the captured commit. The owner-controlled private preservation bundle is not copied into this repository.

## Direct observations

### Database selection and connection lifecycle

1. `RecipeDB::createDatabase()` reads the `DBType` group to choose the backend and reads the `Server` group keys `Host`, `Username`, `Password`, `DBName`, `Port`, and `DBFile`. The source defaults the host to `localhost`, database name to `Krecipes`, and port to `0`; an empty file argument is resolved through the KRecipes application-data location and `DB_FILENAME`.
2. The factory selects `LiteRecipeDB`, `MySQLRecipeDB`, or `PSqlRecipeDB` and returns a `RecipeDB` abstraction. The SQLite implementation receives a file path; MySQL/PostgreSQL receive server connection fields.
3. `RecipeDB::connect()` is declared with `create_db=true` and `create_tables=true`. The common Qt SQL path resolves a driver/plugin, configures the connection, opens it, attempts backend database creation when the initial open fails and `create_db` is true, and invokes schema integrity checking when table creation/checking is enabled.
4. `KrecipesView::wizard()` records setup-assistant choices, including `initData` and `doUSDAImport`. These are optional setup paths, not evidence that every installation initializes or imports the same data.

### Seed/reference data initialization

1. `RecipeDB::initializeData()` searches for `data/data-<locale>.sql` and falls back to `data/data-en_US.sql`. Its source comment identifies sample data such as categories and units.
2. `QSqlRecipeDB::initializeData()` wraps the base SQL seed execution in a database transaction. `PSqlRecipeDB::initializeData()` additionally issues sequence `setval()` statements for units and categories after the common seed load.
3. The setup assistant can request an additional USDA import through `RecipeDB::importUSDADatabase()` on a separately created/connected database object.
4. The actual seed SQL contents and USDA data payload were not opened. Their exact dataset versions, provenance, licensing and row composition remain `UNKNOWN`.

### Backup format and backend dump commands

1. `RecipeDB::backup()` creates an output through `KFilterDev::deviceForFile(..., "application/x-gzip")`, writes three header lines (KRecipes application version, latest schema version and selected backend), and runs the adapter's `backupCommand()` through `KProcess` while streaming its output to the gzip device.
2. SQLite builds a command equivalent to `sqlite3 <database-file> .dump`. MySQL builds a `mysqldump -q` command with database, username, host and optional port. PostgreSQL builds a `pg_dump --inserts` command with database, username and optional port.
3. The backup method checks child-process completion/error state and removes the created output on cancellation/failure paths visible in the reviewed method. The method describes the operation as a complete backup.
4. No application-level encryption or cryptographic signature is visible in this backup construction path. Compression is not encryption. Actual filesystem/destination encryption, permissions and retention are `UNKNOWN`.

### Restore and target replacement

1. `RecipeDB::restore()` reads the first three header lines. It rejects a backup whose schema version is newer than `latestDBVersion()`, rejects a missing/invalid KRecipes header, and rejects a backend value different from the currently configured `DBType`.
2. After the external restore process is started, the method calls `empty()` on the current database before feeding the dump contents into the child process. The shared `QSqlRecipeDB::empty()` implementation used by SQLite and MySQL iterates over the database tables and issues `DROP TABLE`; PostgreSQL calls this implementation and additionally deletes rows from its listed sequence tables.
3. The GUI `Krecipes::restoreSlot()` shows a Continue/Cancel warning whose text states that restoring erases all data currently in the database.
4. If the user cancels after partial dump input, `RecipeDB::restore()` calls `empty()` again and then `checkIntegrity()`, recreating the schema without the partial dump data; the previous contents are not restored by this code path.
5. After a non-cancelled restore stream, `checkIntegrity()` is called. The static source does not establish successful restore behavior, rollback guarantees, data completeness, or compatibility for every backend/version combination.

### Credential configuration and MySQL command arguments

1. `MySQLServerPrefs::saveOptions()` writes the entered password to the KDE `Server` configuration group using `KConfigGroup::writeEntry("Password", ...)`.
2. `MySQLRecipeDB::backupCommand()` and `restoreCommand()` read that value and append it to their child command argument lists as `-p` concatenated with the password, for `mysqldump` and `mysql` respectively.
3. `KProcess` receives the command argument list. Whether command-line arguments are visible to other users/processes depends on the operating system and local process-visibility policy; those runtime controls were not inspected.
4. No configuration values, actual passwords, process environments or host process listings were read.

### SQLite 2-to-3 file conversion

1. `ConvertSQLite3::convert()` reads configurable paths for `sqlite` and `sqlite3`, runs an old-version dump piped to a new-version import into `<file>.new`, and checks the process results.
2. The code creates a non-colliding `<file>.sqlite2` backup name (numbered suffix if necessary), copies the original file there, copies `.new` over the original, and removes `.new` after successful replacement.
3. When original backup creation fails, the method aborts and reports that `.new` remains. If the replacement copy fails, it reports that `.new` can be moved manually. This is separate from the `db_info` logical schema migration path.

## Claim classification

- `CONFIRMED` — selected backend, database connection fields and factory mappings are visible in source.
- `CONFIRMED` — locale seed resolution/fallback, optional setup flags and database transaction wrapper are visible in source.
- `CONFIRMED` — gzip backup header and backend-specific external dump command construction are visible in source.
- `CONFIRMED` — restore checks the backup header/schema/backend, warns in the GUI, empties the selected target before loading, and recreates an empty schema after the explicit cancellation path.
- `CONFIRMED` — MySQL preferences save a password in the `Server` configuration group and the backup/restore child argument lists include `-p<password>`.
- `CONFIRMED` — SQLite 2-to-3 conversion uses `.new` and `.sqlite2` working/backup file paths.
- `INFERRED` — persisted recipe content, ratings, rater text, photos, backups and conversion copies can contain personal/private information.
- `INFERRED` — MySQL password process arguments may be visible on systems where local process inspection permits it.
- `UNKNOWN` — actual ownership, sharing, database-account permissions, tenant/user authorization and authenticated identity behind author/rater strings.
- `UNKNOWN` — at-rest protection and retention for KDE configuration, databases, backups and conversion artifacts.
- `UNKNOWN` — exact seed/USDA dataset provenance, version, content and licensing.
- `UNKNOWN` — real restore/migration success, rollback, backup completeness and compatibility across database server/client versions.

## Immutable source locations

All links below are pinned to commit `d67998d70c2544d4d869b636558d9283215757ad` at the canonical KDE Invent source locator:

- [RecipeDB factory and configuration fields](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L99-L141)
- [RecipeDB connection API defaults](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.h#L54-L72)
- [Qt SQL driver selection and connection opening](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L75-L167)
- [Setup wizard optional initialization and USDA import](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L895-L975)
- [Locale seed file selection and English fallback](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L422-L444)
- [Transactional seed initialization](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L280-L285)
- [Gzip backup and metadata header](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L276-L385)
- [SQLite dump and restore commands](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/SQLite/literecipedb.cpp#L42-L64)
- [MySQL backup/restore command arguments](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/MySQL/mysqlrecipedb.cpp#L51-L91)
- [PostgreSQL backup/restore command arguments](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/PostgreSQL/psqlrecipedb.cpp#L45-L77)
- [Restore header validation and destructive target replacement](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L446-L555)
- [Shared SQL backend `empty()` drops every listed table](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L3137-L3153)
- [PostgreSQL `empty()` delegates to shared table-drop logic and clears sequence rows](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/PostgreSQL/psqlrecipedb.cpp#L622-L634)
- [GUI restore warning and Continue/Cancel prompt](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes.cpp#L708-L735)
- [MySQL password configuration write](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/preferences/mysqlserverprefs.cpp#L81-L92)
- [SQLite 2-to-3 converter and working/backup files](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/convert_sqlite3.cpp#L39-L139)
- [Backend database table definitions and adapter differences](https://invent.kde.org/unmaintained/krecipes/-/tree/d67998d70c2544d4d869b636558d9283215757ad/src/backends)

## Limitations and handling

- Static source inspection only. No application, SQL, database, DB client, backup/restore utility, converter, script, build or test was executed.
- No real database, recipe collection, seed SQL contents, USDA payload, configuration file, password, backup archive or conversion artifact was opened.
- Canonical KDE Invent source is cited. The public GitHub reference copy was used only as a read-only transport for files at a commit/tree already matched to the owner-captured canonical snapshot; this does not assert equivalence of all refs/history.
- No external process-list, filesystem permission, encryption, server authentication or backup-retention review was performed.
- No data-loss outcome is asserted for an actual user database. The restore wipe/cancellation behavior and MySQL command argument construction are source observations; actual host exposure and incidents are unknown.
- Use synthetic data for any future tests. A sanitized real recipe collection requires a separate written authorization and a documented minimization, redaction, access, retention and deletion plan.
