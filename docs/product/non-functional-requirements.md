# KRecipes Modern — Non-Functional Requirements

- **Document status:** `OWNER-APPROVED REQUIREMENTS BASELINE — 2026-12-14`
- **Approval:** Human Project Owner approval of platform Option A and the remaining proposed NFR baseline on `2026-12-14`.
- **Issue:** KRE-028
- **Dependency:** KRE-027 remains `PLANNED`; KRE-028's dependency is not satisfied and the issue must not be reported as fully closed until KRE-027 is resolved.
- **Architecture status:** G2 remains `NOT GRANTED`; this document approves product requirements, not ADRs or implementation architecture.
- **Implementation status:** No G3 implementation authorization is granted by this record.
- **Related documents:** [Supported Platforms](supported-platforms.md), [NFR Acceptance Matrix](../validation/nfr-acceptance-matrix.md), [Functional Reconstruction Baseline](functional-parity-spec.md), [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md), [Modern Data Model](../architecture/modern-data-model.md), [Migration/Backup Threat Analysis](../architecture/data-migration-and-backup-threat-analysis.md), [Target Architecture](../architecture/target-architecture.md).

## 1. Purpose and interpretation

This document records the owner-approved, measurable quality requirements for KRecipes Modern. It defines observable product expectations and the test conditions required to verify them. It does not claim that any requirement has already been implemented or tested.

The words **MUST**, **MUST NOT**, and **SHOULD** express the approved requirement strength. A requirement marked `DEFERRED` is not part of the 1.0 acceptance baseline unless the Human Project Owner separately changes its disposition.

KRE-028 depends on KRE-027. The Human Project Owner recorded the FR-018 and FR-019 dispositions on `2026-12-14` as part of the KRE-031 decision: SQLite is the sole required Modern 0.x operational store; MySQL/PostgreSQL are read-only migration inputs only; D-Bus is retired from 0.x with no replacement local IPC/API. The broader functional-baseline tracking for KRE-027 remains separate. In particular:

- The offline guarantee applies to the Modern 0.x local SQLite operating mode.
- SQLite is the owner-selected proposed operational store under ADR-0002; G2 remains `NOT GRANTED`.
- No live MySQL/PostgreSQL operational database mode or D-Bus/local IPC surface is included in Modern 0.x.
- Read-only legacy database migration remains a separate FR-015 capability and does not turn MySQL/PostgreSQL into operational stores.
- Any future online or IPC mode requires a new owner decision and its own security, connectivity, compatibility and acceptance requirements.

No cloud service, telemetry, mandatory account, remote API, or server dependency is introduced by this baseline.

## 2. Owner-approved baseline summary

| Area | Approved baseline | 1.0 disposition |
|---|---|---|
| Supported desktop platform | Linux-first; Ubuntu 24.04 LTS x86_64 is the official baseline. Debian 12, Windows 11, and macOS 14.4+ are build-tested only as defined in the platform matrix. | Official support: Ubuntu 24.04 LTS x86_64 only. |
| Performance | Six measurable targets under the fixed synthetic workload and reference machine below. | Required acceptance targets. |
| Display and usability | Minimum 1024 × 768 logical workspace; 100%, 125%, 150%, and 200% display scaling; resizable windows. | Required. |
| Keyboard access | Primary workflows operable using keyboard alone, with visible focus and logical traversal. | Required. |
| Accessibility | Applicable WCAG 2.2 AA criteria, programmatic accessible names/roles, contrast thresholds, and Orca verification on Ubuntu. | Required as specified; full WCAG conformance is not claimed. |
| Localization | English is the source and required 1.0 UI language. Use Qt Linguist and OS-locale detection with English fallback. Russian is the first additional locale. | Russian translation delivery is deferred; the localization architecture and fallback behavior are required. |
| User files | Use OS-standard application data/config/cache locations. Linux paths are named below; other platforms use Qt `QStandardPaths`. | Required. |
| Import limits | 100 MiB input file/archive, 500 MiB aggregate expanded content, and 10,000 archive entries. | Required, including safe rejection tests. |
| Privacy and security | Local-first, no telemetry, no mandatory network/account/cloud/server, no sensitive recipe content in logs, user-only local file access where supported. | Required. Application-level database encryption is deferred. |
| Backup and restore | Local, user-selected destination; database plus managed attachments; atomic creation; integrity verification; safe, verifiable restore. | Required. No cloud backup requirement. |
| Offline operation | Full normal use of local SQLite mode without Internet access. | Required. |

