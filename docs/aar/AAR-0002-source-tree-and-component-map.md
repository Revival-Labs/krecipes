# AAR-0002 — Source Tree and Logical Component Map

- **Record ID:** `AAR-0002`
- **Concern:** Source-tree inventory, build grouping, logical component map, coupling, and unresolved dependency relationships
- **Record status:** `ACCEPTED` — accepted by the Human Project Owner for the bounded, static-source As-Is baseline; limitations remain part of the accepted record.
- **Project:** KRecipes Revival
- **Author:** AI assistant (preparer; not the human reviewer)
- **Created:** `2026-12-13`
- **Updated:** `2026-12-13` (KRE-017 review submission)
- **Human reviewer / approval:** Nikolay Iankovich (`NYankovich`; self-identified Human Project Owner; GitHub account-to-person linkage not independently verified); Explicit written owner approval in the project conversation dated `2026-12-13`; this repository record is the durable decision record. No external GitHub comment URL was supplied.
- **Baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Source capture:** `20261213T123713Z`; private bundle and capture evidence are recorded in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).
- **Primary evidence:** [EVIDENCE-0017](../evidence/EVIDENCE-0017-source-tree-and-component-boundaries.md)
- **Related records:** [AAR-0001 — Build System and Dependency Surface](AAR-0001-build-system-and-dependencies.md), [dependency inventory](../provenance/dependency-inventory.md), [source manifest](../provenance/source-manifest.md).
- **Open questions:** [KRE-017 Unresolved Question Register](../governance/unresolved-question-register.md), especially `UQ-ARCH-009`; selected component classifications remain `INFERRED`, not independent runtime boundaries.

## Purpose and scope

This record maps the preserved source tree and describes source-supported logical components and their observed dependencies. It is an As-Is investigation input, not a target architecture.

The source was inspected read-only at the immutable revision above. The GitHub reference copy was used as a readable source view only after its `master` commit and root tree were confirmed identical to the captured KDE Invent `master` snapshot. The canonical source locator remains KDE Invent.

No project code, scripts, CMake configuration, generators, build tools, binaries, or tests were executed. No dependencies were installed. No claim is made that the source configures, builds, or runs on a current system.

## Claim vocabulary

- `CONFIRMED` — directly visible in the pinned source tree or its build declarations.
- `INFERRED` — a useful logical grouping supported by class relationships and call sites, but not declared as an independent runtime unit.
- `UNKNOWN` — not established by the read-only inspection.
- `HYPOTHESIS` and `CONTRADICTED` are reserved for later findings where applicable.

## Source tree at a glance

The pinned recursive Git tree contains **615 file blobs** and **650 recursive tree entries** including directories. The count is for the exact `master` snapshot, not the complete Git history or every preserved ref.

| Path | File blobs | Observed content / role |
|---|---:|---|
| Repository root | 11 | Project metadata (`AUTHORS`, `BUGS`, `ChangeLog`, `README`, `TODO`, `KRAZY`, release/build notes), root `CMakeLists.txt`, and license texts. |
| `src/` | 449 | Application, domain/data structures, persistence, UI, format conversion, models, helpers, tests and optional utility. |
| `data/` | 10 | SQL seed file, USDA-style ingredient/property/unit/weight lookup data, and sample KreML recipe files. |
| `database_design/` | 1 | Historical database design changelog. |
| `doc/` | 61 | DocBook handbook, handbook screenshots/icons, and its CMake entry. |
| `icons/` | 38 | KDE action and MIME icons plus installation CMake file. |
| `layouts/` | 21 | XSL, CSS, PNG and GIF print/export layouts. |
| `mimetypes/` | 3 | MIME XML, message-generation helper and CMake integration. |
| `pics/` | 16 | Application artwork and Qt resource collection. |
| `scripts/` | 5 | Historical Perl/shell helper scripts for tests, backups and SQLite conversion. |

### `src/` directory map

