# Proposed Target Architecture — KRecipes Modern

- **Status:** `PROPOSED — G2 NOT GRANTED`
- **Architecture class:** Native desktop, local-first, modular monolith
- **Functional source:** [Functional Reconstruction Baseline](../product/functional-parity-spec.md)
- **Accepted As-Is reference:** AAR-0001 through AAR-0006 at KDE Invent commit `d67998d70c2544d4d869b636558d9283215757ad`
- **Technology research:** [EVIDENCE-0024](../evidence/EVIDENCE-0024-modern-stack-and-release-tooling-research.md)

## 1. Recommended baseline

| Concern | Recommended choice | Why it fits this product | G2 status |
|---|---|---|---|
| Application type | Native desktop application | KRecipes is historically a desktop recipe library with substantial forms, tables, dialogs, file handling and printing. | Proposed |
| Language | C++20 | Aligns with the original codebase language while enabling a clean redesign with modern language/library features. No legacy source reuse is implied. | Proposed |
| UI | Qt 6.12 LTS, Qt Widgets, model/view | Qt remains a mature cross-platform native UI framework. Widgets and model/view are suitable for data-heavy editors, catalogues, advanced search and tables; QML is not required for the parity line. | Proposed |
| KDE integration | No mandatory KDE Frameworks dependency in the core. Optional KDE 6 integration adapters may be added after the portable baseline. | Avoids making the app runnable only inside one desktop environment while retaining an option for native KDE integration. | Proposed |
| Build | CMake 3.25+ and Ninja; CMake Presets | Modern, first-class Qt 6 build path with reproducible developer/CI configurations. | Proposed |
| Persistence | SQLite C API behind a small RAII/repository adapter; one local database per user/profile by default | A direct, bounded SQLite adapter provides explicit connection-level integrity settings and access to the Online Backup API without mixing Qt SQL and raw SQLite handles. Whether live MySQL/PostgreSQL adapters remain part of 0.x parity is an open product decision (KRE-027). | Proposed |
| Domain structure | Modular monolith with application/use-case layer, domain model and infrastructure adapters | Keeps recipe, catalogue, units, search, planning and interchange cohesive without network/service overhead. | Proposed |
| Testing | Qt Test for Qt-facing tests; pure domain unit tests; temporary SQLite integration tests; golden import/export fixtures; GUI smoke tests | Directly addresses the historical test inventory and known data-loss/format-compatibility risks. | Proposed |
| CI | GitHub Actions on Linux first, with Windows/macOS build checks as the supported-platform decision allows | Keeps the release pipeline visible and repeatable. | Proposed |
| Packaging | Flatpak and native Linux packages first; Windows installer and macOS package after the platform matrix is approved | Matches a desktop product and avoids overpromising all platforms at 0.1.0. | Proposed |
| Dependency policy | Small dependency set; exact versions/baselines pinned in project manifests; automated vulnerability/license review | Reduces supply-chain uncertainty and avoids reintroducing legacy-era dependency sprawl. | Proposed |

The official Qt documentation exposes Qt 6.12 as an LTS release and documents supported desktop platforms and Qt Widgets. Its five-year standard-support schedule is a commercial-support entitlement, not an automatic Community Edition guarantee. The precise Qt patch release, actual support entitlement, compiler versions and platform minimums must be verified before pinning. Qt module licenses and distribution obligations must be reviewed for the exact modules used.

## 2. Layering and dependency direction

```text
+-------------------------------------------------------+
| Presentation                                          |
| Qt Widgets, Qt Model/View, dialogs, settings, print UI |
+---------------------------+---------------------------+
                            |
                            v
+-------------------------------------------------------+
| Application                                           |
| Use cases, validation, transactions, import/export     |
| orchestration, shopping/menu workflows                 |
+---------------------------+---------------------------+
                            |
                            v
+-------------------------------------------------------+
| Domain                                                |
| Recipe, ingredient entry, catalogue, units, yield,     |
| categories, author, rating, nutrition, shopping plan   |
| No QWidget, SQL connection or filesystem dependency   |
+---------------------------+---------------------------+
                            ^
                            |
+---------------------------+---------------------------+
| Infrastructure                                        |
| SQLite repositories, schema migrations, file I/O,     |
| format adapters, backup/restore, OS integration       |
+-------------------------------------------------------+
```

Rules:

- UI code calls application use cases; it must not issue ad-hoc SQL.
- Domain types must not depend on QWidget, SQL driver objects, or import/export parser implementations.
- Database access is behind repositories/unit-of-work abstractions. Multi-record writes are transactional.
- Importers parse external data into validated staging objects; a separate application operation applies them.
- Exporters operate from domain snapshots and return a structured loss/unsupported-field report.
- File-system access is explicit and testable. No importer may write outside the user-selected destination or application data directory.
- Keep the application process local. No microservices, message broker, hosted API, background server or network dependency is required for 0.x.

