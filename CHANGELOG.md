# Changelog

All notable changes to the KRecipes Revival project records are documented here. This changelog does not describe releases of the original KRecipes application.

## [0.1.0] - 2026-12-13

### Added

- Initial project repository documentation and governance scaffold.
- Project-specific `AGENTS.md` and narrow documentation-only authorization boundaries.
- Upstream identity record pinned to the observed `KDE/krecipes` master commit.
- Initial provenance, license inventory, risk register, and evidence records.
- AAR, ADR, investigation, recovery, migration, and validation record directories.

### Not done

- No upstream source tree or release artifact imported.
- No legacy code executed, dependencies installed, build attempted, or tests run.
- No architecture baseline accepted and no ADR proposed or accepted.
- No modernization or new functionality implemented.

## Unreleased

### KRE-017 G1 acceptance and modern reconstruction planning

- Record the Human Project Owner's explicit `ACCEPT WITH LIMITATIONS` decision for the six AARs; mark the bounded static baseline accepted and update G1. G2/G3/G4 remain unapproved.
- Define the clean-room KRecipes Modern functional reconstruction baseline from the accepted handbook/source evidence, retaining runtime and founder-intent limitations.
- Add proposed Qt 6/C++20/Widgets/CMake/local SQLite architecture ADRs, an independent modern/legacy branch model, separate GitHub Release channels, and a `0.x.x` to `1.x.x` version policy. All target-state ADRs remain `PROPOSED` pending G2.
- Redesign the plan as M0–M16 with product requirements, G2 decisions, modern implementation slices, 0.x releases, 1.0.0 parity acceptance and a post-1.0 1.x backlog. Supersede KRE-018–KRE-025 with explicit replacement mappings.
- Add KRE-072 to resolve stale `AGENTS.md` status/source statements only after separate owner approval; keep the instruction file unchanged in this task.
- Add a dedicated M16 legacy preservation branch/Release lane (KRE-073/KRE-074) with fail-closed publication gates, separate from the modern `main`/0.x/1.x release train.
- Add EVIDENCE-0024 and AUTH-KRE-0008. Legacy source/assets/data redistribution remains blocked pending rights clearance and separate authorization; no implementation, build, test, database or release was performed.

- Consolidate the six source-revision-scoped AARs into a KRE-017 baseline index and evidence coverage matrix; add a unified unresolved-question register covering build, runtime, data, provenance, rights and governance gaps.
- At the initial review-package submission, present the six AARs for human review and retain G1 as pending. The later explicit owner decision and acceptance-status changes are recorded in the first KRE-017 entry above.
- Preserve the exact KDE Invent `master` commit/tree boundary, historical evidence supersession, stale/inconsistent governance wording, unresolved licensing and provenance limits, and all 19 test groups as `NOT RUN`.
- Record one-time documentation-only AUTH-KRE-0007 and RISK-0019. The original review-preparation pass did not alter `AGENTS.md`, source/build files, data, or methodology-adoption state. The Human Project Owner's later G1 decision and the resulting `gate-status.md` update are recorded in the KRE-017 acceptance entry above. No build, test, runtime or data operation was executed.

- Expand the existing draft AAR-0001 for KRE-016 to cover CMake target structure, build/link/runtime/test/release dependency boundaries, installation rules, the 19 source-declared test groups, and the historical upstream release procedure.
- Add EVIDENCE-0023 with immutable source links for build/integration/packaging/verification observations; extend the dependency and unresolved-build inventories and keep all configure/build/test/package/release checks `NOT RUN`.
- Record one-time documentation-only AUTH-KRE-0006 and add RISK-0018 for the unpinned external upstream release tooling and missing artifact-provenance details. No source/build files or governance gate statuses changed.

- Record the owner-completed KDE Invent KRecipes private preservation capture, its SHA-256 digest, advertised refs, integrity results, storage waiver, and explicit omissions.
- Consolidate KRE-007 preservation verification and manifest work into KRE-006; redirect downstream dependencies to KRE-006.
- Keep the private upstream bundle outside the Revival repository and preserve unresolved licensing/redistribution restrictions.
- Complete the file-level license and third-party material inventory for the captured KDE Invent master tree; retain unresolved rights and no-redistribution boundary.
- Add an evidence- and gate-aligned GitHub milestone/issue plan.
- Add an idempotent GitHub CLI importer for labels, milestones, and issues.
- Add a source-revision-scoped recipe data model and persistence AAR draft, 21-table schema inventory, and evidence record for SQLite, MySQL and PostgreSQL.
- Record backend-specific schema migrations, transaction/error-handling observations, backup/restore and SQLite 2-to-3 conversion paths, and associated data-handling risks.
- No database was opened or modified; no SQL, migration, backup/restore utility, conversion, build or test was executed.
- Add the KRE-012 user-workflow and import/export investigation as draft AAR-0004 with immutable source evidence EVIDENCE-0019. Map handbook workflows, UI-to-domain paths, import/export formats, field mappings, unsupported variants, and source-level round-trip test coverage limits.
- Update RISK-0004 with source-backed import/export data-loss and partial-import concerns; keep the risk open and unchanged in owner-decision status.
- No application, importer, exporter, test, database, backup/restore or conversion was executed; no upstream source, build file, data file or governance gate was changed.
- Link project tracking documentation from the repository README and roadmap.
- Add KRE-013 draft AAR-0005 and EVIDENCE-0020 for the 19 source-declared test groups, fixture/config metadata, historical TODO/BUGS/ChangeLog/release notes, issue/archive availability and test-side-effect analysis.
- Record one-time documentation-only AUTH-KRE-0003 and add RISK-0013 (destructive database-test setup) and RISK-0014 (fixed importer/exporter output path); link fixture privacy constraints to RISK-0005.
- All test groups and historical commands remain `NOT RUN`; fixture payloads, embedded database configuration values and real databases were not opened. No application, test, build, migration, conversion, backup/restore or release utility was executed; no source/build file or governance gate was changed.
 Add the KRE-014 system-context and component As-Is draft AAR-0006 with EVIDENCE-0021, covering the desktop application boundary, actors, startup, static-library composition, SQL backends, D-Bus interfaces, and runtime-unverified relationships.
- Record one-time documentation-only AUTH-KRE-0004 and RISK-0015 for the unreviewed D-Bus `emptyData()` interface; do not characterize it as a confirmed vulnerability.
- Expand AAR-0003 for KRE-015 with configuration and data-lifecycle boundaries, optional seed/USDA initialization, data classification, backup/restore replacement/cancellation semantics, credential argument handling and additional open questions; add EVIDENCE-0022 with immutable source links.
- Record one-time documentation-only AUTH-KRE-0005 and add RISK-0016 for MySQL password process arguments and RISK-0017 for destructive restore/cancellation behavior. Extend RISK-0004/RISK-0005 for restore and personal data in databases, backups and conversion artifacts.
- No application, database, configuration, seed/USDA payload, credential, backup, SQL client, backup/restore utility, converter, build or test was opened or executed; no source code or governance gate was changed.

## 2026-12-13 — KRE-009 source-only build inventory

- Added a source-revision-scoped build-system and dependency inventory, a draft build-system AAR input, and unresolved compatibility/supply-chain questions.
- Recorded the Human Project Owner identity supplied for project governance.
- Recorded the owner-directed `GPL-2.0-or-later` working treatment for all 127 image assets, without presenting it as an independent upstream rights grant.
- Added a revision-scoped source tree map, preliminary component/dependency diagrams, component catalog, and evidence-backed legacy/coupling notes for KRE-010.
- No source code, build configuration, dependencies, or gate statuses were changed.
