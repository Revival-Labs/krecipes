# AAR-0001 — Build, Integration, Packaging, and Verification As-Is Architecture

- **Record ID:** `AAR-0001`
- **Concern:** Historical build organization, external dependency/integration boundaries, installation and release procedure, and source-declared verification strategy
- **Record status:** `ACCEPTED` — accepted by the Human Project Owner for the bounded, static-source As-Is baseline; limitations remain part of the accepted record.
- **Project:** KRecipes Revival
- **Canonical source:** <https://invent.kde.org/unmaintained/krecipes>
- **Baseline ref:** `refs/heads/master` as captured
- **Baseline commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Baseline root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Evidence:** [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0023](../evidence/EVIDENCE-0023-build-integration-packaging-verification.md)
- **Supporting inventories:** [dependency inventory](../provenance/dependency-inventory.md), [unresolved build questions](../provenance/unresolved-build-questions.md)
- **Open questions:** [unresolved build questions](../provenance/unresolved-build-questions.md) and [KRE-017 Unresolved Question Register](../governance/unresolved-question-register.md), including `BQ-001`–`BQ-018` and `UQ-ARCH-001`, `UQ-ARCH-002`, and `UQ-ARCH-012`.
- **Related records:** [AAR-0002](AAR-0002-source-tree-and-component-map.md), [AAR-0005](AAR-0005-test-and-historical-project-inventory.md), [AAR-0006](AAR-0006-system-context-and-component-architecture.md), [EVIDENCE-0003](../evidence/EVIDENCE-0003-readme-build-requirements.md), [EVIDENCE-0004](../evidence/EVIDENCE-0004-build-source-inventory.md), [EVIDENCE-0020](../evidence/EVIDENCE-0020-test-fixtures-known-issues-history.md), [EVIDENCE-0021](../evidence/EVIDENCE-0021-system-context-and-runtime-entrypoints.md)
- **Author:** AI assistant (preparer; not the human reviewer)
- **Created:** `2026-12-13`
- **Updated:** `2026-12-13` (KRE-017 review submission; KRE-016 findings retained)
- **Human reviewer / approval:** Nikolay Iankovich (`NYankovich`; self-identified Human Project Owner; GitHub account-to-person linkage not independently verified); Explicit written owner approval in the project conversation dated `2026-12-13`; this repository record is the durable decision record. No external GitHub comment URL was supplied.

## 1. Summary

The pinned KRecipes source uses a CMake 2.8-era build organized around KDE4 and Qt4. The root project delegates to source, artwork, application-data, layout, MIME, and handbook subdirectories. The source build groups the application implementation into a static `krecipescommon` library, links that library into the `krecipes` desktop executable, and conditionally defines a `nukedb` development utility. The same source CMake file declares importer/exporter, data-block, database, and UI test groups.

The build and runtime dependency boundaries are not identical. KDE4/Qt4 development modules, LibXml2, LibXslt, and SharedMimeInfo are discovered or consumed during configuration/build; runtime database driver plugins and database services are selected according to the active backend; external SQL command-line clients are invoked for backup/restore and SQLite 2-to-3 conversion. Qt/KDE helpers generate UI, resource, D-Bus adaptor, icon, and handbook build inputs. Exact compiler, package, generator, plugin, and transitive dependency versions are not pinned.

The README documents CMake/Make installation and test commands. `RELEASE-PROCEDURE` documents an older release process using an external `releaseme.rb` script on its `kdelibs4` branch. The captured tree contains no CI workflow/configuration, package manifest, CPack configuration, dependency lock, or reproducible toolchain description matching those procedures. The records describe historical source instructions only: no configure, build, test, package, or release was run.

## 2. Context, scope, and method

This AAR consolidates the KRE-009 source-build/dependency inventory with KRE-016 observations about integration, install/package structure, verification, and upstream release instructions. It describes only the captured source revision. It does not choose a replacement build system, framework, dependency set, operating system, package format, or target release process.

The canonical locator is KDE Invent. For the exact file contents, the read-only inspection used the `KDE/krecipes` GitHub reference copy as a transport because its captured `master` commit and root tree match the canonical snapshot recorded in [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md). That establishes the identified snapshot only; it does not establish equivalence of all refs, history, release archives, or external release tooling.

### In scope

- Root and source CMake entry points, target/source grouping, generated inputs, and install rules.
- Build-time, application-link, runtime plugin/service, test-only, and release-tool dependencies.
- README and INSTALL build/test instructions, test target registration, and release procedure as documented.
- Exact source baseline, evidence links, reproducibility unknowns, and relevant risks.

