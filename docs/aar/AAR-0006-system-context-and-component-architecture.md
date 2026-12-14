# AAR-0006 — System Context and Component As-Is Architecture

- **Record ID:** `AAR-0006`
- **Concern:** System context, actors, application lifecycle, logical components, runtime entry points and external interfaces
- **Record status:** `ACCEPTED` — accepted by the Human Project Owner for the bounded, static-source As-Is baseline; limitations remain part of the accepted record.
- **Project:** KRecipes Revival.
- **Canonical source:** KDE Invent `unmaintained/krecipes`.
- **Baseline:** `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Preservation capture:** `20261213T123713Z`; see [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).
- **Primary evidence:** [EVIDENCE-0021 — System Context and Runtime Entry Points](../evidence/EVIDENCE-0021-system-context-and-runtime-entrypoints.md).
- **Related evidence:** [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0017](../evidence/EVIDENCE-0017-source-tree-and-component-boundaries.md), [EVIDENCE-0018](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md), [EVIDENCE-0019](../evidence/EVIDENCE-0019-user-workflows-and-import-export-formats.md), [EVIDENCE-0020](../evidence/EVIDENCE-0020-test-fixtures-known-issues-history.md).
- **Related AARs:** [AAR-0001](AAR-0001-build-system-and-dependencies.md), [AAR-0002](AAR-0002-source-tree-and-component-map.md), [AAR-0003](AAR-0003-data-model-and-persistence.md), [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md), [AAR-0005](AAR-0005-test-and-historical-project-inventory.md).
- **Related issue:** `KRE-014`.
- **Author:** AI assistant (documentation preparer; not the human reviewer).
- **Created:** `2026-12-13`.
- **Updated:** `2026-12-13` (KRE-017 review and human G1 acceptance).
- **Human reviewer / approval:** Nikolay Iankovich (`NYankovich`; self-identified Human Project Owner; GitHub account-to-person linkage not independently verified); Explicit written owner approval in the project conversation dated `2026-12-13`; this repository record is the durable decision record. No external GitHub comment URL was supplied.
- **Open questions:** [KRE-017 Unresolved Question Register](../governance/unresolved-question-register.md), especially `UQ-ARCH-001`, `UQ-ARCH-002`, `UQ-ARCH-005`, `UQ-ARCH-009`, and `UQ-ARCH-010`.

## 1. Summary

At the pinned revision, KRecipes is a KDE 4 desktop application whose primary runtime entry point is the `krecipes` executable. The application uses KDE/Qt application and window facilities, a central `KrecipesView`, and one linked static library (`krecipescommon`) that contains most of the domain, persistence, UI, import/export, model, validation, and helper implementation. The source supports a single desktop-application boundary with substantial in-process coupling; it does not support describing the product as a set of independently deployed services.

The central `RecipeDB` API selects one of three persistence adapters: SQLite, MySQL, or PostgreSQL. SQLite is represented as a database file; MySQL and PostgreSQL connections accept host, port, database, and credential parameters. The application also interacts with the KDE session/configuration environment, the session D-Bus, the local filesystem, Qt SQL driver implementations, external database command-line utilities for backup/restore, and the platform print path.

The source identifies the primary product audience only indirectly through the “Cooking Book” desktop metadata and user-facing recipe workflows. A home cook or recipe keeper is therefore an `INFERRED` user persona, not a documented formal role. Exact user roles, external D-Bus clients, installed runtime dependencies, and successful runtime interactions are not established by this static review.

This record describes only the discovered system at the pinned baseline. It contains no target-state architecture or migration proposal.

## 2. Scope, baseline, and method

This AAR synthesizes the existing source-tree, data-model, workflow, build, and test investigations and adds a system-context view of their boundaries and relationships.

The canonical locator is KDE Invent. The source browser used for line-level inspection was the public `KDE/krecipes` reference copy at the same immutable `master` commit and root tree as the owner-captured KDE Invent revision. That matching commit/tree identity supports inspection of this exact snapshot; it does not establish equivalence of every ref, hidden object, unreachable object, or external payload. See [UPSTREAM.md](../../UPSTREAM.md), [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md), and [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md).

The review was read-only. The application, legacy helpers, CMake, tests, SQL clients, database drivers, databases, D-Bus calls, and print paths were not executed. No database or user recipe data was opened. The test-source inventory in AAR-0005 remains `NOT RUN`.

### Claim vocabulary

- `CONFIRMED` — directly declared or implemented in the pinned source/docs.
- `INFERRED` — a useful actor or logical boundary inferred from source and documented product purpose, but not declared as a formal role/component contract.
- `HYPOTHESIS` — a plausible interaction that requires further verification.
- `UNKNOWN` — not established by the available source evidence.
- `CONTRADICTED` — credible evidence conflicts and remains unresolved.

`SOURCE-CONFIRMED` does not mean `RUNTIME-VERIFIED`. Runtime interactions remain unverified unless explicitly stated otherwise.

## 3. System boundary

### 3.1 Inside the product boundary

| Element | Status | As-Is description |
|---|---|---|
| `krecipes` executable | `CONFIRMED` | Main KDE desktop executable. It owns application startup, session restoration, the main window, and the application event loop. |
| `Krecipes` main window | `CONFIRMED` | `KXmlGuiWindow` shell. It creates `KrecipesView` as its central widget and wires view signals to window actions, status text, and captions. |
| `KrecipesView` | `CONFIRMED` | Central UI coordinator. It exposes/retains the active `RecipeDB*`, builds navigation and panels, and routes actions to dialogs, widgets, handlers, and persistence. |
| `krecipescommon` | `CONFIRMED` | Static library linked into `krecipes`; it groups DTOs, domain/data blocks, database backends, models, importers, exporters, threaded queries, validators, action handlers, widgets, dialogs, and helpers. It is not a separately deployed runtime service. |
| Domain and data model | `CONFIRMED` | Recipe, ingredient, category, author, unit, yield, rating, property, weight, quantity, and collection values under `src/datablocks/` and `src/dtos/`. See AAR-0003. |
| Persistence API and adapters | `CONFIRMED` | `RecipeDB` abstract API, shared `QSqlRecipeDB` implementation, and SQLite/MySQL/PostgreSQL adapters. See AAR-0003. |
| UI, action, and Qt model groups | `CONFIRMED` as source/build groups; `INFERRED` as logical subcomponents | Dialogs, widgets, action handlers, ingredient/header models, and proxy model cooperate inside the same application. They are not independent processes. |
| Import/export groups | `CONFIRMED` as code groups | Format-specific importer and exporter classes are compiled into `krecipescommon` and are invoked by application workflows. They are not separate services. See AAR-0004. |
| Local helpers and resources | `CONFIRMED` | Validators, calculators, USDA lookup loaders, sample recipes, help, icons, print layouts, MIME metadata, and Qt resources. |

### 3.2 Outside the product boundary

| External system / actor | Status | Observed relationship and limit |
|---|---|---|
| KDE 4 / Qt 4 desktop environment | `CONFIRMED` | Supplies the application/window/session framework, configuration facilities, widgets, SQL abstraction, and print/web rendering dependencies declared by the source. Current availability is not established. |
| KDE session manager and unique-application environment | `CONFIRMED` | `main()` uses `KUniqueApplication::start()` and checks for session restoration. Actual session-manager behavior was not runtime-tested. |
| KDE session D-Bus | `CONFIRMED` | The application registers objects at `/Krecipes` and `/KrecipesDB` on the session bus. The XML contracts are described in section 7. A separately deployed D-Bus service is not established. |
| Qt SQL driver implementation | `CONFIRMED` | `QSqlRecipeDB` selects a built-in or plugin driver through Qt SQL. The exact installed driver set is `UNKNOWN`. |
| SQLite database file | `CONFIRMED` | SQLite adapter receives a file/database-name argument and stores the collection through the Qt SQL layer. The active path is configuration-dependent and not read. |
| MySQL / PostgreSQL database server | `CONFIRMED` | Backend adapters accept database, host, user, password, and optional port values. The setup path distinguishes remote configuration. Actual host, deployment location, network route, and server version are `UNKNOWN`. |
| Local filesystem | `CONFIRMED` | Used for application configuration, SQLite storage, recipe import/export files, backup files, bundled/install resources, and converter output. Exact per-user paths are configuration/platform-dependent. |
| External database client processes | `CONFIRMED` | Backend backup/restore paths invoke database client/dump commands; the README also documents client-program requirements. These are host tools, not KRecipes services. See AAR-0003. |
| Print environment | `CONFIRMED` as a source integration; runtime destination `UNKNOWN` | The application has print actions and an XSLT/WebKit-based rendering path. Actual print backend, device, and successful output were not tested. |
| External D-Bus caller | `UNKNOWN` | Interfaces and object registration exist, but no client inventory, caller identity, invocation trace, or access-policy review is available. |
| Network HTTP service / cloud API | `UNKNOWN` | No independently operated HTTP/API dependency is established by the reviewed startup, persistence, UI, and build-context evidence. This is not a claim that every source file was exhaustively searched for network activity. |

### 3.3 System-context diagram

```mermaid
flowchart LR
    User["End user / recipe keeper<br/>persona inferred"] -->|Desktop interaction| KDE["KDE 4 desktop and session"]
    KDE -->|Launch, unique-instance and session integration| App

    subgraph Boundary["KRecipes product boundary — one desktop application"]
        App["krecipes executable"] --> Window["Krecipes main window"]
        Window --> View["KrecipesView coordinator"]
        View --> Common["krecipescommon static library"]
        Common --> Domain["Domain / DTO data blocks"]
        Common --> UI["Dialogs, widgets and action handlers"]
        Common --> DB["RecipeDB API"]
        Common --> IO["Importers and exporters"]
        Common --> Models["Qt ingredient/header models"]
        DB --> Adapters["QSqlRecipeDB + backend adapters"]
        Common --> Helpers["Calculators, validators and bundled-data loaders"]
    end

    Adapters -->|Qt SQL driver| SQLite["SQLite file"]
    Adapters -->|Qt SQL driver; host/port config| MySQL["MySQL server"]
    Adapters -->|Qt SQL driver; host/port config| PostgreSQL["PostgreSQL server"]
    App -->|Read/write| FS["Local filesystem<br/>config, recipe files, backups, resources"]
    View -->|Register object path /Krecipes| Bus["KDE session D-Bus"]
    DB -->|Register object path /KrecipesDB| Bus
    Bus -.->|External caller unknown| Caller["Other process in the session"]
    App -->|Child process for DB backup/restore| DBTools["sqlite3 / mysqldump / pg_dump / mysql / psql"]
    App -->|XSLT / WebKit print path| Print["Platform print environment"]

    Nukedb["Optional nukedb utility<br/>separate executable"] --> Common
    Dev["Developer / tester"] --> Nukedb
