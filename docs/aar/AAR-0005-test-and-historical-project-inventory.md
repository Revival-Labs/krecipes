# AAR-0005 — Test, Fixture, Known-Issue, and Historical Project Inventory

- **Record ID:** `AAR-0005`
- **Record status:** `ACCEPTED` — accepted by the Human Project Owner for the bounded, static-source As-Is baseline; limitations remain part of the accepted record.
- **Concern:** Historical verification strategy, test dependencies and side effects, known-issue records, and release/development history
- **Project:** KRecipes Revival
- **Baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Source locator:** <https://invent.kde.org/unmaintained/krecipes>
- **Evidence:** [EVIDENCE-0020](../evidence/EVIDENCE-0020-test-fixtures-known-issues-history.md)
- **Related records:** [AAR-0001](AAR-0001-build-system-and-dependencies.md), [AAR-0003](AAR-0003-data-model-and-persistence.md), [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md), [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md), [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md)
- **Author:** AI assistant (preparer; not the human reviewer)
- **Created:** `2026-12-13`.
- **Updated:** `2026-12-13` (KRE-017 review submission).
- **Updated:** `2026-12-13` (KRE-017 review submission).
- **Human reviewer / approval:** Nikolay Iankovich (`NYankovich`; self-identified Human Project Owner; GitHub account-to-person linkage not independently verified); Explicit written owner approval in the project conversation dated `2026-12-13`; this repository record is the durable decision record. No external GitHub comment URL was supplied.
- **Open questions:** [KRE-017 Unresolved Question Register](../governance/unresolved-question-register.md), especially `BQ-018`, `UQ-ARCH-008`, `UQ-ARCH-011`, and `UQ-ARCH-012`.

## 1. Summary

The pinned KRecipes source contains 19 named test groups across four build-source categories: seven importer/exporter programs, nine data-block unit tests, two database tests, and one GUI test. The tests are declared in `src/CMakeLists.txt`; the historical README documents CMake options and CTest commands. None of the tests was executed for this investigation, and every group is therefore recorded as `NOT RUN`.

The database test fixtures are a material destructive-operation risk. Both database test classes connect to configured databases and call `wipeDatabase()` before testing. The implementation deletes rows from every table other than `db_info`. MySQL and PostgreSQL variants are optional at compile time, but SQLite is always selected by the test setup. The embedded configuration files were not opened, so the exact database targets remain `UNKNOWN`. Do not run these tests against any database that has not been deliberately provisioned as disposable.

The repository's root `TODO` explicitly labels itself a draft, and `BUGS` contains undated historical reports. Neither file establishes a currently reproducible defect. The `ChangeLog`, version header, Git tags, release archive metadata, and historical release procedure provide a partial project timeline, but they do not prove that every version mentioned in the changelog was published as a release.

## 2. Scope, method, and interpretation

This record inventories the test groups and their source-visible fixtures, test setup dependencies, documented test commands, potentially destructive side effects, root-level `TODO` and `BUGS` entries, changelog milestones, release instructions, and available issue/archive records.

The inspected source baseline is the captured KDE Invent `master` commit and tree listed above. The source bundle was supplied as part of the owner's preservation archive and inspected read-only through Git objects. The Revival repository ZIP and the accompanying 7-Zip capture archive were also inventoried. No upstream source was added to this Revival repository.

The claim vocabulary remains `CONFIRMED`, `INFERRED`, `HYPOTHESIS`, `UNKNOWN`, and `CONTRADICTED`. For historical records, this AAR additionally uses `HISTORICAL / RUNTIME-UNVERIFIED` as a descriptive qualifier, not a replacement for the claim vocabulary. A statement in an old `TODO`, `BUGS`, or `ChangeLog` is evidence that the project recorded that statement; it is not proof that the behavior remains present in the pinned code.

No application, test executable, script, installer, CMake configuration, build, database client, database, or release utility was executed. No dependency was installed. No recipe fixture payload, image payload, or embedded database configuration value was opened. No real recipe database or personal recipe data was accessed. All tests are `NOT RUN`.

## 3. Test inventory

### 3.1 Inventory summary