## 3. Performance requirements

### 3.1 Reference test environment

Performance acceptance measurements MUST use a reproducible synthetic workload and the following reference baseline:

| Parameter | Baseline |
|---|---|
| CPU | 4 logical cores |
| Memory | 8 GiB RAM |
| Storage | SSD |
| Architecture | x86_64 |
| Official baseline OS | Ubuntu 24.04 LTS |
| Application build | Optimized release build; no debugger attached |
| Synthetic dataset | 10,000 recipes and 100,000 ingredient records |
| Data classification | Fully synthetic; no production or personal recipe data |

The validation report MUST record the exact CPU model, RAM, storage type, OS/kernel, compiler/toolchain, application revision, build profile, dataset generator/revision, and command or test procedure. A result from a materially stronger machine MUST NOT be presented as evidence that the reference target passed.

For latency targets, collect at least 30 measured repetitions and report the p50, p95, maximum, and run count. Startup is a fresh application-process launch with no existing application instance; OS page-cache state MUST be recorded. Warm-up policy for other actions MUST be recorded and applied consistently.

### 3.2 Approved performance targets

| ID | Requirement | Acceptance target | Measurement boundary |
|---|---|---:|---|
| `NFR-PERF-001` | Application startup | p95 ≤ 5 seconds | From process launch to the first usable main-window paint on the reference environment. |
| `NFR-PERF-002` | Initial recipe library display | p95 ≤ 2 seconds | From requesting the initial library view to the first usable display of its initial page, with the 10,000-recipe dataset loaded. |
| `NFR-PERF-003` | Recipe search | p95 ≤ 500 ms | From submitting a search to displaying the corresponding result page, using the reference dataset and a fixed representative query set. |
| `NFR-PERF-004` | Recipe save | p95 ≤ 500 ms | From user confirmation of a valid save to acknowledgement after the persistence transaction commits. |
| `NFR-PERF-005` | UI responsiveness | No synchronous UI-thread stall > 250 ms during a representative primary workflow. | Measure event-loop responsiveness while opening, searching, editing, saving, importing, and navigating the 10,000-recipe dataset. Long work MUST be moved off the UI thread or made incrementally responsive. |
| `NFR-PERF-006` | Idle memory | Resident set size ≤ 300 MiB | After opening the application and reference dataset, reaching the library view, and remaining idle for 60 seconds. Record the measurement method and OS. |

These are acceptance targets, not claims about the current implementation. If a target proves infeasible, the measured evidence and a revised owner decision must be recorded; the target MUST NOT be silently weakened during implementation.

## 4. Usability and display requirements

| ID | Requirement | Acceptance condition |
|---|---|---|
| `NFR-UX-001` | Minimum workspace | Primary workflows remain usable at a 1024 × 768 logical client workspace; required controls and content are not clipped or made unreachable. |
| `NFR-UX-002` | Display scaling | Test at 100%, 125%, 150%, and 200% OS display scaling. Text, controls, dialogs, tables, and icons remain legible and operable without overlap or clipping. |
| `NFR-UX-003` | Window resizing | Primary windows and dialogs adapt to resizing; resizing MUST NOT discard unsaved user input or make a required action permanently inaccessible. |
| `NFR-UX-004` | Pointer and keyboard operation | Primary workflows are usable with a mouse and keyboard; keyboard-only requirements are further specified in Section 5. |
| `NFR-UX-005` | Long-running actions | Operations that exceed the responsiveness budget expose progress or a clear busy state; cancellation is offered when the operation can be safely cancelled. |

The exact visual design system and application-specific keyboard shortcut catalogue are implementation/design work and remain subject to later review. The usability requirements above are the acceptance boundary for this issue.

## 5. Accessibility requirements

The product MUST implement the applicable WCAG 2.2 Level AA criteria for its native desktop interface. This is an engineering target and test reference; it is **not** a blanket claim of complete WCAG conformance for a native desktop application.

