# EVIDENCE-0015 — KDE Invent KRecipes Build System, Toolchain and Dependency Inventory

- **Type:** `SOURCE_CODE / BUILD / DEPENDENCIES`
- **Inspection date:** `2026-12-13`
- **Canonical repository:** <https://invent.kde.org/unmaintained/krecipes>
- **Canonical immutable commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Canonical root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Capture:** `20261213T123713Z`; [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md)
- **Detailed inventory:** [dependency-inventory.md](../provenance/dependency-inventory.md)
- **Draft architecture input:** [AAR-0001](../aar/AAR-0001-build-system-and-dependencies.md)
- **Owner:** Nikolay Iankovich (`NYankovich`), self-identified; account linkage not independently verified
- **Inspection method:** read-only tree/file inspection of the immutable captured `master` revision and its source/configuration text, supplemented by the exact commit/tree comparison in EVIDENCE-0014

## Direct observations

### CMake entry points and build helpers

- Root `CMakeLists.txt` declares `cmake_minimum_required(VERSION 2.8.9)` (lines 1 and 4), `project(krecipes)` (line 2), `find_package(KDE4 REQUIRED)` (line 11), `KDE4Defaults` and `MacroLibrary` includes (lines 15–17), and seven subdirectories (`src`, `icons`, `pics`, `data`, `layouts`, `mimetypes`, `doc`, lines 21–27).
- `src/CMakeLists.txt` requires `LibXml2` and `LibXslt` (lines 1–2), compiles SQLite/MySQL/PostgreSQL backend source groups (lines 30–44), and generates a D-Bus adaptor (line 46).
- `krecipescommon` is built as a static library and links KDECore, KDE3Support, Qt SQL, LibXslt, LibXml2, Qt WebKit and KDE WebKit (`src/CMakeLists.txt:294–317`).
- The `krecipes` executable additionally links KHTML, KDEUI, KDE3Support, Qt SQL, LibXslt, LibXml2, Qt WebKit and KDE WebKit (`src/CMakeLists.txt:431–455`).
- UI forms, Qt resources, D-Bus adaptors and application icons use KDE4/Qt4 CMake helpers (`src/CMakeLists.txt:46, 137, 226, 235–256, 379–384, 420–446`). Qt classes use `Q_OBJECT` and generated `.moc` includes, implying Qt meta-object processing through the KDE4/Qt4 build environment; the exact invocation is not explicit in the project CMake files. The handbook is generated through `kde4_create_handbook` (`doc/CMakeLists.txt:1–2`).
- MIME integration sets `SHARED_MIME_INFO_MINIMUM_VERSION` to `0.20`, requires `SharedMimeInfo`, and calls `update_xdg_mimetypes` (`mimetypes/CMakeLists.txt:1–5`).

### Compiler and language evidence

- The configured sources are C++ `.cpp` and `.h` files.
- The source build enables `QT3_SUPPORT` and `QT3_SUPPORT_WARNINGS`.
- No compiler family/version, compiler minimum, `CMAKE_CXX_STANDARD`, explicit `-std` option, or platform/compiler matrix was identified in the project CMake files and README.
- README says KDE 4.4 or newer and Qt4, and gives APT-based GNU/Linux package examples (`README:1, 11–19`). This is documented historical guidance, not a validated modern toolchain.

### Runtime and test dependency evidence

- Qt SQL is linked into the application (`src/CMakeLists.txt:312–316, 452`). The SQLite, MySQL and PostgreSQL backends use driver keys `QSQLITE`, `QMYSQL3` and `QPSQL7` in their headers. `qsqlrecipedb.cpp` checks `QSqlDatabase::drivers()` for the selected plugin before connecting (`src/backends/qsqlrecipedb.cpp:80–109`).
- The SQLite backend defaults backup/restore commands to `sqlite3` (`src/backends/SQLite/literecipedb.cpp:46–63`). SQLite 2-to-3 conversion defaults to `sqlite` and `sqlite3` (`src/convert_sqlite3.cpp:39–60`).
- MySQL backup and restore default to `mysqldump` and `mysql` (`src/backends/MySQL/mysqlrecipedb.cpp:52–82`). PostgreSQL backup and restore default to `pg_dump` and `psql` (`src/backends/PostgreSQL/psqlrecipedb.cpp:51–78`). These are runtime utilities, not CMake link libraries.
- QtTest is linked into unit-test targets (`src/CMakeLists.txt:391–395`). `TESTS_MYSQL` and `TESTS_POSTGRESQL` are options defaulting to `OFF` (`src/CMakeLists.txt:347–355`). The README documents `KDE4_BUILD_TESTS` and optional MySQL/PostgreSQL test setup (`README` test-program section).

## Evidence classification

- `CONFIRMED` — CMake minimum `2.8.9`; required KDE4, LibXml2, LibXslt and SharedMimeInfo discovery; SharedMimeInfo minimum `0.20`; KDE4/Qt4 helper names; linked library variables; SQL backend source groups and plugin identifiers; database CLI command defaults; test option defaults; absence of explicit compiler standard/version declaration in the inspected project build files.
- `INFERRED` — the project expects a C++ compiler and Qt4/KDE4-compatible development environment; KDE/XDG desktop conventions and a D-Bus session are expected for the documented application integration.
- `UNKNOWN` — exact compiler/version/standard, precise Qt/KDE release, actual build toolchain used for historical releases, XML/XSLT version bounds, WebKit/KHTML compatibility, SQL client/server/plugin package versions, generator binary versions (including `moc`), transitive dependencies, supported operating-system matrix, package format and SBOM.
- `CONTRADICTED` — none identified in the source files inspected for this record.

## Limitations

The inventory is limited to the captured `master` tree and the source/configuration files referenced above. A declaration or link line does not prove a dependency can be resolved today or that the application builds. The README's package names and setup instructions are historical documentation only. No CMake configure, generator, compiler, script, installer, dependency installation, build, test, package resolution, vulnerability scan, or runtime action was performed.

No package versions, hashes, transitive package closure, translation-toolchain requirement, or current vulnerability state are asserted. See [unresolved-build-questions.md](../provenance/unresolved-build-questions.md).