```

**Diagram limits:** Solid lines denote relationships supported by source declarations/call sites. Dotted D-Bus caller relationship is deliberately marked unknown. The diagram does not claim that all backends or helper executables are present in one installation, that a database server is remote, or that print/D-Bus operations succeed at runtime. Tests and their targets are not part of the production runtime boundary.

## 4. Users and external actors

| Actor | Claim status | Evidence and interpretation limits |
|---|---|---|
| End user / recipe keeper / home cook | `INFERRED` | The desktop file describes KRecipes as a “Cooking Book”; the handbook and UI expose recipe collection, ingredient, nutrition, shopping, diet, category, and rating workflows. No formal persona definition, account model, or demographic is present. |
| Database setup/configuration operator | `INFERRED` | The first-run/setup assistant collects database type and, for server backends, host/client/database/user/password/port information and can configure permissions. The same person may be the end user; a separate administrator role is not defined. |
| KDE desktop/session environment | `CONFIRMED` | Launches/hosts the unique application and supplies configuration, session handling, and session D-Bus integration. |
| SQL database operator / server administrator | `INFERRED` | MySQL/PostgreSQL setup and permission code assumes a database/server and credentials. The product does not define a distinct operator persona or administrative workflow beyond setup. |
| External D-Bus consumer | `UNKNOWN` | D-Bus interfaces are declared and objects registered. Actual consumer programs and service-name usage are not identified. |
| Developer / tester | `CONFIRMED` for historical development utility context | README describes the optional `nukedb` as a development tool and documents test programs for testers/developers. This is not evidence of an ordinary end-user role. |
| Local file and print environment | `CONFIRMED` as integration boundary | File-based import/export/backup and print paths are present; specific devices and runtime results are unknown. |

No application login, multi-tenant identity, role/permission model for recipe users, or remote user-facing service boundary is established by this review. This means “not established,” not necessarily “does not exist.”

## 5. Application lifecycle and primary control flow

1. The KDE desktop entry invokes `krecipes`. The executable registers Qt/KRecipes metadata and command-line options, then calls `KUniqueApplication::start()`.
2. If the KDE session is being restored, `main()` uses the KRecipes restore path. Otherwise, `--convert-sqlite3` invokes the SQLite converter and exits; the normal path creates and shows a `Krecipes` main window and enters the Qt/KDE event loop.
3. `Krecipes` constructs `KrecipesView` and installs it as the central widget. The main window wires view events to window-level actions, captions, and status text.
4. `KrecipesView` registers its D-Bus adaptor, runs the setup wizard when configuration indicates setup is needed, initializes the configured database, and builds the navigation/panel UI.
5. `RecipeDB::createDatabase()` reads the `DBType`/`Server` configuration and selects a backend object. The SQL layer creates a named Qt SQL connection, sets database/user/password/host/port parameters, and opens it.
6. User actions are routed through the view, dialogs/widgets, and action handlers. Recipe/data changes are issued through `RecipeDB`; models listen to database signals and refresh their views.
7. Importers parse files or another KRecipes database and import through `RecipeDB`. Exporters read selected IDs through `RecipeDB` or consume an in-memory `RecipeList` and write the chosen output. Print uses a separate XSLT-based rendering path.

The sequence is source-supported, not observed in a running application. Setup state, current configuration, driver availability, database contents, and successful completion of each step are `UNKNOWN`.

## 6. Logical component architecture

### 6.1 Component collaboration diagram

```mermaid
flowchart TB
    Main["main.cpp / KDE application"] --> Shell["Krecipes main window"]
    Shell --> View["KrecipesView"]
    View --> Presentation["Dialogs and widgets"]
    View --> Actions["Action handlers"]
    View --> Config["KDE configuration and setup assistant"]
    View --> DB["RecipeDB API"]
    Presentation --> DB
    Actions --> DB

    Importers["Format and database importers"] --> Domain["Recipe / ingredient / element data blocks"]
    Importers --> DB
    Exporters["Format exporters"] --> Domain
    Exporters --> DB
    DB --> SQL["QSqlRecipeDB"]
    SQL --> SQLite["SQLite adapter"]
    SQL --> MySQL["MySQL adapter"]
    SQL --> PostgreSQL["PostgreSQL adapter"]
    DB <--> Models["Ingredient and header models"]
    DB --> SampleImport["KreImporter sample-data path"]
    SampleImport --> Domain
    Helpers["USDA loaders / validators / calculators"] --> Domain
