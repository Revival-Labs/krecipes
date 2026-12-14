# EVIDENCE-0024 — Modern Stack and Release-Policy Research

- **Evidence type:** Official product and technical documentation (planning research; not runtime or test evidence)
- **Title:** Qt 6 LTS / licensing, SQLite safety, CMake/Ninja, GitHub release provenance and SemVer references
- **Capture date:** `2026-12-13`
- **Captured by:** AI-assisted web research for KRE-017 follow-on planning
- **Related:** Proposed ADR-0001 through ADR-0004; target architecture; branch/version/release policy; KRE-030, KRE-031, KRE-037, KRE-063–065, KRE-073
- **Integrity / locator:** Public URLs below; no local snapshot or checksum was preserved.
- **Limitations:** Documentation states current product capabilities and policies, not that any specific KRecipes build, toolchain or package has been tested. The exact Qt patch level, licensing/maintenance entitlement, compiler, CMake/Ninja versions, SQLite version and GitHub feature availability must be rechecked and pinned at implementation kickoff. This record is technology research, not source/runtime evidence or an accepted ADR.

## 1. Direct observations

| Topic | Direct observation | Source |
|---|---|---|
| Qt LTS | Qt announced Qt 6.12 LTS on 2026-09-30 and describes a five-year maintenance period. The current Qt release page lists 6.12 as the current LTS line. The five-year standard-support table is specifically the Qt Company's commercial-support schedule; do not assume the same entitlement for every Community Edition user. | Qt, “Qt 6.12 LTS Released”: <https://www.qt.io/blog/qt-6.12-released>; Qt release status: <https://doc.qt.io/qt-6/qt-releases.html> |
| Qt desktop platforms | Qt 6.12 publishes a supported-platform matrix for Windows, macOS and Linux, with version/compiler-specific constraints. Qt 6.12 is documented as the last Qt version supporting Windows 10. | Qt, “Supported Platforms”: <https://doc.qt.io/qt-6/supported-platforms.html> |
| Qt Widgets/model-view | Qt Widgets includes mature desktop controls and model/view APIs suitable for dense recipe, catalogue, search and data-entry workflows. | Qt Widgets 6.12: <https://doc.qt.io/qt-6.12/qtwidgets-index.html> |
| Qt licensing | Qt has commercial and open-source licensing paths. The open-source path is module-specific and includes LGPL/GPL obligations; some modules are GPL-only for open-source users. Qt Widgets is listed under LGPLv3 or GPLv2 in its module documentation. Module and distribution compliance must be reviewed before packaging. | Qt, “Qt Licensing”: <https://doc.qt.io/qt-6.12/licensing.html>; Qt Widgets license information: <https://doc.qt.io/qt-6.12/qtwidgets-index.html>; Qt obligations: <https://www.qt.io/development/open-source-lgpl-obligations> |
| SQLite current release | SQLite chronology lists version 3.55.0 dated 2026-12-07. The SQLite project describes that release as a patch-oriented release with substantial recent code churn; it is recorded as the current research snapshot, not an instruction to pin blindly. | SQLite chronology: <https://www.sqlite.org/chronology.html>; SQLite 3.55.0 release notes: <https://www.sqlite.org/releaselog/current.html>; SQLite news: <https://www.sqlite.org/news.html> |
| SQLite foreign keys | Foreign-key constraints are disabled by default for backwards compatibility and must be enabled explicitly on each database connection before transactions. | SQLite, “Foreign Key Support”: <https://www.sqlite.org/foreignkeys.html> |
| SQLite WAL | WAL supports same-host reader/writer concurrency, not network filesystems. The `-wal` sidecar is part of persistent state while connections are active; separating it from the database can lose committed transactions or corrupt the database. | SQLite, “Write-Ahead Logging”: <https://www.sqlite.org/wal.html> |
| SQLite backup | SQLite's Online Backup API can produce a consistent snapshot while a database is in use, avoiding unsafe raw-file copying of an open database. | SQLite, “Online Backup API”: <https://sqlite.org/backup.html> |
| CMake/Ninja | CMake documents Ninja as a native build-file generator that produces `build.ninja`; it supports the normal build, test and install target workflow. | CMake, “Ninja Generator”: <https://cmake.org/cmake/help/latest/generator/Ninja.html> |
| Tauri alternative | Tauri 2 uses a Rust backend with an OS webview and message passing between the webview and native application. This is viable, but introduces a Rust/webview bridge not justified by the accepted desktop-only baseline. | Tauri, “Architecture”: <https://v2.tauri.app/concept/architecture/> |
| Semantic Versioning | SemVer 2.0.0 defines `0.y.z` as initial development and `1.0.0` as the first stable public API baseline; compatible functionality increments minor and fixes increment patch. | Semantic Versioning 2.0.0: <https://semver.org/spec/v2.0.0.html> |
| GitHub immutable releases | GitHub immutable releases lock the release tag and assets after publication and generate a verifiable release attestation containing tag, commit SHA and assets. Availability/settings must be checked for the target repository. | GitHub Docs, “Immutable releases”: <https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases> |
| GitHub build attestations | The current `actions/attest` project generates signed provenance attestations; the older `actions/attest-build-provenance` action is now a wrapper and its own documentation directs new workflows to `actions/attest`. | GitHub, `actions/attest-build-provenance`: <https://github.com/actions/attest-build-provenance>; GitHub attestation action: <https://github.com/actions/attest> |

## 2. Analysis and recommendation (not direct evidence)

The historical product is a data-heavy native desktop application. The leading recommendation remains a **clean-room C++20 / Qt 6.12 LTS / Qt Widgets-model-view modular monolith**, built with CMake and Ninja. This preserves a mature native desktop interaction model without retaining KDE4/Qt4 internals. Linux is the initial packaging target; Windows/macOS support must be selected through the NFR/platform decision and validated against the Qt 6.12 support matrix. Do not select Qt WebEngine, GPL-only add-on modules or other optional modules without an explicit need and license review.

Qt 6.12 is an LTS line, but the project must distinguish commercial support entitlements from community-source availability and module licenses. A release must include Qt license texts, notices and a compliant distribution/relinking approach for the actual modules used. The modern product license remains a separate owner decision under KRE-033.

Use a local-first SQLite database behind repositories and transactional use cases. Turn foreign-key enforcement on for every connection, use explicit schema constraints and migrations, and only enable WAL for tested local-filesystem deployments. Never copy only the main database file while a WAL may contain committed state; use SQLite's Online Backup API or an independently verified journal-aware snapshot strategy. At implementation kickoff select the newest SQLite patch that passes the project's compatibility and data-safety test suite; 3.55.0 is the latest release observed on the capture date, not an automatic pin.

Use CMake presets and Ninja for reproducible developer/CI workflows. Pin external GitHub Actions by full commit SHA. Use `actions/attest` for build provenance and GitHub immutable releases where supported; otherwise require an explicit G4-approved, documented fallback. Tauri 2 remains a credible alternative if a web UI becomes an actual product requirement, but is not recommended for the current desktop reconstruction scope.

The version plan follows SemVer's pre-1.0/stable distinction: deliver working `0.x.x` increments, reserve `1.0.0` for accepted functional parity and data-safety evidence, and put genuinely new features after that in `1.x.x`.

## 3. Capture limitations

- Pages are mutable and were not saved as local snapshots.
- No Qt, CMake, SQLite or Tauri package was installed.
- No compiler, build, test, database or application execution was performed.
- No dependency license compatibility or binary redistribution conclusion is made here.
- No founders' interview, direct founder instruction or independent user research was available; functional intent remains source/handbook-derived and owner-reviewable.
