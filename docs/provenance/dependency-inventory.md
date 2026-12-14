# KRecipes Build-System and Dependency Inventory

**Status:** `STATIC SOURCE INVENTORY COMPLETE — EXACT PACKAGE VERSIONS PARTLY UNKNOWN — NO BUILD/CONFIGURE PERFORMED`

## Audited baseline

| Field | Value |
|---|---|
| Canonical source | <https://invent.kde.org/unmaintained/krecipes> |
| Captured ref | `refs/heads/master` |
| Commit | [`d67998d70c2544d4d869b636558d9283215757ad`](https://invent.kde.org/unmaintained/krecipes/-/commit/d67998d70c2544d4d869b636558d9283215757ad) |
| Root tree | [`c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`](https://invent.kde.org/unmaintained/krecipes/-/tree/c5de62c74e6df4a8c4a3d4d15ce8ab9491d11a17) |
| Evidence | [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md) |
| Capture | [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md) |

This is a static inventory of the captured source revision. The same `master` commit and tree IDs are recorded for the secondary GitHub reference copy in [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md); that comparison establishes identity for this tree snapshot only, not for all refs or history. No configure, build, test, generator, installer, dependency installation, package resolution, or KRecipes code execution was performed.

## Build-system structure

| Concern | Source observation | Assessment |
|---|---|---|
| Build entry point | Root [`CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/CMakeLists.txt) declares `cmake_minimum_required(VERSION 2.8.9)` (lines 1 and 4), `project(krecipes)` (line 2), and `find_package(KDE4 REQUIRED)` (line 11). | `CONFIRMED`: CMake is the build system; declared minimum is 2.8.9. No maximum or tested CMake version is stated. |
| KDE4 CMake environment | Root CMake includes `KDE4Defaults` and `MacroLibrary` (lines 15–17) and uses KDE4 include/definition variables. | `CONFIRMED`: KDE4 development CMake modules/macros are required. Exact package release is `UNKNOWN`. |
| Project-local modules | Root adds `${CMAKE_CURRENT_SOURCE_DIR}/cmake` to `CMAKE_MODULE_PATH` (lines 6–7). No tracked project-local `.cmake` file is present in the captured tree. | `CONFIRMED` for this tree. Whether an external checkout or packaging step supplies files there is `UNKNOWN`. |
| Subdirectories | Root adds `src`, `icons`, `pics`, `data`, `layouts`, `mimetypes`, and `doc` (lines 21–27). | `CONFIRMED`: code, artwork, application data, layouts, MIME and handbook install rules are separated. |
| Main targets | [`src/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt) builds static `krecipescommon` (lines 294–317) and executable `krecipes` (lines 431–455). | `CONFIRMED`: application components are grouped in a static common library and the main executable. This does not describe the complete runtime architecture. |
| Optional NukeDB tool | `if(BUILD_NUKEDB)` encloses target `nukedb` (lines 411–428). No `option(BUILD_NUKEDB ...)` declaration occurs in the inspected `src/CMakeLists.txt`. | `CONFIRMED`: target is conditional. Default value and external injection are `UNKNOWN`. |
| Install model | CMake installs the executable, desktop entry, UI resource, icons, app data, layouts, MIME definition and handbook using KDE/XDG variables. | `CONFIRMED`: KDE4 helpers and KDE/XDG install paths are used. No CPack configuration or distro package manifest was identified in the captured tree. |

## Compiler and language assumptions

| Item | Evidence | Status |
|---|---|---|
| Implementation language | Build source lists contain C++ `.cpp` translation units; corresponding headers are included throughout `src`. | `CONFIRMED`: the application is a C++ project. |
| Compiler family and version | No compiler ID, compiler version, minimum GCC/Clang version, or compiler matrix is declared in the inspected CMake files or README. | `UNKNOWN`. |
| C++ language standard | No `CMAKE_CXX_STANDARD`, explicit `-std=...` option, or equivalent standard declaration was found in the inspected build files. | `UNKNOWN`; source age or APIs alone do not prove a specific standard. |
| Compatibility flags | `src/CMakeLists.txt` defines `QT3_SUPPORT` and `QT3_SUPPORT_WARNINGS`; root CMake adds Qt/KDE definitions. Source uses Qt3Support-era APIs such as `Q3ValueList` and `Q3UriDrag`. | `CONFIRMED`: Qt3 compatibility surface is enabled within the Qt4-era build. Exact Qt4 package providing the required compatibility API is `UNKNOWN`. |
| Platform assumptions | README describes KDE 4.4 or newer and gives APT-based GNU/Linux package examples; install rules use KDE and XDG variables, and source registers D-Bus session objects. | `CONFIRMED`: documented integration targets a KDE desktop environment and a GNU/Linux package example. Supported OS matrix and non-Linux behavior are `UNKNOWN`. |

## Dependency inventory

| Component | Role and usage | Version evidence | Classification |
|---|---|---|---|
| CMake | Root configure/build system. | Minimum `2.8.9`; maximum/validated releases not stated. | Required build-time. |
| KDE4 development package and CMake modules | Required package discovery; supplies KDE headers/libraries, definitions, default macros, UI/icon/handbook/install helpers. | README says KDE 4.4 or newer. Exact KDE4 release and development package build are not pinned. | Required build-time and runtime framework. |
| Qt 4 | Application/UI framework, Qt SQL, Qt DBus, Qt WebKit and QtTest interfaces; Qt/KDE code/resource helpers. README explicitly says Qt 4. | Qt4 major generation confirmed; minor/patch version unknown. | Required build-time and runtime; QtTest is test-only. |
| Qt 3Support compatibility API | Legacy APIs are explicitly enabled with `QT3_SUPPORT` and warnings; examples include `Q3ValueList` and `Q3UriDrag`. | Must be present in the selected Qt4/KDE4 distribution; exact version/package unknown. | Required compatibility surface for the inspected source. |
| KDECore / KDE3Support | Linked into `krecipescommon` and test targets. | Exact release unknown. | Required build/runtime framework. |
| KDEUI | Linked by the main application and conditional NukeDB executable. | Exact release unknown. | Main application build/runtime; NukeDB conditional. |
| KHTML | Linked by the main executable; KHTML headers are included by HTML/XSLT exporter code. | Exact release unknown. | Main application build/runtime. |
| Qt WebKit and KDE WebKit | Linked by `krecipescommon` and the main executable. README lists `libqtwebkit-dev`. | Exact Qt WebKit/KDE WebKit releases unknown. | Main application build/runtime. |
| Qt SQL | SQL abstraction used by SQLite, MySQL and PostgreSQL backend implementations; plugin availability is checked through `QSqlDatabase::drivers()`. | Qt4 package version unknown. | Required library; backend plugins are runtime-selectable. |
| Qt SQL SQLite plugin (`QSQLITE`) | Backend driver named in `src/backends/SQLite/literecipedb.h`. | Driver key is confirmed; compatible Qt/plugin package version unknown. | Runtime dependency when using SQLite backend. |
| Qt SQL MySQL plugin (`QMYSQL3`) | Backend driver named in `src/backends/MySQL/mysqlrecipedb.h`. | Legacy driver key is confirmed; compatible Qt/plugin version unknown. | Optional runtime dependency when using MySQL backend. |
| Qt SQL PostgreSQL plugin (`QPSQL7`) | Backend driver named in `src/backends/PostgreSQL/psqlrecipedb.h`. | Legacy driver key is confirmed; compatible Qt/plugin version unknown. | Optional runtime dependency when using PostgreSQL backend. |
| SQLite command-line tools | SQLite backup/restore defaults to `sqlite3`; SQLite 2-to-3 conversion defaults to `sqlite` and `sqlite3`. | Executable names/default paths are confirmed; versions unknown. | Optional runtime tools for backup/restore and legacy DB conversion, not the Qt SQL driver. |
| MySQL command-line tools | MySQL backup and restore default to `mysqldump` and `mysql`; server connection is handled by Qt SQL. | Executable names/default paths are confirmed; client/server versions unknown. | Optional runtime tools for MySQL backup/restore; MySQL server and plugin required only when that backend is used. |
| PostgreSQL command-line tools | PostgreSQL backup and restore default to `pg_dump` and `psql`; server connection is handled by Qt SQL. | Executable names/default paths are confirmed; client/server versions unknown. | Optional runtime tools for PostgreSQL backup/restore; PostgreSQL server and plugin required only when that backend is used. |
| LibXml2 | Required by `find_package(LibXml2 REQUIRED)`; XML parsing is used by the XSLT exporter. | No minimum, maximum, or exact version declared. | Required build/runtime library. |
| LibXslt | Required by `find_package(LibXslt REQUIRED)`; XSLT stylesheets are parsed/applied by the exporter. | No minimum, maximum, or exact version declared. | Required build/runtime library. |
| SharedMimeInfo | Required by MIME CMake subdirectory; `update_xdg_mimetypes` is called for the MIME definition. | Minimum `0.20`; selected package version unknown. | Required configure/install-time dependency/tooling. |
| D-Bus / Qt DBus | Adaptors are generated from `src/org.kde.krecipes.xml` and `src/backends/org.kde.krecipesdb.xml`; application/database objects register on the session bus. | Exact Qt DBus and D-Bus versions unknown. | Build-time code generation and runtime desktop-session integration. |
| QtTest | `${QT_QTTEST_LIBRARY}` is linked into unit-test targets. | Exact Qt4 release unknown. | Test-only. |
| Qt/KDE UI, resource, D-Bus and meta-object generators | `kde4_add_ui_files`, `qt4_add_resources`, `qt4_add_dbus_adaptor`, and `kde4_add_app_icon` process forms/resources/interfaces/icons. Qt classes use `Q_OBJECT` and generated `.moc` includes; this implies Qt meta-object processing through the KDE4/Qt4 build environment. | Concrete generator binary versions and the exact `moc` invocation are not pinned in project files. | Build-time code/resource generation; `moc` requirement is `INFERRED` from source constructs. |
| KDE handbook generator | `kde4_create_handbook` processes `doc/index.docbook` for installation. | Helper is confirmed; underlying documentation toolchain and versions are not declared in project files. | Build/install-time documentation tooling; exact external tools `UNKNOWN`. |
| Make build tool | README documents `make` and `make install` after CMake generation. | No version pinned. The generator selection is not otherwise fixed by the project. | Build/install-time tool in the documented procedure. |

### Primary source references

All references below point to the immutable commit above:

- Root CMake entry point, module setup and subdirectories: [`CMakeLists.txt` lines 1–27](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/CMakeLists.txt#L1-L27).
- Dependency discovery, Qt3Support definitions, backend sources and D-Bus adaptor: [`src/CMakeLists.txt` lines 1–46](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L1-L46).
- Main library links and main executable links: [`src/CMakeLists.txt` lines 294–317 and 431–455](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L294-L317).
- Test groups, optional DB test flags and QtTest link: [`src/CMakeLists.txt` lines 322–395](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L322-L395).
- Optional NukeDB target, generated D-Bus adaptor, app icon and install rules: [`src/CMakeLists.txt` lines 411–463](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L411-L463).
- Historical framework/platform and package guidance: [`README` lines 1–19](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L1-L19); build and test commands are further down the same file.
- SQL plugin lookup: [`src/backends/qsqlrecipedb.cpp` lines 80–109](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L80-L109).
- SQL backend plugin identifiers: [`SQLite header`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/SQLite/literecipedb.h#L17-L54), [`MySQL header`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/MySQL/mysqlrecipedb.h#L13-L54), and [`PostgreSQL header`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/PostgreSQL/psqlrecipedb.h#L13-L58).
- External database client commands: [`SQLite backend`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/SQLite/literecipedb.cpp#L46-L63), [`MySQL backend`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/MySQL/mysqlrecipedb.cpp#L52-L90), [`PostgreSQL backend`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/PostgreSQL/psqlrecipedb.cpp#L51-L78), and [`SQLite 2-to-3 converter`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/convert_sqlite3.cpp#L39-L60).
- XML/XSLT implementation: [`src/exporters/xsltexporter.cpp` lines 30–35 and 221–264](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/xsltexporter.cpp#L30-L35).
- SharedMimeInfo requirement: [`mimetypes/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/mimetypes/CMakeLists.txt#L1-L5).
- Handbook helper: [`doc/CMakeLists.txt`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/CMakeLists.txt#L1-L2).

### Historical package names in README

The README gives an APT-based GNU/Linux example listing `kdelibs5-dev`, `libsqlite3-dev` or `libsqlite0-dev`, `libxml2-dev`, `libxslt1-dev`, and `libqtwebkit-dev` (README lines 11–19). These are historical package-name hints, not a resolved package set, lockfile, or proof that those packages remain available. No package versions or hashes are provided.

## Conditional build and test surface

| Condition | Source behavior | Assessment |
|---|---|---|
| `KDE4_BUILD_TESTS` | README documents `-DKDE4_BUILD_TESTS=ON/OFF`; import/export test targets are wrapped in `if(KDE4_BUILD_TESTS)`. Other test macros use `kde4_add_unit_test`. | `CONFIRMED`: test switch is documented and used. Default and macro internals depend on KDE4 CMake modules and are not established here. |
| `TESTS_MYSQL` | Declared `OFF`; enabling it defines `KRE_TESTS_MYSQL`. | `CONFIRMED`: optional MySQL-specific test path; test service/configuration is not established by the option itself. |
| `TESTS_POSTGRESQL` | Declared `OFF`; enabling it defines `KRE_TESTS_POSTGRESQL`. | `CONFIRMED`: optional PostgreSQL-specific test path; test service/configuration is not established by the option itself. |
| Import/export tests | `kretest`, `mmftest`, `mx2test`, `mxptest`, `nyctest`, `recipemltest`, and `rezkonvtest`. | `CONFIRMED`: test-only targets. |
| Data-block tests | `rating`, `ratingcriteria`, `yield`, `unit`, `unitratio`, `unitratiolist`, `weight`, `mixednumber`, and `mixednumberrange`. | `CONFIRMED`: test-only targets. |
| Database tests | `authors` and `encoding`; `dbconfigs.qrc` embeds `sqliterc`, `mysqlrc`, and `postgresqlrc`. | `CONFIRMED`: test-only targets with database configuration resources. Exact DB server versions are unknown. |
| UI tests | `ingredientseditor`. | `CONFIRMED`: test-only target. |
| `BUILD_NUKEDB` | Conditionally compiles and installs the `nukedb` development utility. | `CONFIRMED`: optional tool. No explicit project default is declared in the inspected CMake file. |

## Install and platform assumptions

- KDE4 install variables are used for application data, icons, desktop files, MIME definitions and HTML handbook output.
- The README's package example targets an APT-based GNU/Linux distribution; KDE/XDG directories and a KDE session are part of the documented integration model.
- D-Bus session registration is used by application and database objects.
- External database client utilities are invoked through configurable command paths; they are not bundled in the source tree as part of these build targets.
- No supported-OS matrix, container recipe, pinned distribution release, package lock, CMake preset, compiler/ABI matrix, CI build matrix, or translation catalogue/toolchain (`.po`/`.pot`) was identified in the captured tree.

## Unresolved compatibility and supply-chain questions

See [unresolved build questions](unresolved-build-questions.md). The source does not establish whether KDE4/Qt4, Qt3Support, legacy SQL plugin identifiers, Qt/KDE WebKit and KHTML can be installed and used together in a reproducible current environment. No dependency package versions, hashes, transitive package closure, SBOM, or vulnerability assessment has been produced.

## Related records

- [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md)
- [Draft build-system AAR input](../aar/AAR-0001-build-system-and-dependencies.md)
- [Third-party material register](third-party-material-register.md)
- [Risk register](../governance/risk-register.md)
