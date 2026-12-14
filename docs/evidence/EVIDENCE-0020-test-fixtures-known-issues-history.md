# EVIDENCE-0020 — Test Fixtures, Known-Issue Notes, and Historical Project Records

- **Type:** `SOURCE_CODE` / `TEST_SOURCE` / `DOCUMENTATION` / `HISTORY` / `PRESERVATION_METADATA`
- **Captured on:** `2026-12-13`
- **Canonical source:** KDE Invent KRecipes — <https://invent.kde.org/unmaintained/krecipes>
- **Immutable source revision:** commit `d67998d70c2544d4d869b636558d9283215757ad`
- **Source tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Related AAR:** [AAR-0005](../aar/AAR-0005-test-and-historical-project-inventory.md)
- **Related AARs / evidence:** [AAR-0001](../aar/AAR-0001-build-system-and-dependencies.md), [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md), [AAR-0004](../aar/AAR-0004-user-workflows-and-import-export-formats.md), [EVIDENCE-0011](EVIDENCE-0011-release-archive-metadata.md), [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md), [EVIDENCE-0015](EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0019](EVIDENCE-0019-user-workflows-and-import-export-formats.md)
- **Prepared by:** AI assistant using read-only local archive/Git inspection and the GitHub read-only connector; source archive supplied by the Human Project Owner
- **Integrity / archive note:** Owner-supplied 7-Zip preservation archive SHA-256 `40baa376ce0fd915b788824f3be5cff3d815a23739b610d5307a59263801518f`

## 1. Source identity and observation scope

