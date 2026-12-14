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

## 2026-12-13 — KRE-009 source-only build inventory

- Added a source-revision-scoped build-system and dependency inventory, a draft build-system AAR input, and unresolved compatibility/supply-chain questions.
- Recorded the Human Project Owner identity supplied for project governance.
- Recorded the owner-directed `GPL-2.0-or-later` working treatment for all 127 image assets, without presenting it as an independent upstream rights grant.
- Added a revision-scoped source tree map, preliminary component/dependency diagrams, component catalog, and evidence-backed legacy/coupling notes for KRE-010.
- No source code, build configuration, dependencies, or gate statuses were changed.