| Category | CMake list | Named groups | Target naming pattern | Status |
|---|---|---:|---|---|
| Import/export | `IMPORT_EXPORT_TESTS` | 7 | `krecipes-import-export-${_TEST}` | `NOT RUN` |
| Data blocks | `DATABLOCKS_TESTS` | 9 | `krecipes-datablocks-${_TEST}` | `NOT RUN` |
| Database | `DATABASE_TESTS` | 2 | `krecipes-database-${_TEST}` | `NOT RUN` |
| UI | `UI_TESTS` | 1 | `krecipes-ui-${_TEST}` | `NOT RUN` |
| **Total** | Four explicit CMake lists | **19** | — | **NOT RUN** |

The count is the number of named entries in the four CMake lists, not the number of Qt test slots, data rows, individual assertions, or successful test results.

### 3.2 Importer/exporter programs — 7 groups

The CMake list names `kretest`, `mmftest`, `mx2test`, `mxptest`, `nyctest`, `recipemltest`, and `rezkonvtest`. These are standalone programs with `main()` and `KApplication` setup, not QtTest unit-test classes.

| Program | Source-visible behavior | Input fixture | Export/re-import source | Status |
|---|---|---|---|---|
| `kretest` | KRecipes/Kre importer; reads the shared photo fixture | `kretest.txt`, `test_photo.jpg` | Yes; exports `.kreml` and imports generated `test.txt` | `NOT RUN` |
| `mmftest` | Meal-Master importer | `mmftest.txt` | Yes | `NOT RUN` |
| `mx2test` | MasterCook MX2 importer | `mx2test.txt` | Yes | `NOT RUN` |
| `mxptest` | MasterCook Export/MXP importer | `mxptest.txt` | No exporter path in the test program | `NOT RUN` |
| `nyctest` | Now You're Cooking Generic importer | `nyctest.txt` | No exporter path in the test program | `NOT RUN` |
| `recipemltest` | RecipeML importer | `recipemltest.txt` | Yes | `NOT RUN` |
| `rezkonvtest` | Rezkonv importer | `rezkonvtest.txt` | Yes | `NOT RUN` |

The shared importer helper expects two recipes and compares them against a constructed expected recipe and category tree. The shared field comparer checks selected recipe, rating, category, author, ingredient, preparation-method, and substitute fields. It is not a full-object equality check and does not compare every persisted/domain field; the limitations are described in [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md).

The exporter test helper writes to a fixed `test.txt` path in the process working directory. The five programs that exercise export subsequently re-import and remove that path. A pre-existing file at that path may be overwritten (`INFERRED` from the fixed filename and write-only open); interruption before cleanup may leave the generated file behind (`INFERRED`). The runtime working directory and actual file effects were not checked.

### 3.3 Data-block unit tests — 9 groups

The `DATABLOCKS_TESTS` list contains nine unit-test groups. Each is registered through `kde4_add_unit_test` and has status `NOT RUN`:

| Test group | Source area | Coverage indicated by test source | Status |
|---|---|---|---|
| `rating` | Rating data block | Rating value behavior | `NOT RUN` |
| `ratingcriteria` | Rating-criteria data block | Rating-criteria value behavior | `NOT RUN` |
| `yield` | Yield data block | Yield value behavior | `NOT RUN` |
| `unit` | Unit data block | Unit value behavior | `NOT RUN` |
| `unitratio` | Unit-ratio data block | Unit conversion ratio behavior | `NOT RUN` |
| `unitratiolist` | Unit-ratio-list data block | Ratio collection behavior | `NOT RUN` |
| `weight` | Weight data block | Weight value behavior | `NOT RUN` |
| `mixednumber` | Mixed-number data block | Mixed-number parsing/formatting | `NOT RUN` |
| `mixednumberrange` | Mixed-number-range data block | Range parsing/formatting | `NOT RUN` |

CMake links these targets with `UNIT_TEST_LIBRARIES`, including `krecipescommon`, KDE core/KDE3Support, Qt SQL, Qt Test, LibXml2, and LibXslt. The inspected tests exercise value objects, constructors/accessors, copying/equality, ratings, unit conversion, and mixed-number/range parsing and formatting. No external recipe-file fixture is declared for these groups in the inspected CMake macro.

No separately named group for `Recipe`, `Ingredient`, `CategoryTree`, schema migration, backup/restore, or the database importer appears in these four `src/tests` CMake lists. This is an inventory of the inspected test directory, not proof that no other validation exists elsewhere in the historical project.

### 3.4 Database tests — 2 groups

The `DATABASE_TESTS` list contains two database-facing test groups. Each target embeds the Qt resource collection `dbconfigs.qrc`, which names `sqliterc`, `mysqlrc`, and `postgresqlrc`.

