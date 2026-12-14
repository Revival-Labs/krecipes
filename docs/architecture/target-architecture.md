# Proposed Target Architecture — KRecipes Modern

- **Status:** `OWNER-SELECTED PROPOSAL — G2 NOT GRANTED`
- **Owner-selected stack direction:** Rust + Qt 6 Widgets + CXX-Qt, recorded `2026-12-14`; this selection does not itself accept ADR-0001 or grant G3.
- **Architecture class:** Native desktop, local-first, modular monolith
- **Functional source:** [Functional Reconstruction Baseline](../product/functional-parity-spec.md)
- **Accepted As-Is reference:** AAR-0001 through AAR-0006 at KDE Invent commit `d67998d70c2544d4d869b636558d9283215757ad`
- **Technology research:** [EVIDENCE-0024](../evidence/EVIDENCE-0024-modern-stack-and-release-tooling-research.md)
- **Owner-approved product constraints:** [Non-Functional Requirements](../product/non-functional-requirements.md) and [Supported Platforms](../product/supported-platforms.md), approved `2026-12-14`; G2 remains `NOT GRANTED`.

## 1. Recommended baseline

| Concern | Owner-selected proposal | Rationale / boundary | G2 status |
|---|---|---|---|
| Application type | Native desktop application | KRecipes is historically a desktop recipe library with substantial forms, tables, dialogs, file handling and printing. | Proposed |
| Domain and application language | Rust | Rust owns the domain model, application/use-case layer, validation, recipe and ingredient rules, unit conversions, import/export orchestration, and persistence-facing application logic. No legacy source reuse is implied. | Owner-selected; G2 pending |
| Desktop UI | Qt 6 Widgets and Qt model/view | Qt Widgets provides the native desktop presentation layer for editors, catalogues, search, tables, dialogs, settings and printing. The exact Qt 6 minor/patch baseline is not pinned here. | Owner-selected; G2 pending |
| Language bridge | CXX-Qt | CXX-Qt is the explicit boundary between the Rust application layer and the Qt-based UI. Keep the exposed bridge API narrow and stable; do not move domain rules into the Qt layer. Exact versions and integration compatibility remain to be verified before G2/toolchain pinning. | Owner-selected; G2 pending |
| KDE integration | No mandatory KDE Frameworks dependency in the core. Optional KDE 6 integration adapters may be considered after the portable baseline. | Avoids making the app runnable only inside one desktop environment while retaining an option for native KDE integration. | Proposed |
| Build integration | Cargo + CMake 3.31.12 + Ninja 1.13.2; Rust 1.100.1, Qt 6.12.1, CXX-Qt 0.10.0, CXX 1.0.176; C++17 for native Qt/bridge only. | Exact owner-selected immutable proposal; future manifests/lockfile and toolchain records must pin the full graph. The selected KRecipes integration has not been built or tested. | Owner-selected proposal; G2 pending |
| Persistence | SQLite is the sole required Modern 0.x operational store; `rusqlite` is the owner-selected Rust adapter direction; one local database per user/profile | No Qt SQL connection or DB handle crosses CXX-Qt. Live MySQL/PostgreSQL operational adapters are excluded; historical SQL stores remain read-only migration inputs under FR-015. | Owner-selected proposal; G2 pending |
| Domain structure | Modular monolith with Rust application/use-case layer, Rust domain model and Rust infrastructure adapters | Keeps recipe, catalogue, units, search, planning and interchange cohesive without network/service overhead. | Proposed |
| Testing | Rust unit tests for domain/application logic; bridge contract tests; Qt Test for Qt-facing behavior; temporary SQLite integration tests; golden import/export fixtures; GUI smoke tests | Validates both the Rust core and the language/UI boundary, in addition to data-loss and format-compatibility risks. | Proposed |
| CI | Linux-first; validate the official Ubuntu 24.04 LTS x86_64 target, and maintain build-only CI checks for Debian 12, Windows 11, and macOS 14.4+ as specified in the owner-approved platform matrix. | Keeps the release pipeline visible and repeatable without treating build-only checks as official runtime support. | Proposed; platform policy owner-approved, G2 pending |
| Packaging | Official 1.0 packaging targets Ubuntu 24.04 LTS x86_64. Debian 12 is best-effort build-tested; Windows/macOS are build-tested only and receive no official 1.0 installer/support commitment. | Matches the approved Linux-first support boundary. Package formats, signing, and update mechanism remain subject to G2/release review. | Proposed; platform policy owner-approved, G2 pending |
| Dependency policy | Small dependency set; exact Rust crates, Qt/CXX-Qt, compiler and build-tool versions pinned in project manifests/toolchain records; automated vulnerability/license review | Reduces supply-chain uncertainty and avoids reintroducing legacy-era dependency sprawl. | Proposed |