| Path | File blobs | Main contents |
|---|---:|---|
| `src/` root | 30 | `main.cpp`, `krecipes.*`, `krecipesview.*`, application metadata/resources, SQLite converter, calculations and splash screen. |
| `src/actionshandlers/` | 22 | Recipe and element action handlers, including legacy handlers noted below. |
| `src/api_v2_design/` | 3 | API redesign notes and design headers; not listed as a compiled source group in `src/CMakeLists.txt`. |
| `src/backends/` | 20 | `RecipeDB`, SQL abstraction, SQLite/MySQL/PostgreSQL adapters, database helpers, USDA data loaders and D-Bus XML. |
| `src/datablocks/` | 40 | Recipe, ingredient, element, category, unit, quantity, rating, weight and list/value types. |
| `src/dialogs/` | 146 | Setup, recipe editing/viewing, data administration, preferences, shopping/diet and conversion dialogs. |
| `src/dtos/` | 6 | `KreElement`, `KreIngredient` and `KreIngHeader` transfer/value types. |
| `src/exporters/` | 22 | Base exporter and format-specific output implementations. |
| `src/importers/` | 18 | Base importer and format-specific parsers/importers, including database-to-database import. |
| `src/mockups/` | 5 | UI mockup `.ui` files; not listed in the compiled source groups. |
| `src/models/` | 6 | Ingredient/header Qt models and a single-column proxy model. |
| `src/nukedb/` | 7 | Optional NukeDB utility sources and UI. |
| `src/tests/` | 46 | Import/export, database, data-block and UI test sources/fixtures. |
| `src/threadedqueries/` | 2 | Author-list database query thread. |
| `src/validators/` | 4 | Mixed-number and mixed-number-range validators. |
| `src/widgets/` | 72 | Reusable controls, list widgets, input controls, menu/panel and legacy list views. |

Counts are recursive blob counts under each directory. They are not CMake target counts and do not imply independent runtime modules.

## Build grouping versus runtime composition

### Confirmed build topology

The root CMake project requires KDE4 and adds `src`, `icons`, `pics`, `data`, `layouts`, `mimetypes` and `doc`. `src/CMakeLists.txt` groups many source paths into variables, then places the DTOs, all three database adapters, database implementation, models, importers, exporters, data blocks, threaded query, validators, action handlers, widgets, dialogs and helper classes into one static library named `krecipescommon`.

The main `krecipes` executable links that library. The conditional `nukedb` executable also links it when `BUILD_NUKEDB` is enabled. Tests are separate test executables/targets and link the common library. This is a compilation/linkage fact; it does not prove that the grouped directories are independent runtime components.

```mermaid
flowchart TB
    CMake["Root CMake project"] --> Common["Static library: krecipescommon"]
    Common --> Dtos["DTO source group"]
    Common --> Persistence["RecipeDB / SQL backends"]
    Common --> Models["Qt models"]
    Common --> Domain["Data blocks"]
    Common --> Importers["Importers"]
    Common --> Exporters["Exporters"]
    Common --> Threaded["Threaded queries"]
    Common --> Validators["Validators"]
    Common --> Actions["Action handlers"]
    Common --> Widgets["Widgets"]
    Common --> Dialogs["Dialogs"]
    Common --> Helpers["Other common helpers"]
    App["Executable: krecipes"] --> Common
    Optional["Optional executable: nukedb"] --> Common
    Tests["Test targets"] --> Common
```

`src/api_v2_design/` and `src/mockups/` are present in the tree but are not named in the observed `src/CMakeLists.txt` source groups. Their presence is not evidence that they are compiled into the application.

### Inferred in-process logical components

The following diagram represents observed code-level collaborations, not separately deployed services or a mandated layer architecture.

```mermaid
flowchart TB
    Main["main.cpp"] --> Window["Krecipes main window"]
    Window --> View["KrecipesView"]
    View --> UI["Dialogs and widgets"]
    View --> Actions["Action handlers"]
    View --> DB["RecipeDB API"]
    UI --> DB
    Actions --> DB
    DB --> SQL["QSqlRecipeDB"]
    SQL --> SQLite["SQLite adapter"]
    SQL --> MySQL["MySQL adapter"]
    SQL --> PostgreSQL["PostgreSQL adapter"]
    DB --> Models["Ingredient/header models"]
    Models --> DB
    DB --> Samples["KreImporter for bundled sample recipes"]
    Samples --> DB
    Importers["Format importers"] --> DB
    Exporters["Format exporters"] --> DB
    DB --> Domain["Datablocks and recipe values"]
    Importers --> Domain
    Exporters --> Domain
    Helpers["USDA loaders, validators, calculators"] --> Domain
```

