# EVIDENCE-0017 — KRecipes Source Tree and Component Boundary Inspection

- **Evidence ID:** `EVIDENCE-0017`
- **Type:** `SOURCE_CODE / ARCHITECTURE / BUILD`
- **Status:** `CAPTURED — STATIC READ-ONLY INSPECTION`
- **Capture date:** `2026-12-13`
- **Responsible person/tool:** AI assistant performing read-only GitHub source/API inspection; no source files were executed or modified.
- **Canonical source:** <https://invent.kde.org/unmaintained/krecipes>
- **Canonical clone URL recorded by owner:** <https://invent.kde.org/unmaintained/krecipes.git>
- **Pinned revision:** `master` commit `d67998d70c2544d4d869b636558d9283215757ad`
- **Root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Preservation capture:** `20261213T123713Z`; see [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md).
- **Related evidence:** [EVIDENCE-0015](EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0016](EVIDENCE-0016-owner-identity-and-asset-license-direction.md).
- **Related record:** [AAR-0002 — Source Tree and Logical Component Map](../aar/AAR-0002-source-tree-and-component-map.md).

## Source and immutable locators

The canonical baseline is the captured KDE Invent `master` commit above. The readable source view used for this inspection was the public `KDE/krecipes` reference copy at the same immutable commit:

- Commit: <https://github.com/KDE/krecipes/commit/d67998d70c2544d4d869b636558d9283215757ad>
- Root tree: <https://github.com/KDE/krecipes/tree/c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17>
- Official KDE Invent source locator: <https://invent.kde.org/unmaintained/krecipes>

The matching commit and root tree were already recorded by the owner capture and KRE-008 comparison. This allows source-path inspection against the exact captured `master` tree; it does not establish equality of all refs, hidden objects, LFS payloads or submodule contents.

## Direct observations

1. The recursive pinned tree contains 615 file blobs and 650 tree entries including directories. Of the file blobs, 449 are under `src/`.
2. The source tree includes application, database, domain, UI, import/export, model, validation, threaded-query, test, resource and maintenance-script directories. Exact directory counts and path roles are documented in AAR-0002.
3. The root `CMakeLists.txt` declares the project and adds `src`, `icons`, `pics`, `data`, `layouts`, `mimetypes` and `doc`.
4. `src/CMakeLists.txt` groups DTOs, database adapters, database implementation, models, importers, exporters, data blocks, threaded queries, validators, action handlers, widgets and dialogs into the static `krecipescommon` library.
5. The main `krecipes` executable and optional `nukedb` executable link `krecipescommon`. Test targets also link that library.
6. `main.cpp` starts the KDE unique application and constructs `Krecipes`; `Krecipes` creates `KrecipesView` as its central widget.
7. `KrecipesView` exposes a `RecipeDB*`, includes database/importer/action-handler interfaces and coordinates multiple dialogs and panels.
8. `RecipeDB` is a `QObject`-based abstract database API. Its factory selects SQLite, MySQL or PostgreSQL adapter classes. `QSqlRecipeDB` is the shared SQL implementation base.
9. `BaseImporter::import(RecipeDB*)` imports parsed recipe data through the database API. `RecipeDB::importSamples()` uses `KreImporter` for bundled sample recipes.
10. `BaseExporter` accepts `RecipeDB*` for ID-based export and also exposes a stream API that accepts an in-memory `RecipeList`.
11. Ingredient/header models subscribe to `RecipeDB` signals. The database implementation also creates and retains these model helpers.
12. `LoadingAuthorsThread` creates its own `RecipeDB` instance, connects, loads authors, deletes the database object and emits a result signal.
13. CMake comments explicitly mark older action-handler and list-view files for eventual removal; separate `KRECIPES_DEPRECATED` markers identify older quantity/range APIs.
14. The `src/api_v2_design/README` documents known API design concerns. Compiled DTOs and API-v2 database signals exist, but the design directory itself is not part of the observed CMake source lists.
15. The inspected core application/database/domain classes are largely in the global namespace; USDA loader types use `namespace USDA`, and Qt Designer wrappers use `namespace Ui`.

