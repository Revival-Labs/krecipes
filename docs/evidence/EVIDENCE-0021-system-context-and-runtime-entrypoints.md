# EVIDENCE-0021 — System Context and Runtime Entry Points

- **Evidence ID:** `EVIDENCE-0021`
- **Type:** `SOURCE_CODE / ARCHITECTURE / EXTERNAL_INTERFACE / BUILD / DOCUMENTATION`
- **Status:** `CAPTURED — STATIC READ-ONLY INSPECTION`
- **Capture date:** `2026-12-13`
- **Responsible person/tool:** AI assistant using the read-only GitHub connector; no source files were executed or modified.
- **Canonical source:** KDE Invent KRecipes — <https://invent.kde.org/unmaintained/krecipes>
- **Exact clone URL recorded by owner:** <https://invent.kde.org/unmaintained/krecipes.git>
- **Immutable revision:** `master` commit `d67998d70c2544d4d869b636558d9283215757ad`
- **Root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Preservation capture:** `20261213T123713Z`; see [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md).
- **Related AAR:** [AAR-0006 — System Context and Component As-Is Architecture](../aar/AAR-0006-system-context-and-component-architecture.md).
- **Related AAR/evidence:** [AAR-0001](../aar/AAR-0001-build-system-and-dependencies.md), [AAR-0002](../aar/AAR-0002-source-tree-and-component-map.md), [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md), [AAR-0004](../aar/AAR-0004-user-workflows-and-import-export-formats.md), [AAR-0005](../aar/AAR-0005-test-and-historical-project-inventory.md), [EVIDENCE-0015](EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0017](EVIDENCE-0017-source-tree-and-component-boundaries.md), [EVIDENCE-0018](EVIDENCE-0018-recipe-data-model-and-persistence.md), [EVIDENCE-0019](EVIDENCE-0019-user-workflows-and-import-export-formats.md).

## 1. Source identity and inspection scope

The canonical source revision is the owner-captured KDE Invent `master` commit/tree above. The line-level public source view used for this record was the `KDE/krecipes` GitHub reference copy at the same immutable commit and root tree. Existing source-identity records establish equality for this exact `master` snapshot only; broader refs/history equivalence is not claimed.

The inspection was restricted to source and documentation text relevant to application launch, window/view composition, backend selection, database connectivity, D-Bus interface declaration/registration, build grouping, desktop integration, and the user-facing product label. The source files were fetched read-only at the immutable commit. No source tree or release artifact was imported into this repository.

## 2. Direct observations

1. The desktop entry launches `krecipes` and labels the application “Cooking Book”; it registers as a KDE/Qt application and points to the KRecipes handbook. This documents product presentation, not a formal user persona.
2. `main()` registers an `ElementList` Qt metatype and the `--convert-sqlite3` option, calls `KUniqueApplication::start()`, supports KDE session restoration, otherwise creates the `Krecipes` window, and enters the application event loop.
3. `Krecipes` is a `KXmlGuiWindow`; its constructor creates `KrecipesView` and sets it as the central widget. It wires view signals to window status/caption and action updates.
4. `KrecipesView` registers a generated D-Bus adaptor at session-bus object path `/Krecipes`, invokes the setup wizard, initializes its database, and constructs navigation/panel UI. Its header declares recipe, shopping, diet, matcher, ingredient, property, unit, category, author, and preparation-method panels and exposes a `RecipeDB*`.
5. The setup path reads KDE configuration and passes a database type and connection settings to `RecipeDB::createDatabase()`. The factory selects `LiteRecipeDB`, `MySQLRecipeDB`, or `PSqlRecipeDB` for `SQLite`, `MySQL`, or `PostgreSQL` respectively.
6. `QSqlRecipeDB` chooses a built-in Qt SQL driver or a named driver plugin, assigns database name/user/password/host/optional port, and opens the connection. The source supports remote host/port configuration for server backends; it does not identify any actual endpoint.
7. Each `RecipeDB` object constructs a generated D-Bus adaptor and registers object path `/KrecipesDB` on the session bus.
+8. The `org.kde.krecipes` XML interface declares `currentDatabase()`, `reload()`, and `exportRecipes(int-list)`. The inspected `KrecipesView::currentDatabase()` implementation returns an empty string and retains an old commented DCOP reference.
9. The `org.kde.krecipesdb` XML interface declares `backupdb(filename) -> bool` and `emptyData()`.
10. `src/CMakeLists.txt` generates both D-Bus adaptors, compiles the functional source groups into static `krecipescommon`, links that library into `krecipes`, and conditionally builds `nukedb` as another executable.
11. The source README documents the KDE4/Qt4 application, external SQL client programs for backup/conversion, and historical build/test setup instructions. AAR-0003 and AAR-0004 provide the backend utility and print/import/export details.

## 3. Immutable source locations

All source links are pinned to commit `d67998d70c2544d4d869b636558d9283215757ad`.

### Application bootstrap and desktop identity