```

The graph intentionally omits many class-level links. Its arrows represent source-level references, parameters, object construction, or signal/slot relationships, not a complete call graph. `RecipeDB`/importer and database/model feedback links are preserved because the source shows two-way coupling.

### 6.2 Component inventory

| Component | Status | Entry / principal source paths | Responsibility and relationship |
|---|---|---|---|
| Application bootstrap | `CONFIRMED` | `src/main.cpp` | Registers types/options, enforces KDE unique-application startup, restores a session or creates the main window, and offers the SQLite2-to-SQLite3 command-line mode. |
| Main window shell | `CONFIRMED` | `src/krecipes.h`, `src/krecipes.cpp` | KDE XML GUI window; creates central view; owns top-level menu/toolbar/status/actions and preferences integration. |
| Main view coordinator | `CONFIRMED` | `src/krecipesview.h`, `src/krecipesview.cpp` | Owns/references panel objects and the active `RecipeDB*`; runs setup/database initialization; routes UI activity and exposes selected public operations. It is a central coupling point. |
| Setup and configuration | `CONFIRMED` | `src/dialogs/setupassistant/`, `src/dialogs/preferences/`, `src/krecipesview.cpp`, `src/backends/recipedb.cpp` | Reads/writes KDE configuration groups, selects DB type, collects local/server connection settings, and initializes selected backend. Exact current user configuration is not inspected. |
| Presentation | `CONFIRMED` as source grouping; `INFERRED` as internal logical component | `src/dialogs/`, `src/widgets/` | Recipe edit/view/select, shopping, diet, matcher, ingredient/property/unit/category/author/preparation-method and preferences UI; embedded in the main process. |
| Action routing | `CONFIRMED` as source grouping; `INFERRED` as an architectural subcomponent | `src/actionshandlers/` | Implements recipe and catalogue actions and delegates operations to the database API and import/export classes. Legacy and newer handlers coexist. |
| Domain/value types | `CONFIRMED` | `src/datablocks/`, `src/dtos/` | In-memory recipe and related catalogue/value structures; details and persistence limitations are in AAR-0003. |
| Persistence API | `CONFIRMED` | `src/backends/recipedb.h`, `src/backends/recipedb.cpp` | Central abstract API for connection, CRUD, search, backup/restore, transactions, progress signals, data models and backend selection. |
| SQL base and adapters | `CONFIRMED` | `src/backends/qsqlrecipedb.*`, `src/backends/SQLite/`, `src/backends/MySQL/`, `src/backends/PostgreSQL/` | Shared Qt SQL behavior plus backend-specific connection, schema/version, ID, and database utility commands. Not separate KRecipes processes. |
| Import subsystem | `CONFIRMED` | `src/importers/` | File format parsers and KRecipes database importer; writes through the central persistence API. Format limits are in AAR-0004. |
| Export and print subsystem | `CONFIRMED` | `src/exporters/`, `src/actionshandlers/krerecipeactionshandler.cpp`, `layouts/` | File/clipboard exporters and XSLT/WebKit print rendering; interacts with local file/print facilities. Format limits are in AAR-0004. |
| Qt models | `CONFIRMED` | `src/models/` | Ingredient/header models subscribe to database signals; the database implementation creates/retains model helpers. This is coupled, not a separate service. |
| Threaded author query | `CONFIRMED` | `src/threadedqueries/loadingauthorsthread.*` | An in-process worker thread creates another `RecipeDB` instance to load authors. Thread and connection behavior was not runtime-tested. |
| USDA and bundled lookup data | `CONFIRMED` | `src/backends/usda_*`, `data/` | Local lookup/seed files are consumed by database initialization/import routines. No remote USDA service is established. |
| Validation and calculations | `CONFIRMED` as source groups; `INFERRED` as logical grouping | `src/validators/`, `src/propertycalculator.*`, `src/shoppingcalculator.*`, `src/dialogs/conversiondialog.*` | Quantity/range validation, property/nutrition calculations, shopping calculations and unit conversion. |
| Session D-Bus adaptors | `CONFIRMED` | `src/org.kde.krecipes.xml`, `src/backends/org.kde.krecipesdb.xml`, `src/krecipesview.cpp`, `src/backends/recipedb.cpp` | Exposes object interfaces on the session bus. Caller identity, registered well-known service name, policy, and actual invocation are unknown. |
| Optional NukeDB executable | `CONFIRMED` | `src/nukedb/`, `src/CMakeLists.txt` | Separate optional development utility built under `BUILD_NUKEDB`; links the same common library. It is not part of ordinary application startup. |
| Test targets | `CONFIRMED` | `src/tests/`, `src/CMakeLists.txt` | Separate test executables link `krecipescommon`; they are verification artifacts, not product runtime components. All tests remain `NOT RUN` (AAR-0005). |

### 6.3 Build grouping is not a runtime boundary

CMake compiles most functional groups into `krecipescommon`, a static library linked by the main application. Consequently, source directories such as `dialogs`, `widgets`, `backends`, `importers`, `exporters`, and `datablocks` are useful maintenance groupings but not independent deployable services. The same shared library is also linked by the optional NukeDB utility and test executables. `src/api_v2_design/` and `src/mockups/` are present in the tree but are not listed in the inspected `src/CMakeLists.txt` source groups; their presence alone does not establish runtime participation.

## 7. External interfaces and integration contracts

| Interface | Source-supported contract | Status / limits |
|---|---|---|
| Desktop entry / command line | `src/krecipes.desktop` launches `krecipes`; `main.cpp` handles unique-instance/session restore and `--convert-sqlite3`. | `CONFIRMED`; installed desktop integration and actual command invocation are runtime-unverified. |
| KDE configuration | `KGlobal::config()` groups include `Wizard`, `DBType`, `Server`, `Advanced`, and application preferences. | `CONFIRMED`; actual values, paths, and credential storage protections are not inspected. |
| Qt SQL | The SQL base registers/uses the configured Qt SQL driver and sets database name, user, password, host and optional port before opening. | `CONFIRMED`; plugin availability and driver/server compatibility are runtime-unverified. |
| SQL backends | SQLite file, MySQL, and PostgreSQL adapters are constructed by `RecipeDB::createDatabase()`. | `CONFIRMED`; actual backend used by any installation is `UNKNOWN`. |
| Session D-Bus — application view | Interface `org.kde.krecipes` declares `currentDatabase()`, `reload()`, and `exportRecipes(int-list)`. The registered object path is `/Krecipes`. | `CONFIRMED` as XML and registration. The `currentDatabase()` implementation currently returns an empty string. Client identity, service-name registration, and runtime calls are `UNKNOWN`. |
| Session D-Bus — persistence API | Interface `org.kde.krecipesdb` declares `backupdb(filename) -> bool` and `emptyData()`. A `RecipeDB` object registers at `/KrecipesDB`. | `CONFIRMED` as XML and registration. `emptyData()` is destructive by name and API purpose; invocation, caller authorization, policy and actual reachability have not been evaluated. |
| Recipe file import/export | Importers read selected files; exporters write selected file formats or clipboard streams. | `CONFIRMED` as source paths; paths, MIME dispatch behavior and runtime outcomes are detailed in AAR-0004 and remain unverified at runtime. |
| Database backup/restore | Backend-specific helper commands include `sqlite3`, `mysqldump`, `pg_dump`, `mysql`, and `psql`. | `CONFIRMED` from source/docs; external command availability, versions, environment, credentials, and runtime result are `UNKNOWN`. |
| Print rendering | Export/print action invokes XSLT output and WebKit/KDE WebKit dependencies. | `CONFIRMED` as source integration; platform printer selection and actual print output are unverified. |
| Bundled static resources | Application reads installed help, icons, layouts, MIME descriptors, sample recipes, and local USDA-style data files. | `CONFIRMED`; exact installation/runtime resource resolution is not tested. |
| HTTP / remote application API | No API contract or mandatory remote web service is established by this focused context review. | `UNKNOWN`; this is not an exhaustive whole-source proof of absence. |

### 7.1 D-Bus caveats

The interface names in the XML (`org.kde.krecipes` and `org.kde.krecipesdb`) are interface identifiers, not evidence by themselves of a well-known bus service name. The inspected constructors call `QDBusConnection::sessionBus().registerObject()` with object paths `/Krecipes` and `/KrecipesDB`; the review did not establish the owning bus service name, access-control policy, clients, or actual calls.

The application-side `currentDatabase()` method returns an empty string despite the XML declaring a string result. This is a source-confirmed implementation limitation. `emptyData()` is declared in the database D-Bus interface; this AAR does not call it or establish that a third-party process can or does invoke it. See `RISK-0015`.

## 8. Source-supported relationships

| From | To | Status | Evidence basis |
|---|---|---|---|
| `main()` | `Krecipes` | `CONFIRMED` | Main creates and displays the top-level window on normal startup. |
| `Krecipes` | `KrecipesView` | `CONFIRMED` | Main window constructor creates the view and installs it as central widget. |
| `KrecipesView` | Setup wizard / `RecipeDB` | `CONFIRMED` | View invokes setup logic, creates backend through `RecipeDB::createDatabase()`, and connects. |
| `KrecipesView`, dialogs, widgets, action handlers | `RecipeDB` | `CONFIRMED` at source reference level | View holds the database pointer and UI/action code issues persistence operations through it. |
| `RecipeDB` | `QSqlRecipeDB` plus selected adapter | `CONFIRMED` | Factory returns SQLite, MySQL, or PostgreSQL implementation. |
| `RecipeDB` | models | `CONFIRMED` | Database implementation creates model helpers; models subscribe to database signals. |
| Importers | domain data and `RecipeDB` | `CONFIRMED` | Parsers produce domain/list structures and importer path writes through the database API. |
| Exporters | domain data and `RecipeDB` | `CONFIRMED` | Exporters load by ID through the database API or consume a supplied `RecipeList`. |
| `RecipeDB` sample import | `KreImporter` | `CONFIRMED` | Sample-data initialization uses the importer path. |
| App / persistence objects | KDE session D-Bus | `CONFIRMED` | Adaptors are generated from XML and objects register paths on the session bus. |
| External process | D-Bus object methods | `UNKNOWN` | Interface exists; actual client and reachability are not established. |
| KRecipes | External HTTP service | `UNKNOWN` | No required HTTP dependency is established by this context review. |

These are not a complete static call graph. The AAR-0002 component map records additional internal relationships, legacy paths and unresolved cycles.

## 9. Claims and evidence status

| Claim | Status | Basis / qualification |
|---|---|---|
| The canonical baseline is KDE Invent commit `d67998d70c2544d4d869b636558d9283215757ad` with tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`. | `CONFIRMED` | Owner preservation capture and source identity records. |
| KRecipes is built as a KDE desktop executable linked to a shared static library. | `CONFIRMED` | `main.cpp`, root/`src` CMake declarations, desktop file. |
| The primary user is a home cook or recipe keeper. | `INFERRED` | Product metadata and documented workflows suggest this audience; no formal user-role definition exists. |
| The logical UI/domain/persistence/import/export groups are independent services. | `CONTRADICTED` | CMake links the groups into one static common library and the application uses them in-process. |
| SQLite, MySQL, and PostgreSQL adapters exist in the source snapshot. | `CONFIRMED` | Factory and adapter declarations; runtime selection is unknown. |
| MySQL/PostgreSQL may be configured with a host and port. | `CONFIRMED` | Setup and Qt SQL connection code accepts these parameters; actual deployment topology is unknown. |
| Session D-Bus object paths and XML methods exist. | `CONFIRMED` | D-Bus XML, CMake adaptor generation, and object registration. |
| A third-party D-Bus client invokes the registered methods. | `UNKNOWN` | No client or runtime call evidence. |
| The `currentDatabase()` D-Bus method returns a database identifier. | `CONTRADICTED` | The current implementation returns an empty string. |
| A remote HTTP service is required for ordinary application operation. | `UNKNOWN` | Not established by the reviewed context; no exhaustive network analysis performed. |
| Any startup, database, D-Bus, file, backup, import/export or print interaction succeeds on a present-day system. | `UNKNOWN` | No runtime characterization was authorized or performed. |