### Exclusions

No CMake configure, generator, compiler, `make`, CTest, test executable, installer, release script, database client, package resolver, or application was executed. No dependency was installed; no source/build file, package, database, or user data was modified or opened. No target-state architecture, compatibility guarantee, successful build/test claim, merge, or release is proposed.

## 3. Observed build organization

### 3.1 Root project and subdirectories

`CMakeLists.txt` declares `cmake_minimum_required(VERSION 2.8.9)`, names the project `krecipes`, adds the local `cmake` directory to `CMAKE_MODULE_PATH`, and requires `KDE4`. It includes `KDE4Defaults` and `MacroLibrary`, applies Qt/KDE definitions, and adds `src`, `icons`, `pics`, `data`, `layouts`, `mimetypes`, and `doc`.

`INSTALL` contains only a pointer to the historical KDE4 getting-started build guide. The README says KRecipes requires KDE 4.4 or newer and Qt4, and gives APT-based package-name examples; those are historical instructions, not a package lock or currently validated platform specification.

### 3.2 Source targets and generated build inputs

The `src/CMakeLists.txt` groups C++ sources into DTOs, SQL backends, database support, models, importers, exporters, threaded queries, action handlers, widgets, dialogs, domain data blocks, and validators. These are source-list groupings; they do not imply independent libraries or runtime services.

The same file builds:

- `krecipescommon` as a static library containing the shared application, persistence, model, import/export, data-block, widget, dialog, and related code;
- `krecipes`, the main desktop executable, which links `krecipescommon`;
- `nukedb`, conditionally, when `BUILD_NUKEDB` is true. The source CMake file does not itself declare an `option(BUILD_NUKEDB ...)` default; README documents `-DBUILD_NUKEDB=ON`.

KDE4/Qt4 CMake helpers are used for `.ui` files, Qt resources, D-Bus adaptors, and application icons. The handbook uses `kde4_create_handbook`. The precise generator executables and versions resolved by these macros are not identified in project files.

```mermaid
flowchart TD
  Root[Root CMakeLists.txt<br/>CMake 2.8.9 minimum; KDE4 required]
  Root --> Src[src/CMakeLists.txt]
  Root --> Assets[icons / pics / data / layouts]
  Root --> Mime[mimetypes]
  Root --> Docs[doc handbook]
  Src --> Common[static krecipescommon]
  Common --> App[krecipes executable]
  Common --> Tests[19 source-declared test groups]
  Common --> Nuke[nukedb, conditional on BUILD_NUKEDB]
  App --> Install[Desktop executable and KDE/XDG data install rules]
```

The diagram is a build-target grouping view, not a runtime deployment diagram. The runtime application context and D-Bus objects are described separately in [AAR-0006](AAR-0006-system-context-and-component-architecture.md).

### 3.3 Install model

CMake install rules cover the `krecipes` executable, its desktop entry and UI resource, KDE icons, application data/seed files, layouts and XSL/CSS assets, MIME definition, and generated HTML handbook. The conditional `nukedb` target has its own install rule. `krecipescommon` is built as a static library but the inspected source CMake file does not install it as a separate public library.

The inspected tree does not contain a CPack configuration, distro package manifest, RPM/DEB spec, Flatpak/Snap/AppImage recipe, container definition, CMake preset, package lock, or SBOM. The presence of CMake install rules therefore must not be described as proof of a particular distributable package format.

## 4. Dependency and integration boundaries

### 4.1 Build-time and link-time requirements

| Dependency / facility | Source evidence and role | Classification / limits |
|---|---|---|
| CMake | Root minimum version `2.8.9`; root target/subdirectory orchestration | `CONFIRMED` build-system requirement; no maximum or validated current version is stated. |
| KDE4 development environment | `find_package(KDE4 REQUIRED)`, `KDE4Defaults`, `MacroLibrary`, KDE4 include/definition variables and KDE4 helper macros | `CONFIRMED` build-time dependency and application framework; exact release/package set `UNKNOWN`. |
| Qt4 and Qt3Support surface | README states Qt4; Qt SQL/Qt WebKit APIs and Qt4 helpers are used; source enables `QT3_SUPPORT` and `QT3_SUPPORT_WARNINGS` | `CONFIRMED` historical framework generation and compatibility definitions; exact Qt4 minor/patch package and Qt3Support availability `UNKNOWN`. |
| LibXml2 and LibXslt | `find_package(... REQUIRED)` in `src/CMakeLists.txt`; linked into `krecipescommon` and the application | `CONFIRMED` required development/link dependencies; minimum, maximum, and resolved versions `UNKNOWN`. |
| SharedMimeInfo | `find_package(SharedMimeInfo REQUIRED)` with declared minimum `0.20`; MIME install/update helper | `CONFIRMED` build/install integration dependency; exact package/helper versions beyond the minimum `UNKNOWN`. |
| KDECore, KDE3Support, KDEUI, KHTML, QtSql, Qt WebKit, KDE WebKit | Target link lists in `src/CMakeLists.txt` | `CONFIRMED` declared target link dependencies. Actual runtime reachability and compatible package set were not tested. |
| QtTest | Included in `UNIT_TEST_LIBRARIES` for test targets | `CONFIRMED` test-build dependency; package version `UNKNOWN`. |