The technology research record EVIDENCE-0024 contains the earlier C++/Qt recommendation and is retained as historical research, not treated as an architecture decision. The owner-selected Rust + Qt 6 Widgets + CXX-Qt direction and Option A immutable version baseline supersede that earlier recommendation for target-stack planning; exact pins and supporting source checks are recorded in [EVIDENCE-0025](../evidence/EVIDENCE-0025-modern-stack-and-toolchain-validation.md). This is still a proposal: no KRecipes build, bridge prototype, package, or compatibility test has been run. Verify the selected Qt modules and distribution obligations under KRE-033 and validate the actual mixed-language build matrix under a separate G3 authorization. Do not infer support entitlement or successful KRecipes compatibility from vendor platform tables or version metadata alone.

## 1A. Immutable toolchain baseline — owner-selected proposal

The Human Project Owner selected Option A on `2026-12-14`. These exact versions are the proposed immutable KRecipes Modern 0.x baseline; they are not yet G2-accepted and do not authorize a build:

| Component | Exact proposed version | Scope |
|---|---:|---|
| Rust / Cargo | `1.100.1` | Domain, application and infrastructure crates |
| Qt | `6.12.1` | Qt Core, Gui and Widgets |
| CXX-Qt | `0.10.0` | Narrow QObject bridge |
| CXX | `1.0.176` | Exact crate resolution recorded by the future committed lockfile |
| CMake | `3.31.12` | Native build orchestration |
| Ninja | `1.13.2` | Native build generator |
| C++ | `17` | Qt Widgets presentation and bridge code only |

No version range, moving `latest` reference or automatic dependency update is permitted once this baseline is accepted. A future `Cargo.lock` must pin the complete Rust dependency graph and builds must use `cargo --locked`; this task does not create that file or any build configuration. Any pin change requires an explicit ADR amendment and compatibility/security/license/platform review.

### KRE-028 platform boundary

| KRecipes platform classification | Target | Qt vendor platform/toolchain reference | KRecipes commitment |
|---|---|---|---|
| Officially supported for 1.0 | Ubuntu 24.04 LTS x86_64 | Qt 6.12 lists Ubuntu 24.04 with GCC 13.x | The only official 1.0 support target |
| Build-tested only | Debian 12 x86_64 | Qt 6.12 lists Debian 12 with GCC 12 | No official 1.0 support commitment |
| Build-tested only | Windows 11 (record runner architecture) | Qt 6.12 lists Windows 11 x86_64 with MSVC 2022 | No official 1.0 support commitment |
| Build-tested only | macOS 14.4+ (record runner architecture) | Qt 6.12 lists Xcode 16 / macOS 15 SDK or newer | No official 1.0 support commitment |

The KRE-028 classification is unchanged. Qt's vendor matrix does not prove a KRecipes/CXX-Qt application build. Record the actual Windows/macOS runner architecture as required by KRE-028; no additional architecture support is implied by Qt's vendor table. Actual bridge builds remain subject to a future G3 authorization.

## 2. Layering and dependency direction

```text
+-------------------------------------------------------+
| Presentation — Qt 6 Widgets / Qt Model-View           |
| Editors, catalogues, search, dialogs, settings, print |
+---------------------------+---------------------------+
                            |
                            v
+-------------------------------------------------------+
| CXX-Qt boundary                                       |
| Narrow QObject-facing bridge and explicit type/error  |
| conversion; no business rules in the bridge           |
+---------------------------+---------------------------+
                            |
                            v
+-------------------------------------------------------+
| Rust Application                                      |
| Use cases, validation, transactions, import/export    |
| orchestration, shopping/menu workflows                |
+----------------------+---------------------+----------+
                       |                     |
                       v                     v
+------------------------------+  +--------------------------+
| Rust Domain                  |  | Rust Infrastructure      |
| Recipes, ingredients, units, |  | SQLite repositories,     |
| catalogue, nutrition, plans  |  | migrations, file I/O,    |
| No Qt, SQL or filesystem API |  | format/backup adapters   |
+------------------------------+  +----------+---------------+
                                             |
                                             v
                                      +-------------------+
                                      | SQLite (proposed) |
                                      +-------------------+
```

Rules:

- Qt Widgets code calls Rust application use cases only through the CXX-Qt boundary; it must not implement domain rules or issue ad-hoc SQL.
- CXX-Qt exposes a narrow presentation-facing API. Keep Rust domain internals out of the bridge; convert values, errors and asynchronous completion explicitly at the boundary.
- Rust domain types must not depend on Qt, SQL driver objects, filesystem APIs, or concrete import/export parser implementations.
- Rust application code owns use-case orchestration; database and filesystem access are behind Rust infrastructure ports/repositories. Multi-record writes are transactional.
- Importers parse external data into validated staging objects; a separate application operation applies them.
- Exporters operate from domain snapshots and return a structured loss/unsupported-field report.
- File-system access is explicit and testable. No importer may write outside the user-selected destination or application data directory.
- Keep the application process local. No microservices, message broker, hosted API, background server or network dependency is required for 0.x.
- Treat the Rust/Qt/CXX-Qt boundary as a first-class compatibility surface: the exact proposed pins are now recorded in ADR-0001/EVIDENCE-0025, but an integration prototype and platform build matrix remain unverified and require separate G3 authorization.