## 10. Open questions and unresolved boundaries

1. What well-known D-Bus service name owns `/Krecipes` and `/KrecipesDB` in a running installation, and which applications consume those interfaces?
2. What session-bus policy and caller restrictions apply to `backupdb()` and especially `emptyData()`? Is there any application-level guard beyond the inspected interface/method declarations?
3. Does the public `currentDatabase()` D-Bus method have any intended or historical consumer despite its empty-string implementation?
4. Which database backend is actually selected in preserved user installations, and what are the exact configuration paths and driver versions?
5. Are MySQL/PostgreSQL servers normally local or remote in historical deployments? The source permits host/port values but does not define deployment topology.
6. Which database client binaries and versions were used in practice for backup/restore and SQLite conversion?
7. What print backend and WebKit behavior were available on the supported historical KDE platforms?
8. Are any additional external network interfaces present outside the startup, build, persistence, UI and integration paths reviewed here? This focused review does not answer that whole-tree question.
9. Which UI and persistence relationships are exercised in real application sessions, and which are legacy/deprecated paths still compiled but rarely used?
10. What are the object ownership and thread/connection lifetime rules under actual runtime conditions?
11. Does the exact installed resource layout match the CMake install declarations across historical packages?
12. Are there other external tools or service integrations used by local patches or downstream packaging not represented in this pinned upstream snapshot?