The captured source bundle resolves the expected canonical `master` commit `d67998d70c2544d4d869b636558d9283215757ad` to tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`. The source identity, 43 advertised refs, capture ID `20261213T123713Z`, and limitations are independently documented in [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md). This record uses the pinned tree only.

The source paths below use immutable GitLab blob locators at the pinned commit. The owner-supplied 7-Zip archive was listed without executing archive contents. A private Git bundle entry was read-only inspected to identify source paths and read selected text/source objects; no source checkout was added to the Revival repository. The test fixture payloads, image payload, and embedded database configuration values were not opened.

## 2. Test group declarations

The `src/CMakeLists.txt` source defines four explicit test lists and the corresponding macros:

- `IMPORT_EXPORT_TESTS`: `kretest`, `mmftest`, `mx2test`, `mxptest`, `nyctest`, `recipemltest`, `rezkonvtest`.
- `DATABLOCKS_TESTS`: `rating`, `ratingcriteria`, `yield`, `unit`, `unitratio`, `unitratiolist`, `weight`, `mixednumber`, `mixednumberrange`.
- `DATABASE_TESTS`: `authors`, `encoding`.
- `UI_TESTS`: `ingredientseditor`.

The import/export macro creates `krecipes-import-export-${_TEST}` targets inside an explicit `if(KDE4_BUILD_TESTS)` block. It supplies the matching `.txt` fixture and `test_photo.jpg` as command arguments. The data-block, database, and UI macros call `kde4_add_unit_test` outside that explicit block. `TESTS_MYSQL` and `TESTS_POSTGRESQL` are declared with default `OFF`; enabling each adds a compile definition consumed by the database test source. `UNIT_TEST_LIBRARIES` links `krecipescommon`, KDE core/KDE3Support, Qt SQL, Qt Test, LibXml2, and LibXslt.

Immutable source locations:

- [`src/CMakeLists.txt` — test lists, macros, options and target registration](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L319-L408)
- [`src/CMakeLists.txt` — optional NukeDB tool](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L411-L428)
- [`src/tests/ui/ingredientseditor.cpp` — GUI QtTest entry and selected in-memory checks](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/ui/ingredientseditor.cpp#L18-L124)
- [`src/tests/import-export/importertest.h` — shared importer helper](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/importertest.h#L25-L42)
- [`src/tests/import-export/checks.h` — selected fields compared by the test helper](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/checks.h#L94-L198)
- [`src/tests/import-export/exportertest.h` — fixed `test.txt` output path](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/exportertest.h#L25-L40)

The four lists contain 19 named groups. This count does not represent individual test slots or outcomes. All 19 groups are `NOT RUN`.

## 3. Database test setup and destructive behavior

Both database test classes load a Qt resource path named `:/sqliterc`, connect to the resulting `RecipeDB`, and call `wipeDatabase()` inside a transaction before tests begin. Optional MySQL and PostgreSQL setups follow the same sequence when their compile definitions are enabled.

- [`authors.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/database/authors.cpp#L25-L84)
- [`encoding.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/database/encoding.cpp#L27-L85)
- [`dbconfigs.qrc`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/database/dbconfigs.qrc#L1-L7)

At the pinned revision, `QSqlRecipeDB::wipeDatabase()` enumerates database tables, skips `db_info`, and executes `DELETE FROM <table>` on all other tables:

- [`qsqlrecipedb.cpp`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L2362-L2372)

The test source falls back to `KStandardDirs::locateLocal("appdata", "krecipes.krecdb")` when no `DBFile` is configured. The embedded contents of `sqliterc`, `mysqlrc`, and `postgresqlrc` were not read; exact database names, paths, users, and passwords remain `UNKNOWN`. The destructive method call and delete loop are `CONFIRMED`; whether an actual test run would target a pre-existing user database is `UNKNOWN`.

## 4. Fixture and side-effect observations

The source tree contains seven importer/exporter `.txt` files and one JPEG fixture. The pinned Git tree records the following blob sizes:

| Path | Bytes |
|---|---:|
| `src/tests/import-export/kretest.txt` | 19,401 |
| `src/tests/import-export/mmftest.txt` | 1,387 |
| `src/tests/import-export/mx2test.txt` | 2,675 |
| `src/tests/import-export/mxptest.txt` | 1,567 |
| `src/tests/import-export/nyctest.txt` | 2,668 |
| `src/tests/import-export/recipemltest.txt` | 4,373 |
| `src/tests/import-export/rezkonvtest.txt` | 1,677 |
| `src/tests/import-export/test_photo.jpg` | 5,330 |

The fixture files are referenced by their corresponding test programs. `kretest.cpp` also attempts to load `test_photo.jpg`; the CMake macro includes the photo path in its argument list for each import/export target. No fixture payload was opened; synthetic-data status and fixture provenance are therefore `UNKNOWN` in this investigation.

`exportertest.h` opens a fixed path named `test.txt` with `QIODevice::WriteOnly`, writes the exporter output, then the round-trip test programs re-import and remove that file. The fixed path and cleanup calls are `CONFIRMED`; the possibility of overwriting an unrelated existing `test.txt` is `INFERRED`. No test was run to determine the CTest working directory or actual collision behavior.

The database resource collection contains `sqliterc` (47 bytes), `mysqlrc` (116 bytes), and `postgresqlrc` (121 bytes). Their names are visible in `dbconfigs.qrc`; values were not read because they may contain sensitive connection information.

## 5. Historical test instructions and tool dependencies

The pinned root `README` documents `-DKDE4_BUILD_TESTS=ON/OFF`, `make test`, `ctest -VV -R <name>`, the database-encoding example, and `-DTESTS_MYSQL=ON -DTESTS_POSTGRESQL=ON`. It also documents MySQL/PostgreSQL setup with a `kreunittests` database and user. The MySQL example grants `ALL` on `*`; the PostgreSQL example changes `pg_hba.conf`. The README repeats the `mysqlrc` path twice in its configuration-file sentence, while the resource collection separately names `postgresqlrc`.

- [`README` — historical test instructions and DB setup](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L77-L110)
- [`README` — NukeDB development utility](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L133-L138)

The README also describes `nukedb` as a large-data database filler, and CMake builds it only when `BUILD_NUKEDB` is enabled. It is not a test group. No setup, CMake, build, test, NukeDB, backup, restore, conversion, or database command was run. All documented test commands remain `NOT RUN`.

## 6. TODO and BUGS records

The root `TODO` opens by calling itself a draft. It contains planned items grouped by historical release lines 2.2.x, 2.3.x, 3.0, 3.1, 3.2 and 3.3, plus older maintainer notes. Topics include Qt3 removal/model-view, KDE Frameworks porting, database version representation, API-v2 design, `MixedNumberRange`, warning/static-analysis cleanup, USDA data, test harness conversion to QtTest, large-database testing, concurrency, importer encodings, and possible product features. These are direct observations of the file contents, not a current backlog.

- [`TODO`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/TODO#L1-L149)

The root `BUGS` lists five undated historical reports: PostgreSQL password handling, instruction autocomplete, MX2 quantity ranges, remote database shutdown/concurrency, and UI sizing for non-English text. No report was validated at runtime or matched to a current issue state.

- [`BUGS`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/BUGS#L1-L27)

## 7. Changelog, source version, tags, and release procedure

The root `ChangeLog` contains version-transition headings from `0.5` through `2.2.0`. It records the move to CTest, data-block unit tests, MX2 tests and fixes, a switch to bugs.kde.org, removal of the internal SQLite backend, and 2.1.0-to-2.2.0 work including transactions, SQLite photo storage, rating persistence, and number-input tests. It includes these historical issue identifiers:

- KDE Bugzilla references: `350075`, `260997`, `355395`, `261163`.
- SourceForge references: `2943981`, `2960133`, `1880424`, `2934428`, `2933497`, `2878934`, `2897458`, `2853112`, `2878946`.

The changelog contains the references but not the ticket bodies or ticket outcomes.

- [`ChangeLog` — 2.1.0-to-2.2.0 changes and issue references](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/ChangeLog#L1-L18)
- [`ChangeLog` — 2.0 transition, CTest and bugs.kde.org notes](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/ChangeLog#L26-L100)
- [`src/krecipes_version.h` — `2.2-git` version marker](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes_version.h#L10-L15)

The captured refs include `v2.0-beta2` (tagger date `2010-11-01`), `v2.0` (tagger date `2014-11-26`), and `v2.1.0` (tagger date `2015-03-23`). The `master` commit timestamp is `2018-12-29T12:21:40+01:00`, and its version header reports `2.2-git`. The newest changelog heading is `2.1.0` to `2.2.0`, but no `2.2.0` tag appears in the 27 captured tag refs; final 2.2.0 publication remains `UNKNOWN`. Existing [EVIDENCE-0009](EVIDENCE-0009-github-history-tree-comparison.md) and [EVIDENCE-0011](EVIDENCE-0011-release-archive-metadata.md) preserve the selected tag and archive metadata observations.

The root `RELEASE-PROCEDURE` describes changing the version header, running KDE's `releaseme.rb` utility from the `kdelibs4` branch, uploading tarballs to KDE FTP and SourceForge, requesting a bugs.kde.org version update, announcing on kde-apps.org, and mailing the KDE developer/release lists. This is a historical procedure; current validity and actual use for a particular release are not established.

- [`RELEASE-PROCEDURE`](https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/RELEASE-PROCEDURE#L1-L17)

## 8. Issue and archive availability

The public GitHub repository `KDE/krecipes` was confirmed as public with `archived=false` on `2026-12-13`. A repository-scoped GitHub Issues search returned zero issues. The project changelog says bug reports were moved to bugs.kde.org; the root `BUGS` file and `ChangeLog` retain historic issue references, but no original ticket body, discussion, attachment, or resolution record was available through the inspected GitHub repository results.

The owner-supplied 7-Zip archive has SHA-256 `40baa376ce0fd915b788824f3be5cff3d815a23739b610d5307a59263801518f`. Its listing contained 68 entries: source-capture metadata/logs and two 30,796,255-byte Git bundle entries under capture directories. No issue export, bugtracker dump, test-result log, or CI test artifact was present in the archive listing. The archive was not unpacked wholesale, and the Git bundles were not redistributed or added to the Revival repository.

The issue search and archive inventory establish only the absence of records in those inspected sources. KDE Bugzilla, SourceForge, mailing lists, and other historical project services were not exhaustively queried; their records remain `UNKNOWN`.

## 9. Limitations and handling

- No test or application command was executed. There are no current test pass/fail results.
- Database configuration contents and recipe fixture payloads were intentionally not opened; no credential, personal recipe, or image content was recorded.
- The exact CTest working directory and `KDE4_BUILD_TESTS=OFF` behavior of KDE's unit-test macros were not evaluated.
- The `TODO` and `BUGS` entries are historical and undated; no item is represented as a current confirmed defect.
- The ticket identifiers in `ChangeLog` are pointers only; ticket bodies and closure states were not retrieved.
- Archive metadata is not evidence that a release archive matches a Git tag or that a historical procedure is still valid.
- No application source, build file, fixture, schema, database, or governance gate was changed.