| ID | Requirement | Acceptance condition |
|---|---|---|
| `NFR-ACC-001` | Keyboard access | All primary workflows—create, view, edit, save, search, import, export, backup, restore, and settings—can be completed without a pointer. No keyboard trap is present. |
| `NFR-ACC-002` | Focus behavior | Tab/Shift+Tab order is logical; the focused control is visibly distinguishable; focus is not lost after validation errors or dialog transitions. |
| `NFR-ACC-003` | Accessible control semantics | Interactive controls expose meaningful accessible name, role, and state/value where applicable. Form labels and validation messages are programmatically associated with their controls. |
| `NFR-ACC-004` | Color use | Color is not the sole means of communicating status, validation, selection, or errors. |
| `NFR-ACC-005` | Text contrast | Normal text meets at least 4.5:1 contrast; large text meets at least 3:1 contrast. |
| `NFR-ACC-006` | Screen-reader verification | Primary workflows are manually checked with Orca on the official Ubuntu baseline, including labels, focus, dialog transitions, and error/status announcements. |
| `NFR-ACC-007` | Text/display scaling | The interface remains usable across the display scaling levels in `NFR-UX-002`, with text not clipped or hidden. |

**Deferred:** a formal third-party accessibility audit, a full WCAG conformance statement, and a guarantee for every screen reader/platform combination are not 1.0 commitments under KRE-028. They require a separate accessibility verification scope and owner approval. Orca verification on Ubuntu remains required.

## 6. Localization requirements

| ID | Requirement | Acceptance condition |
|---|---|---|
| `NFR-LOC-001` | Source locale | English is the source language and the required UI language for 1.0. All user-visible strings are externalizable; user-visible text is not embedded in domain logic. |
| `NFR-LOC-002` | Translation mechanism | Use Qt Linguist-compatible translation resources. Translation lookup is local; no remote translation download is required. |
| `NFR-LOC-003` | Locale selection and fallback | Detect the operating-system locale where available; use the matching installed translation, and fall back to English for missing or unavailable translations. |
| `NFR-LOC-004` | Locale-aware presentation | Format dates, numbers, and decimal separators using the active locale without changing stored numeric values or recipe semantics. Preserve Unicode text. |
| `NFR-LOC-005` | First additional locale | Russian is the first planned additional locale after English. The complete Russian translation is explicitly deferred and is not a 1.0 acceptance blocker in this baseline. |

The initial language set MUST NOT be used to constrain the data model to English-only text. Import/export encoding and stored user content MUST preserve Unicode independently of the UI locale.

## 7. File locations and local data

Application-managed files MUST use operating-system-standard per-user locations. The application MUST NOT require elevated privileges for normal per-user operation.

### 7.1 Linux

| Purpose | Default location |
|---|---|
| Application data and local database | `${XDG_DATA_HOME:-$HOME/.local/share}/krecipes/` (normally `~/.local/share/krecipes/`) |
| Configuration | `${XDG_CONFIG_HOME:-$HOME/.config}/krecipes/` (normally `~/.config/krecipes/`) |
| Cache | `${XDG_CACHE_HOME:-$HOME/.cache}/krecipes/` (normally `~/.cache/krecipes/`) |
| Backups | A user-selected destination; never only the live application data directory by default. |

### 7.2 Windows and macOS

Use Qt `QStandardPaths` with an application-specific organization/application identity to resolve application data, configuration, cache, and document locations. Do not hard-code Unix paths or invent a platform directory layout in application code. The resolved locations MUST be discoverable by the user through application documentation or settings/about information.

### 7.3 Data handling

| ID | Requirement | Acceptance condition |
|---|---|---|
| `NFR-DATA-001` | OS-standard data locations | Database and managed attachments use the application data directory; configuration and cache use their designated OS-standard locations. |
| `NFR-DATA-002` | User data separation | Cache is reproducible and is never the sole copy of user data; backups use a user-selected destination separate from the live database unless the user explicitly selects otherwise. |
| `NFR-DATA-003` | Per-user access | Application data uses user-only permissions or equivalent per-user ACLs where supported. |

Additional handling rules:

- Do not store recipe content or credentials in cache, temporary files, or logs unless a specific, reviewed operation requires a transient copy; remove transient data after the operation.
- Keep the live database, managed attachments, and configuration in their appropriate application data/config locations.

## 8. Import resource and archive limits