Arrows indicate observed references, method parameters, object construction or signal/slot relationships. The graph deliberately shows the `RecipeDB`/importer and database/model feedback relationships; it must not be interpreted as a complete call graph or as a claim that every possible interaction is shown.

## Component catalog

| Logical component | Status | Source locations | Evidence-backed responsibility and boundary |
|---|---|---|---|
| Application entry and main window | `CONFIRMED` | `src/main.cpp`, `src/krecipes.h`, `src/krecipes.cpp`, `src/kresplashscreen.*` | `main()` registers types/options, starts the KDE unique application and creates `Krecipes`. `Krecipes` is a `KXmlGuiWindow`, creates `KrecipesView` as its central widget and wires view signals to window actions/status. This is the application shell, not a separate service. |
| Main application view/orchestrator | `CONFIRMED` | `src/krecipesview.h`, `src/krecipesview.cpp` | `KrecipesView` owns/references the active `RecipeDB*`, panels/dialogs, panel state and action routing. Its header directly includes `BaseImporter`, `RecipeDB` and `RecipeActionsHandler`; its implementation includes concrete dialogs, widgets and action handlers. It is the central UI coordinator and a high-coupling point. |
| Dialog and widget presentation | `INFERRED` | `src/dialogs/`, `src/widgets/` | Dialogs cover recipe editing/viewing, setup, data maintenance, shopping, diet, import and preferences. Widgets implement list controls, entry editors, selectors and panels. Many constructors or implementation files accept/use `RecipeDB*`; these are presentation units within the same application, not independent processes. |
| Action handling | `INFERRED` | `src/actionshandlers/` | Handler classes centralize menu/context actions for recipes and database elements. The newer `Kre*ActionsHandler` classes operate with list widgets and `RecipeDB*`. The directory also contains older handler classes explicitly marked for deprecation by CMake comments; see the legacy catalogue below. |
| Domain and value model | `CONFIRMED` | `src/datablocks/` | `Recipe` aggregates ingredient lists, categories/authors and related recipe data; `Ingredient`/`IngredientData`, `Element`, `Unit`, `Yield`, `Rating`, `Weight`, `MixedNumber` and list/tree classes represent in-memory values and relationships. The source documents an important semantic distinction: `Ingredient` represents a recipe ingredient entry, while `Element` is used for rows such as the ingredient catalogue. |
| Database API and persistence | `CONFIRMED` | `src/backends/recipedb.h`, `src/backends/recipedb.cpp`, `src/backends/qsqlrecipedb.h`, `src/backends/qsqlrecipedb.cpp` | `RecipeDB` is a `QObject`-based abstract API with load/create/modify/remove, search, backup/restore, transaction and progress/signal operations. `RecipeDB::createDatabase()` selects a concrete backend. `QSqlRecipeDB` implements shared SQL behavior and is extended by the backend classes. |
| Concrete database adapters | `CONFIRMED` | `src/backends/SQLite/`, `src/backends/MySQL/`, `src/backends/PostgreSQL/` | Concrete adapters implement database-specific connection, schema, versioning and backup/restore behavior. Their Qt SQL driver identifiers are declared in their headers. The adapter classes are linked into `krecipescommon`; they are not separately deployed services. |
| Import subsystem | `CONFIRMED` | `src/importers/` | `BaseImporter` defines parsing and import coordination. Format-specific subclasses parse KreML, RecipeML, Meal-Master, MasterCook, NYC and Rezkonv inputs; `KreDBImporter` handles another KRecipes database. Parsed `RecipeList`/category/unit data are ultimately imported through `RecipeDB*`. |
| Export subsystem | `CONFIRMED` | `src/exporters/` | `BaseExporter` loads selected recipe IDs through `RecipeDB*` or writes a supplied `RecipeList` to a stream. Subclasses generate KreML, RecipeML, CookML, Meal-Master, MX2, Rezkonv, HTML, HTML book, plain text and XSLT-based output. This is a code-level format boundary, not a separate export process. |
| Qt models | `CONFIRMED` | `src/models/` | Ingredient and header model classes retain a `RecipeDB*` and subscribe to database signals to update Qt item models/completion. The database implementation also creates/retains model instances. This is a bidirectional collaboration, not a clean one-way persistence boundary. |
| DTO/API-v2 transition | `CONFIRMED` with limits | `src/dtos/`, `src/models/`, `src/backends/recipedb.h`, `src/api_v2_design/` | DTO classes are compiled and appear in `RecipeDB` API-v2 signals consumed by models. The separate `api_v2_design` directory documents a proposed redesign and its known API issues; it is not included in the observed CMake source lists. Treat the transition as partial, not as a completed replacement API. |
| USDA lookup/enrichment | `CONFIRMED` | `src/backends/usda_*_data.*`, `data/abbrev.txt`, `data/weight.txt`, `data/*-data-en_US.txt`, `src/backends/recipedb.cpp` | Namespaced `USDA` loader functions provide ingredient, property, unit and preparation-method lookup data. `RecipeDB::importUSDADatabase()` consumes these data files to populate ingredient properties/weights. Data provenance/rights are separately tracked in KRE-008. |
| Numeric validation and calculation | `INFERRED` | `src/validators/`, `src/datablocks/mixednumber*`, `src/propertycalculator.*`, `src/shoppingcalculator.*`, `src/dialogs/conversiondialog.*` | Numeric/range validators support quantity input; domain and helper classes handle mixed numbers, recipe properties, conversions and shopping calculations. These are source-level functional groupings, not independent services. |
| Threaded author query | `CONFIRMED` | `src/threadedqueries/loadingauthorsthread.*` | A `QThread` subclass creates its own `RecipeDB` instance, connects, loads an author list, deletes the database instance and emits the result. It is a distinct execution path inside the process; thread-safety and connection lifetime behavior were not runtime-tested. |
| D-Bus integration | `CONFIRMED` | `src/org.kde.krecipes.xml`, `src/backends/org.kde.krecipesdb.xml`, generated adaptors referenced from `src/CMakeLists.txt`, `src/krecipesview.cpp`, `src/backends/recipedb.cpp` | Qt4 D-Bus adaptor generation exposes `KrecipesView` and `RecipeDB` objects on the session bus. The observed registration is performed by application objects; it does not establish a separately deployed KRecipes service. |
| Optional NukeDB tool | `CONFIRMED` | `src/nukedb/`, `src/CMakeLists.txt` | A database-population/development utility is built as a separate executable only under `if(BUILD_NUKEDB)`. The default option value is not declared in the inspected project files. |
| Tests | `CONFIRMED` | `src/tests/`, `src/CMakeLists.txt` | Test sources are grouped into import/export, datablock, database and UI sets. Test targets link `krecipescommon`; MySQL/PostgreSQL test flags are separate options defaulting to `OFF`. No tests were run for this record. |
| Static resources and external content | `CONFIRMED` | `data/`, `doc/`, `icons/`, `layouts/`, `mimetypes/`, `pics/`, `scripts/` | These directories hold bundled data, help, icons, print/export layouts, MIME integration, Qt resources and maintenance scripts. They are installed/consumed as resources or helper tooling rather than evidence of runtime service boundaries. |

