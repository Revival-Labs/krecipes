# EVIDENCE-0023 — KRecipes Build, Integration, Packaging, and Verification Source Inspection

- **Evidence ID:** `EVIDENCE-0023`
- **Type:** `SOURCE_CODE / BUILD / INTEGRATION / TEST_SOURCE / PACKAGING / RELEASE_PROCEDURE`
- **Inspection date:** `2026-12-13`
- **Canonical repository:** <https://invent.kde.org/unmaintained/krecipes>
- **Canonical immutable commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Canonical root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Preservation capture:** `20261213T123713Z`; [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md)
- **Snapshot comparison:** the `KDE/krecipes` reference-copy `master` commit and root tree match this exact captured snapshot; see [EVIDENCE-0014](EVIDENCE-0014-kde-invent-file-level-license-inventory.md). No equivalence claim is made for other refs/history or release artifacts.
- **Related records:** [AAR-0001](../aar/AAR-0001-build-system-and-dependencies.md), [AAR-0005](../aar/AAR-0005-test-and-historical-project-inventory.md), [AAR-0006](../aar/AAR-0006-system-context-and-component-architecture.md), [EVIDENCE-0015](EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0020](EVIDENCE-0020-test-fixtures-known-issues-history.md), [EVIDENCE-0021](EVIDENCE-0021-system-context-and-runtime-entrypoints.md)
- **Captured by:** AI assistant using read-only GitHub connector retrieval as transport for the exact commit/tree; local owner-supplied archive inventory was read-only
- **Human reviewer / approval:** `NONE`

## 1. Source locators

The following immutable URLs point to the source files/lines at the pinned revision. The URLs use the GitHub reference copy only for file transport; canonical source identity and exact tree equivalence for this snapshot are recorded above and in EVIDENCE-0014.