| ID | Limit | Approved maximum |
|---|---|---:|
| `NFR-IMPORT-001` | Input file or compressed archive size | 100 MiB |
| `NFR-IMPORT-002` | Aggregate expanded archive file content | 500 MiB |
| `NFR-IMPORT-003` | Number of archive entries | 10,000 |
| `NFR-IMPORT-004` | Safe archive handling | Reject absolute paths, parent-directory traversal, unsafe links, malformed/corrupt archives, and excessive decompression/resource use. |

Limits apply before and during processing. The importer MUST verify actual streamed/decompressed sizes rather than trusting archive metadata alone. Archives exceeding any limit MUST be rejected with a clear error before any imported records become visible. Import processing MUST also reject absolute paths, parent-directory traversal, unsafe links, and malformed/corrupt archives. Partial imports MUST be rolled back or remain isolated in staging; they MUST NOT be reported as successful.

## 9. Privacy and security requirements

| ID | Requirement | Acceptance condition |
|---|---|---|
| `NFR-PRIV-001` | No mandatory cloud dependency | Normal local SQLite use does not require a hosted service, remote API, cloud storage, or subscription. |
| `NFR-PRIV-002` | No mandatory account | The local application can be used without creating or authenticating an online account. |
| `NFR-PRIV-003` | No telemetry | The application MUST NOT send analytics, usage telemetry, recipe content, diagnostics, or crash data to a remote endpoint. No telemetry opt-in/out mechanism is required because telemetry is not part of this baseline. |
| `NFR-PRIV-004` | Data minimization in logs | Logs MUST NOT contain recipe text, personal notes, attachment contents, credentials, or full imported document contents. Error reporting uses bounded, non-content metadata. |
| `NFR-SEC-001` | Per-user data access | Application data and backups use user-only filesystem permissions or equivalent OS ACLs where supported. |
| `NFR-SEC-002` | Untrusted input | Imported files and archives are treated as untrusted; parser/resource limits, path traversal checks, encoding validation, and safe decompression are required. |
| `NFR-SEC-003` | No elevated privilege requirement | Normal per-user operation, import/export, and backup/restore do not require administrator/root privileges. |

**Owner decision recorded under KRE-031 on `2026-12-14` (Option A):** application-level database encryption and product-level backup encryption are deferred from Modern 0.x. The application MUST NOT claim that its database or backup artifacts are encrypted. OS volume/device encryption, if independently enabled by the user, is outside the KRecipes product guarantee. Deferring encryption does not relax filesystem permissions, data minimization, temporary-file protection or backup-integrity requirements.

## 10. Backup and restore requirements

| ID | Requirement | Acceptance condition |
|---|---|---|
| `NFR-BACKUP-001` | Full local backup | A backup contains the complete modern database state and all application-managed attachments required to restore the user's collection. |
| `NFR-BACKUP-002` | User-selected destination | The user can select a destination independent of the live application database directory. Backup works without Internet access. |
| `NFR-BACKUP-003` | Atomic backup creation | A failed or interrupted backup is never presented as a completed valid backup. Build the backup in a temporary/staging target and publish the completed artifact atomically within the destination filesystem. |
| `NFR-BACKUP-004` | Backup integrity | A completed backup has a versioned format and integrity metadata/checks. The application can verify it before restore. |
| `NFR-BACKUP-005` | Safe restore | Restore performs compatibility and integrity preflight, creates a protective backup of the current application state, requires confirmation before replacement, and validates the restored database and attachments. |
| `NFR-BACKUP-006` | Recoverability | An interrupted or rejected restore MUST leave the pre-restore user state recoverable and MUST NOT silently replace it with a partial state. |
| `NFR-BACKUP-007` | User-managed retention | The application MUST NOT automatically expire, rotate, prune, or delete user backup generations or recovery copies. User-directed deletion MUST identify the affected data and require confirmation. |

No scheduled cloud backup, remote backup target, external service, or automatic account synchronization is required. Backup retention is user-managed; no automatic purge/rotation is permitted. Encryption of backup artifacts remains deferred as stated in Section 9.

## 11. Offline operation requirements