## Selected source relationships

The following relationships are directly supported by declarations or call sites:

1. `main()` constructs the KDE application shell (`Krecipes`); `Krecipes` constructs `KrecipesView` and installs it as the central widget.
2. `KrecipesView` exposes a `RecipeDB*` and directly coordinates dialogs, widgets, actions and import/export flows.
3. `RecipeDB::createDatabase()` constructs `LiteRecipeDB`, `MySQLRecipeDB` or `PSqlRecipeDB` according to the selected backend.
4. `QSqlRecipeDB` derives from `RecipeDB`; the concrete SQL adapters derive from `QSqlRecipeDB`.
5. `BaseImporter::import(RecipeDB*)` writes parsed recipe data through the database API. `RecipeDB::importSamples()` uses `KreImporter` to load bundled sample recipes. This confirms bidirectional source-level coupling between persistence and import code; it is not proof of a circular header include.
6. `BaseExporter::exporter(..., RecipeDB*)` loads recipe content through the database interface; `writeStream()` can instead consume an in-memory `RecipeList`.
7. Ingredient/header models subscribe to `RecipeDB` signals; database implementation code owns/creates these model helpers. This is bidirectional database/model coupling.
8. The author loading thread creates a separate `RecipeDB` instance to perform its query.

## Namespace observations