## 11. Implications for preservation and later review

- Preserve the system as a single KDE desktop application with its shared persistence API and source-level coupling until evidence and a human-reviewed architecture decision justify a different description.
- Treat SQLite files, MySQL/PostgreSQL servers, Qt SQL drivers, D-Bus methods, recipe file formats, backup utilities, and print templates as compatibility boundaries with separate evidence requirements.
- Keep source/build groupings distinct from runtime process boundaries; the common static library is not a microservice or plugin architecture.
- Treat the end-user persona and operator split as inferences, not requirements or established identity roles.
- Review the session D-Bus API, especially the `emptyData()` method, as an unresolved integration boundary. No security vulnerability or exploitable path is asserted by this record.
- Do not infer successful runtime behavior, active integrations, or present-day dependency availability from compilation declarations or source methods.
- This record does not propose component extraction, database replacement, UI migration, a service architecture, or any target-state design.

## 12. Review state and limitations

- This AAR is `ACCEPTED` as a source-supported context and component description with the limitations recorded in the G1 decision.
- Baseline identity is pinned to the canonical KDE Invent `master` commit/tree; the readable GitHub source view matched that exact snapshot only.
- Every interaction described here is source-supported or explicitly classified as inferred/unknown; runtime behavior is unverified.
- No application, test, source script, CMake configuration, database, SQL command, D-Bus method, backup/restore utility, converter, or print workflow was executed.
- No source code, build file, data file, application interface, database, or user recipe data was changed or opened.
- No gate status, accepted architecture decision, or implementation authorization was changed.

Human review is required before this record can be used as an accepted As-Is baseline input for G1.

## Human acceptance — G1

On `2026-12-13`, the Human Project Owner selected **ACCEPT WITH LIMITATIONS** for the six-record As-Is baseline. This AAR is accepted only as a static description of the exact source revision named in its metadata. Its claim classifications, unknowns, contradictions, provenance limitations and execution restrictions are unchanged.

Acceptance does not establish runtime behavior, successful build/test results, historical deployment facts, legal rights, or full-history equivalence. It does not authorize source import, redistribution, implementation, dependency installation, build/test execution, data access, migration, merge, or release. See [G1-REVIEW-KRE-017](../governance/g1-baseline-review-KRE-017.md).