No compiler family/version, minimum compiler, C++ language standard, explicit `-std` flag, ABI, architecture, generator version, or tested compiler/platform matrix was found in the inspected project build files and README. The source being C++ does not establish a particular language standard.

### 4.2 Runtime plugins, services, and external commands

| Integration | Source-declared boundary | Classification / limits |
|---|---|---|
| Qt SQL database plugins | Backend driver identifiers include `QSQLITE`, `QMYSQL3`, and `QPSQL7`; `QSqlRecipeDB::connect()` enumerates Qt SQL drivers and checks for the selected driver/plugin | `CONFIRMED` source-level driver selection. Installed plugin versions and actual connection success `UNKNOWN`. |
| Database services | SQLite uses a local database file; MySQL and PostgreSQL use server connection settings through Qt SQL | Backend availability depends on selected configuration; server versions and deployment topology `UNKNOWN`. |
| SQLite clients | `sqlite3` is the backup/restore command default; `sqlite` and `sqlite3` are used by the SQLite 2-to-3 converter | External runtime utilities for those operations, not the Qt SQL driver. Versions `UNKNOWN`. |
| MySQL clients | `mysqldump` and `mysql` are the default backup/restore commands | External runtime utilities; MySQL plugin/server are needed only when that backend is used. Versions `UNKNOWN`. |
| PostgreSQL clients | `pg_dump` and `psql` are the default backup/restore commands | External runtime utilities; PostgreSQL plugin/server are needed only when that backend is used. Versions `UNKNOWN`. |
| XML/XSLT | LibXml2/LibXslt are required and linked; XSLT exporter code uses XML/XSLT processing | `CONFIRMED` source dependency; runtime feature behavior not exercised. |
| Web/HTML rendering and printing | Qt WebKit, KDE WebKit and KHTML are linked by the declared targets; exporter/UI source uses HTML-related components | `CONFIRMED` link surface; exact role of every linked component and runtime compatibility are not fully established here. |
| D-Bus | Qt4 D-Bus adaptor generation is declared for the app and `RecipeDB` interfaces; object registration is traced in AAR-0006 | `CONFIRMED` source/build interface; external callers, policy, and live reachability remain runtime-unverified. |

The categories above must not be conflated: a library in a CMake `target_link_libraries()` list is not the same as a dynamically selected SQL driver plugin, database server, or external command-line utility. The complete package/version/transitive-dependency inventory remains in [dependency-inventory.md](../provenance/dependency-inventory.md).

## 5. Documented build and installation procedure

The historical README describes two entry paths:

1. Extract a release archive, create a build directory, run `cmake ..`, `make`, and `make install`.
2. Clone the then-documented KDE development repository, create a build directory, and use the same CMake/Make sequence. It also describes a non-default `CMAKE_INSTALL_PREFIX` example and corresponding environment variables.

The README lists historical APT package names including `kdelibs5-dev`, SQLite development packages, `libxml2-dev`, `libxslt1-dev`, and `libqtwebkit-dev`. These names do not identify exact versions or prove that the packages remain available. `INSTALL` delegates to an external KDE4 guide rather than providing a self-contained toolchain specification.

**Status:** `CONFIRMED` as written historical documentation; `UNKNOWN` as to whether the instructions configure, compile, install, or run on any present-day platform. No command in this section was executed.

## 6. Source-declared verification strategy

### 6.1 Test groups and target registration

The source CMake declares 19 named test groups across four lists: seven importer/exporter programs, nine data-block tests, two database tests, and one UI test. The complete fixture and side-effect inventory is [AAR-0005](AAR-0005-test-and-historical-project-inventory.md) and [EVIDENCE-0020](../evidence/EVIDENCE-0020-test-fixtures-known-issues-history.md).