- The inspected core application, database, domain, importer/exporter and UI classes are predominantly declared in the global namespace.
- The USDA lookup structures/functions are explicitly declared inside `namespace USDA`.
- Qt Designer wrapper declarations use the generated `Ui` namespace. These are UI-generation types, not an application-wide domain namespace.
- A complete namespace census across all 615 blobs was not performed. Any claim that no other namespace exists remains `UNKNOWN`.

## Legacy, deprecated and unfinished areas

This catalogue records markers and current source relationships only. It does not recommend removing or changing any code.

| Marker | Source location | Direct observation | Interpretation limit |
|---|---|---|---|
| CMake-deprecated action handlers | [`src/CMakeLists.txt:88`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L88); `src/actionshandlers/actionshandlerbase.*`; `src/actionshandlers/recipeactionshandler.*` | CMake comments that these classes are deprecated and should eventually be removed. | `RecipeActionsHandler` is also referenced by `KrecipesView`; the comment is not proof that the files are unused or safe to remove. |
| CMake-deprecated legacy list views | [`src/CMakeLists.txt:129-133`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L129-L133); `src/widgets/dblistviewbase.*`, `categorylistview.*`, `propertylistview.*`, `ingredientlistview.*` | CMake comments identify these as deprecated and name newer replacements (`KreGenericListWidget`, `KreCategoriesListWidget`, `KrePropertyListWidget`, `KreIngredientListWidget`). | `KreGenericListWidget` still includes `dblistviewbase.h` for compatibility, so the legacy base remains a compile-time dependency. |
| Deprecated range/quantity API | [`src/deprecated.h`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/deprecated.h#L12-L26); `src/datablocks/yield.h:34-39`; `src/datablocks/ingredient.h:37-75`; `src/datablocks/mixednumberrange.h:26-47`; `src/widgets/fractioninput.h:45-51` | Compatibility methods/fields using `amount` plus `amount_offset` are marked `KRECIPES_DEPRECATED`; newer range-oriented APIs are also present. | The `KRECIPES_DEPRECATED` macro only expands to the compiler attribute when `KRECIPES_DEPRECATED_WARNINGS` is defined. The corresponding definition is commented out in CMake. |
| Legacy RecipeDB signal API | `src/backends/recipedb.h:137-138`; `src/dtos/`; `src/models/` | API-v1 signals using `Element` are labelled deprecated in comments, alongside API-v2 signals using `KreIngredient`/`KreIngHeader`. | The design notes describe a partial transition; actual consumer coverage and compatibility behavior were not exhaustively traced. |
| Qt3 compatibility surface | `src/CMakeLists.txt`; multiple Qt3-era includes/types in UI and action handlers | `QT3_SUPPORT` and `QT3_SUPPORT_WARNINGS` are added; code still includes Qt3Support-era classes such as `Q3ValueList`, `Q3ListView` and `Q3PtrList`. | This is an observed compatibility surface, not a complete list of all Qt3 APIs or a removal plan. |
| Incomplete or deferred work | `src/dialogs/recipeinput/ingredientseditor.cpp`; `src/widgets/krepropertylistwidget.cpp`; `src/importers/recipemlimporter.cpp`; `src/importers/kreimporter.cpp`; `src/exporters/kreexporter.cpp`; `src/backends/recipedb.cpp`; `TODO` | Examples include explicit unfinished-class/TODO comments, a `TODO` implementation returning `0`, importer fields skipped with comments, and pending format/version handling. | This is a curated set of architecture-relevant examples, not an exhaustive whole-tree TODO/FIXME token inventory. The complete marker set remains `UNKNOWN`. |

The historical `src/api_v2_design/README` itself lists API concerns including integer database IDs, mutable data-block fields, the `Ingredient`/`Element` semantic mismatch, paging/model behavior, viewing unsaved recipes and `QLinkedList` use. These are upstream-authored design observations, not independently validated runtime defects. They are preserved as evidence of known design concerns, not accepted as a modernization plan.

### Selected TODO/FIXME locations

The following source markers are recorded as examples of unfinished or deferred behavior. They are not deletion requests and this list is not an exhaustive token scan:

- `src/dialogs/recipeinput/ingredientseditor.cpp:26` labels the class unfinished; line 487 leaves insertion of parsed ingredients into the model as a TODO.
- `src/widgets/krepropertylistwidget.cpp:48-50` leaves `elementCount()` as a TODO returning `0`; line 84 notes that property units cannot be edited.
- `src/importers/recipemlimporter.cpp:83-86, 106, 163-171, 282` leaves several RecipeML elements (including description, equipment, nutrition, notes and version) unhandled; line 212 also marks an optional/preparation attribute interaction as a FIXME.
- `src/importers/kreimporter.cpp:80` leaves format-version change handling as a TODO.
- `src/exporters/kreexporter.cpp:106` notes a possible QDom-based implementation; line 208 notes configurable numeric precision; line 306 records a `CategoryTree` deletion workaround.
- `src/backends/recipedb.h:189` questions whether a method belongs on the public database API.
- `src/widgets/kregenericlistwidget.h:15-17` retains the legacy `DBListViewBase` include as a compatibility dependency.


## Coupling, dependencies and unresolved cycles

### Confirmed coupling

- The UI coordinator, dialogs, widgets and action handlers pass or retain `RecipeDB*` directly. This indicates broad application-to-persistence coupling.
- `RecipeDB` implementation uses `KreImporter` for sample import, while importer API consumes `RecipeDB*`. This is a confirmed two-way source dependency between the persistence and import areas.
- Database implementation owns/creates model helpers while those models subscribe to database signals. This is a confirmed two-way database/model relationship.
- `BaseExporter` queries `RecipeDB` to load requested recipes; export code is not independent of persistence when used through its database API.
- `RecipeDB` API includes DTO and domain types directly, so the domain/API boundary is not isolated from persistence contracts.

### Unknowns

- A complete include graph, call graph, class-level dependency graph and cycle analysis across all source files was not generated.
- Other dependency cycles among dialogs, widgets, action handlers, models and domain types may exist; their presence/absence is `UNKNOWN`.
- The exact ownership/lifetime rules for every database, model, dialog and worker-thread object were not proven by this static review.
- It is `UNKNOWN` whether all older action/list-view implementations remain reachable from normal user workflows.
- No separate plugin contract or independently deployable component boundary is established by the inspected source; the exact set of runtime-loadable Qt SQL plugins is covered in AAR-0001.
- The runtime interactions of D-Bus objects, worker threads, import/export, and UI/database signals have not been executed or observed.

## Implications for the As-Is baseline

1. Describe KRecipes as a single KDE desktop application with an optional companion `nukedb` executable and external database-server options, not as a collection of independently deployed services.
2. Treat the directory structure and CMake source groups as useful maintenance boundaries, not as proof of clean architectural layers.
3. Record `RecipeDB` as a central API with substantial direct dependencies from UI, models, importers and exporters.
4. Retain the API-v1/API-v2 transition and deprecated Qt3/legacy widget paths as part of the observed baseline.
5. Keep all component boundaries provisional until a fuller class/call graph and runtime characterization are separately authorized and reviewed.

## Limitations and review state

This AAR is `ACCEPTED` as a bounded, evidence-linked source map at the pinned revision. The source map and component graph remain preliminary; no code was run, no CMake configure/build/test was performed, and no behavior was experimentally verified. See the [KRE-017 G1 review record](../governance/g1-baseline-review-KRE-017.md) for the accepted limitations.


## Human acceptance — G1

On `2026-12-13`, the Human Project Owner selected **ACCEPT WITH LIMITATIONS** for the six-record As-Is baseline. This AAR is accepted only as a static description of the exact source revision named in its metadata. Its claim classifications, unknowns, contradictions, provenance limitations and execution restrictions are unchanged.

Acceptance does not establish runtime behavior, successful build/test results, historical deployment facts, legal rights, or full-history equivalence. It does not authorize source import, redistribution, implementation, dependency installation, build/test execution, data access, migration, merge, or release. See [G1-REVIEW-KRE-017](../governance/g1-baseline-review-KRE-017.md).