| Test group | Source-visible behavior | Database category | Status |
|---|---|---|---|
| `authors` | Author creation and lookup, including a normal name and a name containing an apostrophe | SQLite by default; optional MySQL/PostgreSQL variants | `NOT RUN` |
| `encoding` | Source-string encoding and insertion/retrieval of Latin-1 and non-Latin-1 ingredient-property names | SQLite by default; optional MySQL/PostgreSQL variants | `NOT RUN` |

SQLite is configured in both test classes. MySQL and PostgreSQL test slots are conditionally compiled using `KRE_TESTS_MYSQL` and `KRE_TESTS_POSTGRESQL`.
- CMake declares `TESTS_MYSQL` and `TESTS_POSTGRESQL` with default `OFF`; enabling them adds the corresponding compile definitions.

Both test classes' `initTestCase()` methods connect to the configured databases, start a transaction, call `wipeDatabase()`, and commit. At the pinned source revision, `QSqlRecipeDB::wipeDatabase()` enumerates the database tables, skips only `db_info`, and executes `DELETE FROM` for every other table. This is a source-confirmed data-erasure operation, not a harmless fixture reset. The tests must not be run against a real user database or an unverified connection target.

The test source falls back to `KStandardDirs::locateLocal("appdata", "krecipes.krecdb")` when no `DBFile` setting is supplied. The embedded `.rc` contents were deliberately not read because they may contain connection details or credentials; therefore whether this fallback is used by the shipped `sqliterc`, and which exact database each resource selects, remain `UNKNOWN`.

### 3.5 UI test — 1 group

The `UI_TESTS` list contains one UI/other test group:

| Test group | Source-visible behavior | Status |
|---|---|---|
| `ingredientseditor` | Uses `QTEST_KDEMAIN(Test_IngredientsEditor, GUI)` and checks loading/dumping an in-memory ingredient list, including amounts, units, groups, substitutes, and preparation methods | `NOT RUN` |

The GUI test category implies a GUI-capable Qt/KDE test environment; whether a display server or a particular platform plugin is needed in a future isolated setup is `UNKNOWN` until separately reviewed.

## 4. Fixture and data dependency inventory

### 4.1 Import/export fixture paths

The CMake macro passes the corresponding `.txt` fixture and `test_photo.jpg` to each importer/exporter test command. Test source also refers to fixture basenames. The visible source fixture inventory is:

| Path | Size in pinned Git tree | Used by source | Payload handling |
|---|---:|---|---|
| `src/tests/import-export/kretest.txt` | 19,401 bytes | `kretest` | Contents not inspected |
| `src/tests/import-export/mmftest.txt` | 1,387 bytes | `mmftest` | Contents not inspected |
| `src/tests/import-export/mx2test.txt` | 2,675 bytes | `mx2test` | Contents not inspected |
| `src/tests/import-export/mxptest.txt` | 1,567 bytes | `mxptest` | Contents not inspected |
| `src/tests/import-export/nyctest.txt` | 2,668 bytes | `nyctest` | Contents not inspected |
| `src/tests/import-export/recipemltest.txt` | 4,373 bytes | `recipemltest` | Contents not inspected |
| `src/tests/import-export/rezkonvtest.txt` | 1,677 bytes | `rezkonvtest` | Contents not inspected |
| `src/tests/import-export/test_photo.jpg` | 5,330 bytes | Explicitly opened by `kretest`; also listed in the common CMake test arguments | Contents not inspected |

These files are tracked as source-tree fixtures, but their contents and provenance were not assessed in this task. Whether all recipe text is synthetic and safe to reproduce is therefore `UNKNOWN`. Do not copy fixture payloads into public records or use them as a substitute for an owner-approved synthetic dataset.

### 4.2 Database configuration resources

`src/tests/database/dbconfigs.qrc` embeds three resources: `sqliterc` (47 bytes), `mysqlrc` (116 bytes), and `postgresqlrc` (121 bytes). Only names and Git object metadata were inventoried. Their values, hosts, database names, usernames, passwords, and SQLite file paths were not opened. The exact test database targets remain `UNKNOWN`.

### 4.3 Other data-generation tooling

`BUILD_NUKEDB` conditionally builds a separate `nukedb` development utility. The README describes it as a tool that fills a KRecipes database with large amounts of data. It is not one of the 19 test groups and is not included in the test count. It is a potentially destructive/high-impact data-generation tool and was not built or run.