- Root CMake project and subdirectories: [`CMakeLists.txt`, lines 1–27](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/CMakeLists.txt#L1-L27).
- Source dependency discovery, backend source groups, D-Bus adaptor, and Qt3Support definitions: [`src/CMakeLists.txt`, lines 1–46](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L1-L46).
- Static common library and its link surface: [`src/CMakeLists.txt`, lines 294–317](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L294-L317).
- Test lists, options, registration macros, and test link libraries: [`src/CMakeLists.txt`, lines 319–395](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L319-L395).
- Conditional NukeDB target, main executable, application adaptor, link and install rules: [`src/CMakeLists.txt`, lines 411–463](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt#L411-L463).
- Historical platform/dependency package guidance: [`README`, lines 1–19](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L1-L19).
- Historical archive and source-checkout build/install commands: [`README`, lines 21–75](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L21-L75).
- Historical test options and CTest commands: [`README`, lines 77–112](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L77-L112).
- Historical optional NukeDB build flag: [`README`, lines 133–138](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README#L133-L138).
- Minimal INSTALL pointer: [`INSTALL`, lines 1–4](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/INSTALL#L1-L4).
- Historical upstream release steps: [`RELEASE-PROCEDURE`, lines 1–18](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/RELEASE-PROCEDURE#L1-L18).
- Version string: [`src/krecipes_version.h`, lines 11–15](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes_version.h#L11-L15).
- Handbook helper: [`doc/CMakeLists.txt`, lines 1–2](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/CMakeLists.txt#L1-L2).
- MIME tooling: [`mimetypes/CMakeLists.txt`, lines 1–5](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/mimetypes/CMakeLists.txt#L1-L5).
- Application data install list: [`data/CMakeLists.txt`, line 1](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/data/CMakeLists.txt#L1).
- Layout install list: [`layouts/CMakeLists.txt`, line 1](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/layouts/CMakeLists.txt#L1).
- Icon install helper: [`icons/CMakeLists.txt`, line 1](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/icons/CMakeLists.txt#L1).
- Picture install rule: [`pics/CMakeLists.txt`, lines 1–2](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/pics/CMakeLists.txt#L1-L2).
- Qt SQL runtime plugin discovery: [`qsqlrecipedb.cpp`, lines 80–109](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/qsqlrecipedb.cpp#L80-L109).
- Backend plugin keys and client commands are further linked in [EVIDENCE-0015](EVIDENCE-0015-build-system-toolchain-dependencies.md).

The recursive Git tree inventory was read through the same-commit GitHub reference copy transport at [`git/trees/d67998d70c2544d4d869b636558d9283215757ad?recursive=1`](https://api.github.com/repos/KDE/krecipes/git/trees/d67998d70c2544d4d869b636558d9283215757ad?recursive=1). It reported 650 tree entries and root tree identity `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.

## 2. Direct observations

### 2.1 CMake and targets

1. The root CMake file declares minimum version `2.8.9`, project name `krecipes`, requires KDE4, includes `KDE4Defaults` and `MacroLibrary`, and adds seven subdirectories: `src`, `icons`, `pics`, `data`, `layouts`, `mimetypes`, and `doc`.
2. `src/CMakeLists.txt` requires LibXml2 and LibXslt, enables `QT3_SUPPORT` and `QT3_SUPPORT_WARNINGS`, lists SQLite/MySQL/PostgreSQL backend source groups, and generates a D-Bus adaptor from XML.
3. `krecipescommon` is declared as a static library. Its link list names KDECore, KDE3Support, Qt SQL, LibXslt, LibXml2, Qt WebKit, and KDE WebKit.
4. The `krecipes` executable links `krecipescommon` and additionally names KHTML and KDEUI along with Qt SQL, LibXslt, LibXml2, Qt WebKit, and KDE WebKit.
5. `nukedb` is enclosed by `if(BUILD_NUKEDB)` and has its own install rule. No `option(BUILD_NUKEDB ...)` declaration is present in the inspected `src/CMakeLists.txt`; README documents the `-DBUILD_NUKEDB=ON` flag.
6. KDE4/Qt4 helper names are used for UI files, Qt resources, D-Bus adaptors, app icons and the handbook. `mimetypes/CMakeLists.txt` requires SharedMimeInfo with a minimum version string of `0.20` and calls `update_xdg_mimetypes()`.

### 2.2 Historical build and install instructions

1. README requires KDE 4.4 or newer and Qt4. Its APT-based dependency example names `kdelibs5-dev`, SQLite development packages, LibXml2, LibXslt and Qt WebKit development packages.
2. README describes unpacking a `krecipes-2.x.x.tar.gz` archive, making a `build` directory, then running `cmake ..`, `make`, and `make install`.
3. README separately describes cloning the historical KDE development repository, using the same build/install sequence, setting a non-default install prefix, and uninstalling from the build directory.
4. `INSTALL` provides only an external KDE4 build-guide URL.
5. CMake installs the executable, desktop entry, UI resource, icons, app data, layouts, MIME definition, and generated handbook using KDE/XDG destination variables. The inspected source CMake files do not declare a separate install target for `krecipescommon`.

### 2.3 Verification declarations

1. `src/CMakeLists.txt` names 7 import/export tests, 9 data-block tests, 2 database tests, and 1 UI test: 19 groups in total.
2. The import/export macro creates standalone executables and `add_test()` entries and passes a per-test text fixture plus shared `test_photo.jpg`; this macro body is explicitly guarded by `if(KDE4_BUILD_TESTS)`.
3. Data-block, database, and UI groups use `kde4_add_unit_test()`. Whether the KDE4 macro itself disables these targets when `KDE4_BUILD_TESTS` is false is not established by the project file alone.
4. `TESTS_MYSQL` and `TESTS_POSTGRESQL` are declared with default `OFF`; each enables a test compile definition.
5. README documents `-DKDE4_BUILD_TESTS=ON/OFF`, `make test`, and `ctest -VV -R <name>` examples.
6. Existing [EVIDENCE-0020](EVIDENCE-0020-test-fixtures-known-issues-history.md) documents fixture/configuration metadata and the database-test/fixed-output side effects. No test payload or embedded database configuration value was opened for this evidence item.

### 2.4 Release procedure and version

1. `RELEASE-PROCEDURE` says to update `KRECIPES_VERSION` in `src/krecipes_version.h` and create a tarball using external `releaseme.rb` from `releaseme.git`, selecting the `kdelibs4` branch, adjusting `krecipesrc`, and invoking `./krecipes.rb`.
2. The same document lists uploads to KDE FTP and SourceForge, a bug request for the bugs.kde.org version update, an announcement on kde-apps.org, and mail to the KDE development/release lists.
3. The inspected version header contains `KRECIPES_VERSION "2.2-git"`, major splash version `2.2`, and revision `git`.
4. The external release tool is not vendored in the captured KRecipes tree. Its commit, digest, exact output, and continued availability are not given by `RELEASE-PROCEDURE`.

### 2.5 Tree-level automation/package inventory

The recursive tree response contained 650 entries. The path inventory returned no matches for the checked CI/configuration names or locations: `.github`/GitHub workflows, `.gitlab-ci`, `.travis`, `Jenkinsfile`, AppVeyor, Azure Pipelines, Buildkite, or `CMakePresets.json`. The same checked inventory returned no DEB/RPM package manifest/spec, Flatpak, Snap, AppImage, PKGBUILD, ebuild, CPack, Dockerfile/Containerfile/Compose file, named dependency lockfile, or SBOM descriptor. This observation is bounded to the inspected pinned tree and these path patterns; it does not exclude external KDE infrastructure or artifacts stored elsewhere.

## 3. Claim interpretation

- `CONFIRMED`: source declarations and historical instructions listed in section 2; 19 test groups are source-declared; all build and test commands are documented, not executed; no matching CI/package/container/lock/SBOM paths were found in the enumerated tree under the listed patterns.
- `INFERRED`: a historical build environment must provide a C++ compiler, KDE4/Qt4 development environment, and helper tools compatible with those legacy APIs; actual compatible package combinations are not established.
- `UNKNOWN`: compiler and C++ standard; exact package versions/hashes; generator tools; transitive closure; platform matrix; KDE4 macro behavior for test registration; external CI history; release-tool version; archive formats/signing/checksums; present-day availability of release destinations.
- `HYPOTHESIS`: none recorded. No toolchain or release implementation is proposed by this evidence item.
- `CONTRADICTED`: none identified in the inspected source. No claim of successful configure/build/test/package/release is supported.

## 4. Capture method and integrity notes

This was a static, read-only inspection of source and documentation text at the immutable baseline. Files were retrieved through the GitHub connector using commit `d67998d70c2544d4d869b636558d9283215757ad` because the same commit and root tree are matched to the owner's canonical KDE Invent capture in EVIDENCE-0014. The recursive tree response reported the expected root tree ID. The owner-supplied Revival repository archive was read locally to inspect current documentation and `AGENTS.md`; its SHA-256 is recorded in task authorization `AUTH-KRE-0006`.

No CMake, KDE4 helper, Qt generator, compiler, test, database client, release script, installer, package manager, external upload, or application was executed. No build logs, test outputs, package artifacts, or release tarballs were created. Every build/test/runtime/release result remains unverified or `NOT RUN`.

## 5. Limitations

- GitHub is used as a read-only transport for a single tree already matched to KDE Invent; no general mirror/history equivalence is asserted.
- Source lists and link directives do not prove which dynamic modules or system tools are installed on a user's machine.
- README and `RELEASE-PROCEDURE` are historical project instructions; they do not establish current service availability, active maintainer practice, or a successful historical run.
- The tree-level absence check is limited to the enumerated tree and explicit filename/path patterns. External CI, binary repositories, release systems, and maintainer-hosted automation remain outside this evidence.
- The exact behavior of KDE4-provided CMake macros is not inferred from their names.
- No license, security, dependency vulnerability, or release-readiness conclusion is made.