## 3. Data and persistence principles

- SQLite is the proposed default operational store for the 0.x single-user/offline product. The exact patch release is selected and pinned at implementation kickoff only after compatibility, integrity, backup/restore and packaging tests.
- Access SQLite through one small RAII adapter around the SQLite C API, behind repositories and unit-of-work boundaries. Do not mix Qt SQL connections with raw SQLite handles. If a later prototype proposes Qt SQL instead, it must demonstrate a supported, testable backup and connection-configuration path before G2 acceptance.
- Enable and verify `PRAGMA foreign_keys=ON` for every connection before opening transactions. Use bound parameters exclusively; declare the required foreign keys, unique constraints and indexes.
- Use immutable, versioned schema migrations with preflight checks, transaction boundaries, rollback tests and post-migration integrity checks.
- WAL is permitted only on tested local filesystems. Treat the WAL sidecar as part of live database state; do not claim WAL support on network filesystems.
- Backup and restore use SQLite's Online Backup API or an independently verified journal-aware snapshot strategy. A raw copy of only the main database file while connections may be open is prohibited.
- Store images and other attachments with explicit metadata and integrity checks. Decide embedded versus managed sidecar storage in ADR-0002 after considering backup, migration and recovery behavior.
- Legacy SQLite/MySQL/PostgreSQL databases are read-only migration inputs. Migration uses a dry run, mapping report, destination backup, isolated import and post-import integrity checks.
- The original code declares SQLite, MySQL and PostgreSQL operational adapters. Whether modern 0.x must retain live MySQL/PostgreSQL connections, or whether SQLite plus read-only migration is sufficient, is an explicit functional-scope decision in KRE-027. Do not silently classify those adapters as irrelevant or promise parity before the owner decides.
- Never migrate an unverified only-copy of user data. Back up first; verify the backup; migrate a copy; validate counts and relationships; preserve a recovery path.

## 4. Functional modules

1. `recipe`: recipe aggregate, instruction sequence, yield, photos and metadata.
2. `catalogue`: ingredients, properties, units, preparation methods, groups, authors, categories and yield types.
3. `measurement`: units, conversions, ingredient-specific weights and conversion explanations.
4. `search`: query model, advanced filters, sorting and result models.
5. `ratings`: rating, rater, criterion and aggregation.
6. `nutrition`: property calculation with completeness/approximation status.
7. `planning`: shopping lists, diet/menu suggestions and ingredient matching.
8. `interchange`: native and external format adapters, field maps and loss reports.
9. `persistence`: SQLite repositories, migrations, backup and restore.
10. `desktop`: navigation, editors, preferences, accessibility and OS integration.

These are logical modules within one process, not independently deployed services.

## 5. Security, privacy and reliability baseline

- Operate offline by default. No telemetry or remote call is required for normal use.
- Do not log recipe text, personal notes, image content, or file contents.
- Keep recipe data in the user's private application data directory with OS file permissions; do not claim encryption-at-rest unless a specific encryption design and key lifecycle are accepted.
- Treat imported files and legacy database files as untrusted input. Apply size limits, parser depth/record limits, path traversal protection, safe decompression, encoding validation and clear error reporting.
- Use atomic writes, transactions, duplicate-detection previews and explicit conflict choices.
- Every release must have a verified backup/restore procedure, migration tests, dependency/license inventory, SBOM, checksums and signed release provenance where tooling permits.

## 6. Deferred alternatives

- **Tauri 2 + Rust + web UI:** viable for a web-technology-oriented team and compact desktop packaging, but introduces a JS/Rust bridge and webview behavior matrix. It is not the best default for a direct, desktop-native, data-heavy reconstruction with an existing C++ domain history.
- **Qt Quick/QML:** useful for highly animated/responsive interfaces, but unnecessary for the initial form/table-heavy parity scope. Reconsider only with tested UX evidence.
- **PostgreSQL/MySQL as primary storage:** useful for shared multi-user deployments, but outside local-first 0.x scope and adds server operations. A future 1.x ADR may revisit this if there is a concrete collaboration requirement.
- **Microservices/web backend:** rejected for 0.x. The observed legacy application is a single desktop process; no evidence supports a service-oriented product requirement.

## 7. G2 boundary

This document is a recommendation, not an accepted architecture. ADR-0001 through ADR-0004 are `PROPOSED`. The Human Project Owner must accept or reject them explicitly at G2 before implementation. Even after G2, every implementation task needs a separate G3 authorization.