| Category | Groups | CMake registration | Status in this investigation |
|---|---:|---|---|
| Import/export programs | 7 | `kde4_add_executable()` plus `add_test()`; test data includes the per-program `.txt` fixture and shared `test_photo.jpg`; macro body is explicitly guarded by `if(KDE4_BUILD_TESTS)` | `NOT RUN` |
| Data-block tests | 9 | `kde4_add_unit_test()` with `UNIT_TEST_LIBRARIES` | `NOT RUN` |
| Database tests | 2 | `kde4_add_unit_test()` and Qt resource `dbconfigs.qrc` | `NOT RUN` |
| UI tests | 1 | `kde4_add_unit_test()` | `NOT RUN` |
| **Total** | **19** | Build declarations only | **NOT RUN** |

`UNIT_TEST_LIBRARIES` includes `krecipescommon`, KDECore/KDE3Support, QtSql, QtTest, LibXslt and LibXml2. `TESTS_MYSQL` and `TESTS_POSTGRESQL` are options defaulting to `OFF`; enabling each adds its corresponding test compile definition. The exact test database services and configuration payloads are not validated here.

The README documents `-DKDE4_BUILD_TESTS=ON/OFF`, `make test`, and an example `ctest -VV -R krecipes-database-encoding`. The importer/exporter test macro is explicitly wrapped in `if(KDE4_BUILD_TESTS)`, while the other groups are registered through `kde4_add_unit_test()` without a local conditional in `src/CMakeLists.txt`. Whether the external KDE4 macro applies the same global option to those targets is `UNKNOWN` without inspecting the exact installed macro implementation or configuring the build.

Database tests call destructive database setup paths; see `RISK-0013` and [AAR-0005](AAR-0005-test-and-historical-project-inventory.md). The importer/exporter programs use a fixed `test.txt` output path; see `RISK-0014`. These make an isolated disposable test environment a prerequisite for any later, separately authorized test execution. No real recipe data is approved for testing.

### 6.2 Verification coverage and results

- `CONFIRMED`: CMake source lists and macros declare the 19 groups and the README documents historical commands.
- `CONFIRMED`: the test database setup has destructive behavior and importer/exporter tests write a fixed working-directory path; see AAR-0005/EVIDENCE-0020.
- `UNKNOWN`: which tests historically passed, which release builds ran them, whether an external CI system existed, and which environment/data snapshots were used.
- `CONFIRMED`: the recursive tree inventory for this pinned source snapshot contains no path matching the inspected CI configuration names/locations (GitHub Actions workflow directory, GitLab CI, Travis, Jenkinsfile, AppVeyor, Azure Pipelines, Buildkite, or CMake presets). This is a bounded observation about this tree, not proof that no external CI or KDE-hosted automation ever existed.
- **Execution status:** all 19 test groups are `NOT RUN`; configure/build/runtime/package verification is also `NOT RUN`.

## 7. Historical upstream release procedure

The root `RELEASE-PROCEDURE` says to update `KRECIPES_VERSION` in `src/krecipes_version.h`, prepare a tarball using `releaseme.rb`, use the `kdelibs4` branch of the external `releaseme.git` project, adjust a `krecipesrc` settings file, and invoke `./krecipes.rb`. It then lists uploading the tarball to KDE FTP and SourceForge, requesting an update to bugs.kde.org, announcing on kde-apps.org, and mailing the KDE development and release-team lists.

The pinned version header contains `KRECIPES_VERSION "2.2-git"`, splash major version `2.2`, and revision string `git`. The procedure does not pin the release-tool commit or digest, record a generated tarball checksum/signature, describe package metadata, or provide an automated test/build gate. The source tree does not contain the external `releaseme.rb` project as a vendored dependency.

These are **historical upstream instructions only**. The current state, availability, safety, and exact behavior of the external release tool, KDE FTP, SourceForge, bug tracker, announcement site, and mailing lists were not checked. This repository has no authorized Revival Engineering release; see [releases README](../releases/README.md). Nothing in the upstream procedure grants permission to publish a revival package or release.

## 8. Claims and evidence status