## Source locations

All paths below are immutable at the commit above:

- Root tree and subdirectories: [`CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/CMakeLists.txt#L1-L27).
- Source groups, Qt3Support flags, backend groups and D-Bus adaptor generation: [`src/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L1-L50).
- Common static library membership and linked groups: [`src/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L294-L317).
- Test groups and optional database test flags: [`src/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L322-L395).
- Optional NukeDB, application sources, D-Bus adaptor, executable and install rules: [`src/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L411-L463).
- Application entry and window/view composition: [`src/main.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/main.cpp#L28-L99), [`src/krecipes.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes.cpp#L70-L115), [`src/krecipesview.h`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.h#L64-L122) and [`src/krecipesview.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L30-L65).
- Database abstraction and backend factory: [`src/backends/recipedb.h`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.h#L50-L120), [`src/backends/recipedb.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.cpp#L75-L142), [`src/backends/qsqlrecipedb.h`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.h#L14-L65).
- Backend adapter classes: [`SQLite`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/SQLite/literecipedb.h#L12-L54), [`MySQL`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/MySQL/mysqlrecipedb.h#L13-L54), [`PostgreSQL`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/PostgreSQL/psqlrecipedb.h#L13-L58).
- Domain types: [`Recipe`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/recipe.h#L13-L58), [`Ingredient`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/ingredient.h#L25-L88), [`Yield`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/datablocks/yield.h#L13-L56).
- Import/export bases: [`BaseImporter`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/baseimporter.h#L35-L115), [`BaseExporter`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/baseexporter.h#L25-L95).
- Models and worker thread: [`src/models/kreallingredientsmodels.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/models/kreallingredientsmodels.cpp#L20-L90), [`src/threadedqueries/loadingauthorsthread.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/threadedqueries/loadingauthorsthread.cpp#L10-L55).
- API transition and recorded design concerns: [`src/api_v2_design/README`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/api_v2_design/README).
- Deprecation and Qt3 compatibility examples: [`src/deprecated.h`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/deprecated.h#L12-L26), [`src/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L15-L17) and [`src/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L70-L145).
- Representative unfinished/deferred markers: [`ingredientseditor.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/recipeinput/ingredientseditor.cpp#L26-L26) and [`ingredientseditor.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/recipeinput/ingredientseditor.cpp#L480-L492); [`krepropertylistwidget.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/widgets/krepropertylistwidget.cpp#L44-L50); [`recipemlimporter.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/recipemlimporter.cpp#L78-L110); [`kreimporter.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/kreimporter.cpp#L80-L80); [`kreexporter.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/kreexporter.cpp#L100-L110) and [`kreexporter.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/kreexporter.cpp#L300-L310); [`RecipeDB`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.h#L184-L195); [`KreGenericListWidget`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/widgets/kregenericlistwidget.h#L13-L20).

## Interpretation and limitations

- The source confirms the named classes, method parameters, object creation and signal/slot relationships. The broader logical-component labels in AAR-0002 are `INFERRED` organization aids, not upstream module declarations.
- CMake source groups are not treated as separate runtime components. Most compiled code is linked into one static common library within the desktop application.
- A source-level two-way dependency between persistence and import is observed; this does not prove a circular include. The database/model relationship is also bidirectional.
- No complete automated include graph or call graph was generated. Further cycles and less visible dependencies remain `UNKNOWN`.
- The deprecation/TODO catalogue is curated around architecture-relevant examples and is not an exhaustive token scan of every source file.
- No code, scripts, CMake configure step, generator, build, test, runtime workflow, external database, or user data was executed or accessed.

This evidence supports a preliminary source-tree map and component-coupling description only. It does not accept G1, approve a target architecture, authorize implementation, or authorize source import or redistribution.