## 5. Documented test setup and commands

The historical README describes the following test workflow:

- `cmake .. -DKDE4_BUILD_TESTS=ON` to include the tests, or `-DKDE4_BUILD_TESTS=OFF` to exclude them;
- `make test` to execute the test suite;
- `ctest -VV -R <name>` to run a selected test verbosely, with `ctest -VV -R krecipes-database-encoding` as its example;
- `-DTESTS_MYSQL=ON -DTESTS_POSTGRESQL=ON` to enable optional MySQL and PostgreSQL test variants.

These are historical instructions, not approved commands for the current host. None was run. The README's sentence describing the MySQL and PostgreSQL test configuration files repeats `mysqlrc` twice; CMake's resource collection also contains `postgresqlrc`. This is a documentation inconsistency, not evidence that the PostgreSQL resource is missing.

The documented MySQL setup creates a database named `kreunittests`, creates a user, and grants `ALL` on `*`; PostgreSQL instructions create a database/user and modify `pg_hba.conf`. These instructions do not define a disposable container, isolated host, cleanup policy, or least-privilege boundary. Do not copy them into an operational runbook without a separately approved safe test environment and permission review.

The commands `make test`, `ctest -VV -R ...`, CMake configure/build commands, all individual test executables, optional MySQL/PostgreSQL test variants, `nukedb`, backup/restore commands, and `--convert-sqlite3` were all `NOT RUN`.

## 6. Historical known-issue and technical-debt notes

### 6.1 Root `TODO`

The file begins by saying it is a draft intended to give a rough idea of planned work. It groups ideas under historical release lines rather than a dated or maintained issue workflow:

- **2.2.x / 2.3.x:** further removal of KDE/Qt 3 support, migration of GUI lists to model/view, changes to the left navigation panel, and generic bug fixing.
- **3.0:** port to KDE Frameworks.
- **3.1 mandatory list:** database version type change from floating-point to string; possible adoption of the API-v2 design; replacement of old amount/offset handling with `MixedNumberRange`; follow-up deprecation/removal steps; possible database schema changes; Krazy findings, source TODO/FIXME review, compiler warnings, third-party file provenance comments, and USDA database update.
- **3.1 brainstorming:** port importer/exporter programs to QtTest; print ordering; D-Bus actions; SQL query and database encoding ideas; concurrent database access; XSLT alternative.
- **3.2 brainstorming:** MMF encoding selection; large-database testing; concurrent access; plural forms; setup-assistant persistence; hidden merge features; sample-data localization; API documentation.
- **3.3 brainstorming:** Akonadi, password handling, calendar/meal planning, comments, Nepomuk, recipe tags, trash, cost management, and other product ideas.
- **Older maintainer notes:** command-line interface, recipe revisions, cookbook/navigation improvements, database maintenance, export warnings, and other historical ideas.

These entries are `CONFIRMED` as text present in the pinned `TODO`; whether any item remained open, was implemented elsewhere, or was superseded by later work is `UNKNOWN`. They are not imported as a current backlog.

### 6.2 Root `BUGS`

The pinned `BUGS` file contains five undated historical reports:

1. PostgreSQL may silently fail on Debian when no password is supplied.
2. Autocompletion does not work for recipe instructions.
3. The MX2 exporter test reportedly fails for quantity ranges; the note discusses inconsistent external MasterCook handling of ranges.
4. Remote-database shutdown may lead to unpredictable behavior or a crash; the note says remote access is supported but concurrent access is not.
5. UI windows with non-English messages may exceed 800×600 even where English windows fit.

Presence of these entries is `CONFIRMED`; their current status, reproducibility, affected release range, and resolution history are `UNKNOWN`. In particular, the MX2 note must not be represented as a current confirmed failure: later changelog entries mention MX2 test work, and the pinned tree contains `mx2test.cpp`, but no test was run and no test result is available.

### 6.3 `ChangeLog` milestones and referenced issue IDs

The changelog contains version-transition sections from `0.5` through `2.2.0`, without dates on those section headings. It records, among other items:

- the 2.0-beta1 transition to CTest and added data-block unit tests;
- the addition of the MX2 exporter and subsequent importer/exporter test fixes;
- a change to use bugs.kde.org for bug reports;
- removal of the internal SQLite backend in the 2.1.0 transition;
- transactions for recipe saves and imports, SQLite photo storage, rating persistence, and number-input/unit tests in the 2.1.0-to-2.2.0 section.