- [`src/main.cpp` — Qt type/command-line setup and application startup](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/main.cpp#L29-L96).
- [`src/krecipes.desktop` — launch command, application category and “Cooking Book” label](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes.desktop#L49-L54).
- [`README` — KDE4/Qt4 requirement and SQL client program dependencies](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L1-L14).

### Window, view, configuration, and database initialization

- [`src/krecipes.cpp` — main-window/view composition and settings](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes.cpp#L75-L105).
- [`src/krecipesview.h` — panel enum, database pointer, public operations and view interface](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.h#L54-L122).
- [`src/krecipesview.cpp` — D-Bus object registration, setup, database initialization and view creation](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L55-L103).
- [`src/krecipesview.cpp` — UI panel and action construction](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L109-L257).
- [`src/krecipesview.cpp` — setup assistant and server information path](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L895-L963).
- [`src/krecipesview.cpp` — configured backend selection and connection call](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L1185-L1204).
- [`src/krecipesview.cpp` — `currentDatabase()` returns an empty string](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L1286-L1290).

### Persistence and SQL connections

- [`src/backends/recipedb.cpp` — D-Bus object registration and backend factory](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L61-L71), [`factory`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L99-L142).
- [`src/backends/recipedb.h` — database API, CRUD operations, backup/restore, models, transactions and database creation](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.h#L50-L120).
- [`src/backends/qsqlrecipedb.cpp` — Qt SQL driver selection and connection settings](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L75-L147).
- [`src/backends/SQLite/literecipedb.h`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/SQLite/literecipedb.h#L12-L54), [`src/backends/MySQL/mysqlrecipedb.h`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/MySQL/mysqlrecipedb.h#L13-L60), and [`src/backends/PostgreSQL/psqlrecipedb.h`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/PostgreSQL/psqlrecipedb.h#L13-L66) define backend adapters and driver IDs.

### D-Bus interfaces and build composition

- [`src/org.kde.krecipes.xml` — application view interface](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/org.kde.krecipes.xml).
- [`src/backends/org.kde.krecipesdb.xml` — persistence interface](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/org.kde.krecipesdb.xml).
- [`src/CMakeLists.txt` — common static library membership and linked groups](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L294-L317).
- [`src/CMakeLists.txt` — optional NukeDB and main executable/D-Bus adaptor targets](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L411-L463).

### Existing related investigations

- [AAR-0002 / EVIDENCE-0017](../aar/AAR-0002-source-tree-and-component-map.md) cover directory groupings, logical component relationships, deprecated paths, model coupling, and worker thread.
- [AAR-0003 / EVIDENCE-0018](../aar/AAR-0003-data-model-and-persistence.md) cover SQL backends, schema, backup/restore tools, and SQLite conversion.
- [AAR-0004 / EVIDENCE-0019](../aar/AAR-0004-user-workflows-and-import-export-formats.md) cover handbook workflows, UI flows, import/export formats, and the XSLT print path.
- [AAR-0001 / EVIDENCE-0015](../aar/AAR-0001-build-system-and-dependencies.md) cover the KDE/Qt, SQL driver, WebKit, XML/XSLT, and external utility dependency surface.

## 4. Claim classification

| Claim | Status | Direct observation / limit |
|---|---|---|
| The source is pinned to the canonical KDE Invent `master` commit/tree above. | `CONFIRMED` | Captured by the owner; commit/tree and preservation scope are in EVIDENCE-0013. |
| A user-facing desktop executable named `krecipes` exists in the source build. | `CONFIRMED` | Desktop entry and CMake application target. |
| “Cooking Book” is the formal product audience/persona. | `INFERRED` | It is the desktop file's generic name; a formal persona specification is absent. |
| KRecipes uses one central window/view and a linked static common library. | `CONFIRMED` | Constructor composition and CMake target declarations. |
| The UI/domain/database directories are independent processes/services. | `CONTRADICTED` | The code is compiled into `krecipescommon` and linked into the desktop executable. |
| SQLite, MySQL and PostgreSQL code paths exist. | `CONFIRMED` | Factory and backend adapter declarations; actual backend selection is unknown. |
| The MySQL/PostgreSQL server is remote in a particular deployment. | `UNKNOWN` | Host/port settings exist, but no active endpoint or deployment evidence was inspected. |
| KRecipes registers session-bus object paths `/Krecipes` and `/KrecipesDB`. | `CONFIRMED` | Constructor code calls `registerObject()` for both paths. |
| Third-party programs call the registered D-Bus methods. | `UNKNOWN` | No caller or runtime trace was observed. |
| `currentDatabase()` returns an active database name. | `CONTRADICTED` | The inspected implementation returns an empty string. |
| The `emptyData()` D-Bus method is successfully reachable from another process. | `UNKNOWN` | Interface and object registration exist; caller, service name and policy are unknown. |
| An HTTP service is a required runtime dependency. | `UNKNOWN` | No such dependency is established by this focused review; no exhaustive network audit was performed. |

## 5. Limitations and chain of custody

- All source locators refer to the exact immutable commit above. The public GitHub source view was used because its `master` commit and root tree matched the owner-captured canonical KDE Invent snapshot. It remains a reference copy.
- Existing EVIDENCE-0013 and EVIDENCE-0014 contain preservation/capture integrity and tree identity observations; no new source bundle was created by this task.
- No source files, private bundles, databases, recipe collections, credential stores, or test fixture/config payloads were copied into this evidence record.
- No application, test, script, build configuration, SQL client, database, D-Bus method, or print operation was run.
- Source references prove declarations and code paths, not successful runtime interactions or the existence of external callers.
- The service name, D-Bus policy, active DB endpoint, installed SQL driver set, and print destination remain `UNKNOWN`.

## 6. Related risk

The registered persistence interface includes `emptyData()`, an operation capable of clearing data by its name and implementation contract. Actual external invocation and access policy are not established. This is tracked as an interface-review uncertainty in `RISK-0015`; it is not asserted to be a confirmed vulnerability.
