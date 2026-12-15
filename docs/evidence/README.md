# Evidence Register

This register contains traceable records supporting material claims in the project. Every evidence item identifies the source, revision or access date, direct observation, and limitations.

For the consolidated KRE-017 mapping from AAR concerns to supporting records, see the [As-Is Evidence Coverage Matrix](coverage-matrix.md). The matrix records superseded observations, evidence-quality gaps and the limits of source-only evidence; it does not replace the individual evidence items.

## Claim statuses

Use `CONFIRMED`, `INFERRED`, `HYPOTHESIS`, `UNKNOWN`, or `CONTRADICTED` in AARs and investigations. Evidence records describe what a source directly shows; interpretation belongs in linked claims and reports.

## Initial evidence

| ID | Title | Type | Primary use |
|---|---|---|---|
| [EVIDENCE-0001](EVIDENCE-0001-kde-app-catalog.md) | KDE application catalogue | DOCUMENTATION | Product purpose, feature summary, official maintenance status, KDE license label |
| [EVIDENCE-0002](EVIDENCE-0002-github-reference-copy.md) | GitHub reference copy metadata and history | HISTORY | Secondary reference identity, branch head, commit/tree SHA, repository metadata |
| [EVIDENCE-0003](EVIDENCE-0003-readme-build-requirements.md) | GitHub reference README and build requirements | DOCUMENTATION | Historical requirements, build instructions, documented test setup |
| [EVIDENCE-0004](EVIDENCE-0004-build-source-inventory.md) | Build source inventory | SOURCE_CODE | Source grouping and dependencies listed by CMake |
| [EVIDENCE-0005](EVIDENCE-0005-license-material.md) | GitHub reference copy license material | DOCUMENTATION | GPL/LGPL license files and unresolved scope |
| [EVIDENCE-0006](EVIDENCE-0006-kde-invent-source-identity.md) | KDE Invent source identity and metadata retrieval limits | DOCUMENTATION / HISTORY | Official source-link identity, unmaintained path/classification, canonical metadata unknowns and access limitations |
| [EVIDENCE-0007](EVIDENCE-0007-github-reference-copy-refs.md) | GitHub reference-copy refs recheck | HISTORY | Secondary-only branch/tag refs and pinned GitHub master commit/tree; not canonical KDE Invent evidence |
| [EVIDENCE-0008](EVIDENCE-0008-revival-methodology-revision.md) | Revival Methodology revision and adoption comparison | HISTORY / DOCUMENTATION | Exact commit/tree pin, declared version, tag/release state, standards comparison, and adoption limitations |
| [EVIDENCE-0009](EVIDENCE-0009-github-history-tree-comparison.md) | GitHub reference-copy commit graph and tree comparison | HISTORY | Immutable release tag targets, commit ancestry, tree object comparisons, and GitHub-only history limits |
| [EVIDENCE-0010](EVIDENCE-0010-kde-anongit-retirement.md) | KDE anongit retirement and HTTPS redirect policy | HISTORY / DOCUMENTATION | KDE-wide 2020 infrastructure notice and unresolved KRecipes-specific redirect target |
| [EVIDENCE-0012](EVIDENCE-0012-git-preservation-command-semantics.md) | Official Git preservation command semantics | DOCUMENTATION / TOOLING | Scope and limitations of mirror, bundle, and object-integrity commands used in the owner-approved KRE-005 preservation procedure |
| [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md) | KDE Invent KRecipes private preservation capture | PRESERVATION / HISTORY / INTEGRITY | Captured KDE Invent HEAD and advertised refs, private bundle digest, integrity verification, and explicit capture limits |
| [EVIDENCE-0014](EVIDENCE-0014-kde-invent-file-level-license-inventory.md) | KDE Invent KRecipes file-level license and third-party inventory | SOURCE_CODE / LICENSING / PROVENANCE | Captured master tree identity, exact GitHub tree comparison, path-level notices, third-party material and unresolved rights |
| [EVIDENCE-0015](EVIDENCE-0015-build-system-toolchain-dependencies.md) | KDE Invent KRecipes build system, toolchain and dependency inventory | SOURCE_CODE / BUILD / DEPENDENCIES | CMake entry points, build helpers, compiler/language evidence, linked libraries, database drivers, generated sources, conditional targets and build unknowns |
| [EVIDENCE-0016](EVIDENCE-0016-owner-identity-and-asset-license-direction.md) | Human Project Owner identity and image/icon license direction | GOVERNANCE / LICENSING DECISION | Owner self-identification and project-directed treatment of all image assets under the predominant explicit application-code notice |
| [EVIDENCE-0017](EVIDENCE-0017-source-tree-and-component-boundaries.md) | KRecipes source tree and component boundary inspection | SOURCE_CODE / ARCHITECTURE / BUILD | Pinned tree inventory, source-supported logical components, runtime coupling, legacy markers and unresolved dependency/cycle limits |
| [EVIDENCE-0018](EVIDENCE-0018-recipe-data-model-and-persistence.md) | KRecipes recipe data model and persistence inspection | SOURCE_CODE / DATA_MODEL / PERSISTENCE / MIGRATION | Recipe/entity model, 21-table schema, SQLite/MySQL/PostgreSQL differences, transaction and migration paths, backup/restore and source-level data-loss findings |
| [EVIDENCE-0019](EVIDENCE-0019-user-workflows-and-import-export-formats.md) | KRecipes user workflows and import/export format inspection | SOURCE_CODE / DOCUMENTATION / TEST_SOURCE / UI_WORKFLOW / FORMAT_MAPPING | Handbook-to-source workflow map, UI/domain paths, file/database importer and exporter matrix, format mappings and losses, and test-source coverage limits |
| [EVIDENCE-0020](EVIDENCE-0020-test-fixtures-known-issues-history.md) | KRecipes tests, fixtures, known issues and historical project records | SOURCE_CODE / TEST_SOURCE / DOCUMENTATION / HISTORY / PRESERVATION_METADATA | Immutable CMake test inventory, fixture/config resource metadata, destructive database-test path, fixed output-file behavior, historical TODO/BUGS/ChangeLog/release notes, archive and issue-search limits |
| [EVIDENCE-0021](EVIDENCE-0021-system-context-and-runtime-entrypoints.md) | KRecipes system context and runtime entry points | SOURCE_CODE / ARCHITECTURE / EXTERNAL_INTERFACE / BUILD / DOCUMENTATION | Application bootstrap, window/view composition, backend selection, Qt SQL settings, session D-Bus objects and interfaces, desktop metadata, static-library grouping, and runtime-verification limits |
| [EVIDENCE-0022](EVIDENCE-0022-data-ownership-and-persistence-lifecycle.md) | KRecipes data ownership and persistence lifecycle | SOURCE_CODE / DATA_MODEL / PERSISTENCE / DATA_HANDLING / SECURITY_REVIEW | Backend selection/configuration, optional initialization and USDA paths, seed data, gzip backups, destructive restore/cancellation semantics, MySQL password argument construction and SQLite 2-to-3 conversion; no private data accessed |
| [EVIDENCE-0023](EVIDENCE-0023-build-integration-packaging-verification.md) | KRecipes build, integration, packaging and verification source inspection | SOURCE_CODE / BUILD / INTEGRATION / TEST_SOURCE / PACKAGING / RELEASE_PROCEDURE | Immutable CMake target/installation structure, build and runtime dependency classes, README verification commands, 19 source-declared test groups, historical external release-tool procedure, and bounded absence of CI/package metadata; no build/test/release executed |
| [EVIDENCE-0024](EVIDENCE-0024-modern-stack-and-release-tooling-research.md) | Modern stack and release-policy research | OFFICIAL_DOCUMENTATION / TECHNOLOGY_RESEARCH | Earlier Qt/C++ recommendation plus release-policy and tooling research; retained as historical planning context, not the selected target stack |
| [EVIDENCE-0025](EVIDENCE-0025-modern-stack-and-toolchain-validation.md) | Owner-selected immutable modern stack and toolchain validation | OFFICIAL_DOCUMENTATION / TECHNOLOGY_RESEARCH / TOOLCHAIN | Source-backed release metadata, minimum toolchain requirements, Qt platform and licensing constraints for the owner-selected Rust + Qt 6 Widgets + CXX-Qt baseline; no KRecipes build or test evidence |
| [EVIDENCE-0026](EVIDENCE-0026-sqlite-storage-and-rusqlite-validation.md) | SQLite storage, journal, backup API and rusqlite validation | OFFICIAL_DOCUMENTATION / DATABASE / BACKUP / RUST_DEPENDENCY | Official SQLite WAL, PRAGMA, foreign-key and Online Backup API guarantees plus dated rusqlite feature/MSRV/license metadata; no KRecipes database/build/test evidence |
| [EVIDENCE-0027](EVIDENCE-0027-rust-storage-dependency-metadata.md) | Rust SHA-256 dependency metadata | OFFICIAL_PACKAGE_DOCUMENTATION / RUST_DEPENDENCY / LICENSING | sha2 0.11.3 SHA-256 API, release metadata and declared license options; no KRecipes dependency resolution, build, license-closure review or test evidence |

## Handling rules

- Do not store secrets, private correspondence, personal data, or sensitive database content here.
- Prefer immutable source URLs and preserve checksums for captured artifacts.
- For mutable web pages, record an access date and preserve a permitted snapshot where appropriate.
- Do not treat AI summaries as primary evidence.
- For every new evidence item, record the fields required by the pinned-review [Evidence Register standard](https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/evidence-standard.md): source and immutable locator, precise location, direct observation, related claims/records, capture date and responsible person/tool, integrity details where practical, and limitations.
- If a historical entry does not identify its capture person/tool, keep that attribution `UNKNOWN`; do not infer or backfill it without evidence.
- Add new IDs; never reuse an existing ID for a different artifact.