| Claim | Status | Basis / limitation |
|---|---|---|
| The pinned source uses CMake with minimum `2.8.9` and requires KDE4 CMake modules. | `CONFIRMED` | Root `CMakeLists.txt`; EVIDENCE-0015/EVIDENCE-0023. |
| `krecipescommon` is a static target linked by `krecipes`; `nukedb` is conditional. | `CONFIRMED` | `src/CMakeLists.txt`; default of `BUILD_NUKEDB` not declared there. |
| The build requires LibXml2/LibXslt and SharedMimeInfo at minimum `0.20`. | `CONFIRMED` | Source CMake files; exact resolved versions unknown. |
| The project uses Qt4/KDE4 facilities and enables `QT3_SUPPORT`. | `CONFIRMED` | README and `src/CMakeLists.txt`; exact minor versions unknown. |
| Database plugins and external SQL command-line tools form distinct integration boundaries. | `CONFIRMED` | Backend headers/connection and command construction; plugin installation and live service behavior unverified. |
| Historical documentation describes CMake/Make build and install commands, tests, and an external release script. | `CONFIRMED` | README and `RELEASE-PROCEDURE`; execution/success not established. |
| The original project was intended to be built in a KDE4/Qt4-compatible development environment. | `INFERRED` | Consistent CMake package requirements, APIs, links and README statement. This does not identify a valid exact toolchain. |
| A particular compiler, C++ standard, exact Qt/KDE packages, package format, CI matrix, or release tool revision can reproduce an upstream release. | `UNKNOWN` | No lock, build logs, compiler matrix, pinned release tooling, package manifests, or CI workflows in the captured tree. |
| Whether any historical build/test/package ever succeeded in the original project environment. | `UNKNOWN` | No historical CI/build/test logs or reproducible environment have been located in the captured source tree. |

No `HYPOTHESIS` is recorded: this As-Is review makes no target-state or toolchain proposal. No unresolved source conflict was identified in the inspected build/integration/release observations. The absence of a conflict is not proof of completeness; see open questions below.

## 9. Unknowns and reproducibility gaps

The principal unresolved items are:

1. Compiler family/version, C++ language standard, ABI and architecture requirements.
2. Compatible CMake/KDE4/Qt4/Qt3Support minor versions and actual generator tool versions (`moc`, UI/resource and D-Bus generators, handbook tools).
3. Exact LibXml2, LibXslt, SharedMimeInfo, WebKit, KHTML, and transitive package versions.
4. Availability and compatibility of the legacy Qt SQL driver keys and associated database clients/servers.
5. The global/default semantics of `KDE4_BUILD_TESTS` across `kde4_add_unit_test()` and the exact database test profiles historically used.
6. Whether historical CI/build automation existed outside the captured source tree and which results were required for release.
7. Identity, immutable revision, configuration inputs, and generated-output provenance of the external `releaseme.rb` tooling.
8. The archive formats, package metadata, checksums/signatures, supported platforms, and exact artifact promotion/retention steps used for historical releases.

See [unresolved build questions](../provenance/unresolved-build-questions.md) (`BQ-001` through `BQ-018`).

## 10. Implications for preservation and future review

- Preserve the exact source baseline and historical CMake/release files; do not silently modernize the build declarations in an As-Is record.
- Treat the README and release procedure as historical documentation, not executable, validated, or currently approved instructions.
- Keep compile-time libraries, dynamically selected SQL plugins, optional database services, command-line utilities, test-only dependencies, and external release tooling separate in any later dependency assessment.
- Use synthetic data only in any future test profile. The database test setup and fixed `test.txt` behavior must be contained in a disposable workspace before any separately authorized execution.
- A future reproducibility experiment or release-tool review requires separate task-specific written authorization, a reviewed isolation/data policy, and any additional owner decisions required by `AGENTS.md`. This AAR supplies no such authorization and does not select a target platform or dependency set.

## 11. Original review submission state (historical)

At the time this review package was submitted, `AAR-0001` was awaiting the Human Project Owner's G1 decision. The owner subsequently accepted the six-record As-Is baseline with limitations on `2026-12-13`; see the human-acceptance record below. G2 ADR acceptance, G3 implementation authorization, and G4 merge/release approval remain absent.


## Human acceptance — G1

On `2026-12-13`, the Human Project Owner selected **ACCEPT WITH LIMITATIONS** for the six-record As-Is baseline. This AAR is accepted only as a static description of the exact source revision named in its metadata. Its claim classifications, unknowns, contradictions, provenance limitations and execution restrictions are unchanged.

Acceptance does not establish runtime behavior, successful build/test results, historical deployment facts, legal rights, or full-history equivalence. It does not authorize source import, redistribution, implementation, dependency installation, build/test execution, data access, migration, merge, or release. See [G1-REVIEW-KRE-017](../governance/g1-baseline-review-KRE-017.md).