## 3. Data and persistence principles

- SQLite is the sole required operational store for Modern 0.x under the owner-selected ADR-0002 proposal. Use a Rust-owned `rusqlite` adapter behind repositories and unit-of-work boundaries; Qt Widgets must not open a parallel Qt SQL connection. Keep SQLite handles and connection types out of CXX-Qt.
- Pin the exact `rusqlite` crate, SQLite engine version and bundled/system delivery mode in the authorized lockfile/toolchain review. The `backup` feature is required; application/backup encryption features are not selected.
- Enable and verify `PRAGMA foreign_keys=ON` for every connection before beginning a transaction. Use bound parameters, explicit foreign keys, unique constraints and indexes.
- Use immutable, checksummed, versioned schema migrations. Preflight schema identity; make transactional changes atomic; verify `integrity_check`, `foreign_key_check` and domain invariants after migration.
- Use WAL with `synchronous=FULL` for live databases on supported local filesystems. WAL is not supported on network filesystems; live databases on NFS, SMB/CIFS, network drives and cloud-synchronized folders are unsupported.
- Use SQLite Online Backup API through `rusqlite` for database snapshots. Capture attachments in the same generation, verify hashes and publish only complete staging generations. Do not copy only the main database file while WAL may contain committed state.
- Restore into a new generation, verify the database and all attachments, create a protective backup and switch an active-generation pointer atomically. Never empty/overwrite the active profile before verification.
- Store attachments as managed files with metadata/checksums; exact content-addressing and physical layout remain proposed for G2/G3 validation.
- Historical SQLite/MySQL/PostgreSQL databases remain read-only migration inputs under FR-015. Live MySQL/PostgreSQL operational adapters are excluded from 0.x by owner decision; source versions/transport remain to be specified separately.
- Do not implement D-Bus or a replacement local IPC/API in 0.x. Reconsider only with credible external-consumer evidence and a separate security/compatibility decision.
- Application-level database encryption and product-level backup encryption are owner-decided deferred for 0.x. Do not claim encryption. Backup retention is user-managed; automatic backup/data purge is prohibited.
- Never migrate an unverified only-copy of user data. Back up first; verify the backup; migrate into staging; validate counts and relationships; preserve a recovery path.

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

- Modern 0.x uses the local SQLite operational store and must work offline; no telemetry, account, hosted API, cloud storage, live MySQL/PostgreSQL backend or remote call is required. MySQL/PostgreSQL remain read-only migration inputs under FR-015, not online operating modes.
- Do not log recipe text, personal notes, attachment contents, credentials, or full imported document contents.
- Keep recipe data in the user's private application data directory with OS file permissions or equivalent per-user ACLs; application-level database encryption is deferred and must not be claimed.
- Treat imported files and archives as untrusted input. Enforce the approved 100 MiB input, 500 MiB expanded-content, and 10,000-entry limits, along with path traversal protection, safe decompression, encoding validation, and clear error reporting.
- Use atomic writes, transactions, duplicate-detection previews, explicit conflict choices, and the verifiable backup/restore requirements in the [NFR baseline](../product/non-functional-requirements.md).
- Every release must have a verified backup/restore procedure, migration tests, dependency/license inventory, SBOM, checksums and signed release provenance where tooling permits.

## 6. Deferred alternatives

- **C++20 + Qt 6 Widgets:** a viable direct Qt implementation, but not the owner-selected direction; the selected proposal keeps domain and application logic in Rust and limits C++/Qt to the presentation/bridge side.
- **Tauri 2 + Rust + web UI:** viable for a web-technology-oriented team and compact desktop packaging, but introduces a webview behavior matrix and is not the owner-selected native Widgets direction.
- **Qt Quick/QML:** useful for highly animated/responsive interfaces, but not selected for the initial form/table-heavy parity scope. Reconsider only with tested UX evidence.
- **PostgreSQL/MySQL as primary storage:** useful for shared multi-user deployments, but outside local-first 0.x scope and adds server operations. A future 1.x ADR may revisit this if there is a concrete collaboration requirement.
- **Microservices/web backend:** rejected for 0.x. The observed legacy application is a single desktop process; no evidence supports a service-oriented product requirement.

## 7. G2 boundary

The Human Project Owner selected Rust + Qt 6 Widgets + CXX-Qt and the immutable ADR-0001 baseline on `2026-12-14`; this document records that direction as an owner-selected proposal. The Human Project Owner approved the NFR/platform baseline and recorded FR-018/FR-019 dispositions (SQLite-only operational storage; read-only legacy SQL migration inputs; no D-Bus/local IPC in 0.x) on `2026-12-14`. ADR-0001 and ADR-0002 remain `PROPOSED`, and G2 remains `NOT GRANTED` until the product requirements and ADR review sequence is completed. These owner decisions are not accepted ADRs or implementation permission. Every implementation task still requires its own G3 authorization after the applicable G2 decision.