The changelog contains issue-number references, not the corresponding ticket bodies. Referenced identifiers include KDE Bugzilla IDs `350075`, `260997`, `355395`, and `261163`, and SourceForge IDs `2943981`, `2960133`, `1880424`, `2934428`, `2933497`, `2878934`, `2897458`, `2853112`, and `2878946`. Their historical text references are `CONFIRMED`; issue content, closure state, and final resolution evidence were not retrieved.

## 7. Release and development timeline

| Evidence | Date / version | Supported statement | Limitation |
|---|---|---|---|
| `ChangeLog` | Version transitions `0.5` → `2.2.0` | The file records a sequence of historical changes up to a section titled `Changes from 2.1.0 to 2.2.0`. | Section headings have no release dates and do not by themselves prove publication. |
| Git tag `v2.0-beta2` | Tagger `2010-11-01`; target commit `2010-11-01` | An annotated version tag exists in the captured refs. | Tag presence does not establish a matching SourceForge archive checksum. |
| Git tag `v2.0` | Tagger `2014-11-26`; target commit `2014-11-25` | An annotated `Release 2.0` tag exists in captured refs. | The archive bytes were not compared with the tag tree. |
| Git tag `v2.1.0` | Tagger `2015-03-23`; target commit `2015-03-19` | An annotated `Tag release of version 2.1.0` exists in captured refs. | The tag does not prove equivalence with a separately published source archive. |
| Pinned `master` | Commit timestamp `2018-12-29T12:21:40+01:00`; version header `2.2-git` | The captured master source identifies itself as a `2.2-git` development build. | The latest changelog heading says `2.2.0`, but no `2.2.0` tag appears in the 27 captured tag refs; publication of a final 2.2.0 release is `UNKNOWN`. |
| SourceForge / Debian archive metadata | SourceForge listing's latest folder `2.0-beta2`; Debian has `2.1.0` source package metadata | Existing [EVIDENCE-0011](../evidence/EVIDENCE-0011-release-archive-metadata.md) records the observed archive listings. | SourceForge and Debian listings are not a complete record of every KDE release; no archive bytes were compared here. |

The source's `RELEASE-PROCEDURE` describes updating `krecipes_version.h`, using the KDE `releaseme.rb` utility on its `kdelibs4` branch, uploading a tarball to KDE FTP and SourceForge, opening a KDE sysadmin bug to add the new version to bugs.kde.org, announcing on kde-apps.org, and mailing the KDE developer/release lists. This is a historical procedure file. Whether it remained current at the pinned revision or was followed for any given release is `UNKNOWN`. No release script was executed, no tarball was built, and no release was prepared or published.

## 8. Available issue and archive records

- The public `KDE/krecipes` GitHub repository metadata was read on `2026-12-13`; the repository is public and reports `archived=false`. A repository-scoped GitHub Issues search returned zero results. This does not establish that KDE Bugzilla or SourceForge contained no historical tickets.
- The owner's supplied 7-Zip preservation archive contains source-capture bundles and capture metadata/logs. Its directory listing contained no issue export, bugtracker dump, archived ticket attachments, test-result logs, or historical CI report.
- The source changelog and root `BUGS` file contain historical ticket identifiers and issue statements, but not the original issue discussions or their outcomes.
- The historic release/archive metadata in [EVIDENCE-0011](../evidence/EVIDENCE-0011-release-archive-metadata.md) records listings only; no release archive bytes were downloaded or compared as part of KRE-013.

Accordingly, original KDE Bugzilla and SourceForge issue contents, comments, attachments, historical status changes, and any ticket set not present in the supplied materials remain `UNKNOWN`.

## 9. Risks and safety constraints