| ID | Requirement | Acceptance condition |
|---|---|---|
| `NFR-OFFLINE-001` | Offline startup | In local SQLite mode, the application starts and opens the user's local collection with network interfaces disconnected. |
| `NFR-OFFLINE-002` | Offline core workflows | In local SQLite mode, recipe/ingredient/catalogue CRUD, browsing/search, unit conversion, supported import/export, backup, and restore work without Internet access. |
| `NFR-OFFLINE-003` | No hidden network prerequisite | Normal local workflows do not require DNS, remote authentication, telemetry, hosted APIs, cloud storage, or an external server. |
| `NFR-OFFLINE-004` | No live backend or local IPC in 0.x | Modern 0.x MUST NOT ship live MySQL/PostgreSQL operational adapters, a D-Bus service, or a replacement local IPC/API. Any future request for such an interface requires a new explicit owner decision and separate security, compatibility, and acceptance requirements. |

The offline guarantee applies to the selected local SQLite operating mode. Historical SQL stores remain read-only migration inputs under FR-015; their exact connector/transport design is separate from ordinary offline operation.

## 12. Explicitly deferred or not decided by KRE-028

| Topic | Disposition | Follow-up boundary |
|---|---|---|
| Complete Russian UI translation | `DEFERRED`; English is the required 1.0 language and Russian is the first additional locale. | Separate localization scope/release decision. |
| Full WCAG 2.2 AA certification or third-party audit | `DEFERRED`; applicable criteria and the concrete Orca checks above remain required. | Separate accessibility audit and owner approval. |
| Screen-reader guarantees outside Orca on Ubuntu | `DEFERRED`. | Platform support expansion and accessibility QA. |
| Application-level database encryption | `OWNER-DECIDED DEFERRED — KRE-031 Option A`; no application encryption is required or claimed in Modern 0.x. | Reopen only through a separate threat model, key lifecycle, platform key-store and owner decision. |
| Product-level backup encryption | `OWNER-DECIDED DEFERRED — KRE-031 Option A`; no encrypted-backup claim is permitted. | OS/device-level encryption remains outside the application guarantee. Any future product feature requires a separate security decision. |
| Core Qt/Rust/build-tool versions | `OWNER-SELECTED PROPOSAL — KRE-030 Option A; G2 NOT GRANTED`: Rust 1.100.1, Qt 6.12.1, CXX-Qt 0.10.0, CXX 1.0.176, CMake 3.31.12, Ninja 1.13.2; C++17 for native Qt/bridge only. | See [ADR-0001](../adr/ADR-0001-modern-desktop-stack-and-application-architecture.md) and [EVIDENCE-0025](../evidence/EVIDENCE-0025-modern-stack-and-toolchain-validation.md). Vendor metadata is not a KRecipes build result. |
| Exact compiler patch versions and immutable CI runner image identities | `NOT PINNED — G2 REVIEW REQUIRED`; Qt vendor-supported compiler families are recorded in EVIDENCE-0025. | Name exact compiler/toolset versions and runner image digests before treating the platform/toolchain matrix as immutable. Do not treat mutable hosted-runner labels as image pins. |
| Actual performance measurements | `NOT MEASURED`. | Implementation and performance tests under a separate G3 authorization. |
| Windows/macOS official 1.0 support | `NOT IN 1.0 BASELINE`; build testing only. | Requires owner-approved platform expansion and support/QA evidence. |
| Live MySQL/PostgreSQL adapters and D-Bus/local automation | `OWNER-DECIDED FOR MODERN 0.x — KRE-031 / AUTH-KRE-0014`; live SQL adapters excluded, SQL sources retained as read-only migration inputs, D-Bus retired with no replacement IPC. | Historical deployment/caller details remain `UNKNOWN`; future scope changes require an explicit owner decision and separate security/compatibility work. |

## 13. Governance and acceptance status

The Human Project Owner approved the NFR values and Linux-first Option A on `2026-12-14`. This approval records the product requirements baseline only.

- The owner has recorded FR-018 and FR-019 dispositions under KRE-031; the broader KRE-027 functional baseline and issue-tracking status remain open in the current project plan.
- KRE-028 deliverables are documented, but its declared KRE-027 dependency remains tracked as open until the broader functional baseline is reviewed and the project plan is reconciled by an authorized governance update.
- No G1, G2, G3, or G4 status changes are implied or made.
- ADR-0001 through ADR-0004 remain `PROPOSED`; no implementation is authorized.
- All acceptance tests in the [NFR Acceptance Matrix](../validation/nfr-acceptance-matrix.md) are definitions for future verification. They were not executed as part of this documentation task.
- Use synthetic datasets for all future NFR validation unless the owner separately approves a data-handling plan.