| Concern | Claim status | Evidence-backed observation | Unresolved impact / handling |
|---|---|---|---|
| Database tests can erase configured database contents | `CONFIRMED` | Both database test classes call `wipeDatabase()` and commit; `QSqlRecipeDB::wipeDatabase()` issues `DELETE FROM` for every table except `db_info`. | Exact config targets are `UNKNOWN`. Do not run until every target is reviewed and disposable, isolated databases are provisioned, and credentials are scoped. Tracked as `RISK-0013`. |
| Import/export tests use a fixed working-directory output path | `CONFIRMED` | The shared exporter test helper writes `test.txt`; the round-trip programs later remove it. | Overwriting an existing file or leaving output after interruption is `INFERRED`. If later authorized, use a dedicated temporary working directory. Tracked as `RISK-0014`. |
| Recipe fixture or DB configuration contents may be sensitive | `UNKNOWN` | Source tree contains recipe text fixtures, an image, and embedded database configuration resources; payloads/values were not inspected. | Preserve the no-personal-data rule; do not publish payloads or configuration values without an approved review. Existing `RISK-0005` remains applicable. |
| Historical DB setup instructions grant broad access | `CONFIRMED` | README's MySQL example grants `ALL` on `*`; PostgreSQL example changes `pg_hba.conf`. | Treat as historical setup notes only. Do not reuse without least-privilege and environment isolation review. |
| Historical TODO/BUGS may be mistaken for current defects | `CONFIRMED` | `TODO` calls itself a draft; `BUGS` entries are undated. | Keep status historical/runtime-unverified until individually validated under a separate authorization. |

## 10. Unresolved questions

1. What were the exact historical `sqliterc`, `mysqlrc`, and `postgresqlrc` targets, and were they always isolated disposable databases?
2. Are the recipe-text and image fixtures wholly synthetic, and what are their provenance and redistribution terms?
3. Under `KDE4_BUILD_TESTS=OFF`, do the `kde4_add_unit_test` macros suppress the data-block, database, and UI targets as the README implies? The explicit `if(KDE4_BUILD_TESTS)` in `src/CMakeLists.txt` surrounds the importer/exporter macro; actual CMake macro behavior was not evaluated.
4. What working directory does CTest use for importer/exporter tests, and can their fixed `test.txt` output collide with another file?
5. Which historical BUGS/TODO entries were fixed, rejected, or superseded after the recorded notes?
6. What are the contents and final states of the referenced bugs.kde.org and SourceForge tickets?
7. Was a final KRecipes 2.2.0 release published, given the `2.2.0` changelog heading and `2.2-git` source version marker but no observed `2.2.0` tag in the captured refs?
8. Was the recorded `RELEASE-PROCEDURE` still authoritative for the final development snapshot?
9. Did historical CI, build logs, or test-result archives exist outside the owner-supplied materials?

## 11. Implications for later characterization

This inventory does not authorize or recommend executing the legacy suite. Any future test-execution task must first review and replace or strictly isolate the database resource configuration, ensure that all database tests can only reach disposable datasets, use a dedicated working directory for tests that create `test.txt`, inspect fixture provenance and privacy, and define the exact dependency/toolchain environment. A test result must be captured with the exact source SHA, configuration, commands, environment, database setup, and cleanup evidence. A successful importer/exporter run would still establish only the selected fixture and compared field set, not a general round-trip guarantee.

The historical TODO and BUGS files should be treated as leads for individual evidence-backed investigations, not copied into a new active backlog without checking later source and changelog history.

## 12. Review state and limitations

- This AAR is `ACCEPTED` as a source/test/history inventory within the G1 As-Is baseline; every test group remains `NOT RUN`.
- Source and tree identity are pinned to the captured KDE Invent `master` commit/tree; broader history equivalence limitations remain as recorded in earlier evidence.
- All 19 test groups are `NOT RUN`; no current pass/fail state is asserted.
- Fixture payloads and embedded database configuration values were not inspected.
- No application, test, script, CMake configuration, build, database, migration, backup/restore, converter, or release utility was executed.
- No source file, build file, fixture, database, release artifact, or application interface was changed.
- No governance gate or owner decision was changed.

The Human Project Owner accepted this record with limitations for G1. The destructive test setup, privacy unknowns, historic issue status, and unverified release details remain visible and unresolved.


## Human acceptance — G1

On `2026-12-13`, the Human Project Owner selected **ACCEPT WITH LIMITATIONS** for the six-record As-Is baseline. This AAR is accepted only as a static description of the exact source revision named in its metadata. Its claim classifications, unknowns, contradictions, provenance limitations and execution restrictions are unchanged.

Acceptance does not establish runtime behavior, successful build/test results, historical deployment facts, legal rights, or full-history equivalence. It does not authorize source import, redistribution, implementation, dependency installation, build/test execution, data access, migration, merge, or release. See [G1-REVIEW-KRE-017](../governance/g1-baseline-review-KRE-017.md).
