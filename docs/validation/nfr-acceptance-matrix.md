# KRecipes Modern — NFR and Platform Acceptance Matrix

- **Document status:** `OWNER-APPROVED TEST DEFINITIONS — NOT EXECUTED`
- **Issue:** KRE-028
- **Approval date:** `2026-12-14`
- **Dependency:** KRE-027 remains `PLANNED`; KRE-028 is not fully closed until that dependency is resolved.
- **Requirements:** [Non-Functional Requirements](../product/non-functional-requirements.md), [Supported Platforms](../product/supported-platforms.md).

## 1. Test execution boundary

This matrix defines observable PASS/FAIL checks for later implementation and release validation. It does not report test results. No application, UI, database, build, performance, import, backup, or platform test was run for KRE-028. Executing these checks requires a separate task-specific authorization under `AGENTS.md`, including the exact files, tools, commands, tests, and exclusions.

Use synthetic datasets only. Each test report MUST record the source revision, build profile, operating system/version, CPU architecture, toolchain versions, dataset/fixture revision, exact commands or manual steps, expected and observed results, logs/artifacts, skipped checks, and limitations. Redact recipe text and other personal data from logs and screenshots.

Test statuses used here:

- `DEFINED` — procedure and pass condition are specified; not executed.
- `DEFERRED` — explicitly outside the 1.0 baseline or awaiting a separate decision.
- `BLOCKED` — cannot be conclusively validated until a dependency or architecture decision is resolved.

## 2. Platform tests

| Test ID | Requirement | Procedure | PASS condition | Initial status |
|---|---|---|---|---|
| `NFR-AT-PLAT-001` | Ubuntu official support | On Ubuntu 24.04 LTS x86_64, build the release configuration, create the approved package, install, launch, execute the agreed core smoke workflow, verify user data paths, and uninstall using the documented procedure. | All steps succeed; app runs without elevated privileges; package/install/uninstall evidence is retained. | `DEFINED` |
| `NFR-AT-PLAT-002` | Debian build-tested | Build the selected revision on Debian 12 x86_64 using the recorded toolchain. | Compilation and linking succeed; runner and tool versions are recorded. No runtime-support claim is inferred. | `DEFINED` |
| `NFR-AT-PLAT-003` | Windows build-tested | Build the selected revision on Windows 11 using the recorded native CI runner and toolchain. | Compilation and linking succeed; runner architecture and tool versions are recorded. No installer or runtime-support claim is inferred. | `DEFINED` |
| `NFR-AT-PLAT-004` | macOS build-tested | Build the selected revision on macOS 14.4+ using the recorded native CI runner and toolchain. | Compilation and linking succeed; runner architecture and tool versions are recorded. No package or runtime-support claim is inferred. | `DEFINED` |
| `NFR-AT-PLAT-005` | Support boundary | Review release metadata and support documentation for every produced artifact. | Only Ubuntu 24.04 LTS x86_64 is labelled officially supported for 1.0; Debian/Windows/macOS are labelled build-tested only. | `DEFINED` |

## 3. Performance tests

Use the reference environment and deterministic synthetic dataset defined in [NFR Section 3](../product/non-functional-requirements.md#3-performance-requirements). Collect at least 30 repetitions for latency targets and report p50, p95, maximum, and run count.

| Test ID | Requirement | Procedure | PASS condition | Initial status |
|---|---|---|---|---|
| `NFR-AT-PERF-001` | `NFR-PERF-001` startup | Launch a fresh application process 30 times and measure to the first usable main-window paint. Record OS cache state. | p95 ≤ 5 seconds. | `DEFINED` |
| `NFR-AT-PERF-002` | `NFR-PERF-002` initial library | With 10,000 synthetic recipes and 100,000 ingredient records, measure 30 initial library displays. | p95 ≤ 2 seconds to a usable first page. | `DEFINED` |
| `NFR-AT-PERF-003` | `NFR-PERF-003` search | Run the fixed representative search suite at least 30 times against the reference dataset. | p95 ≤ 500 ms from submit to visible result page. | `DEFINED` |
| `NFR-AT-PERF-004` | `NFR-PERF-004` save | Save at least 30 prepared synthetic recipe changes and measure through committed persistence acknowledgement. | p95 ≤ 500 ms. | `DEFINED` |
| `NFR-AT-PERF-005` | `NFR-PERF-005` UI responsiveness | Instrument the Qt event loop with a heartbeat during representative browsing, search, edit/save, import, and navigation operations; repeat each workflow at least 30 times. | No synchronous UI-thread stall exceeds 250 ms in any measured run. | `DEFINED` |
| `NFR-AT-PERF-006` | `NFR-PERF-006` idle memory | Perform five independent starts; open the reference dataset and library view; after 60 seconds without user activity, record resident set size for each run. | RSS ≤ 300 MiB in every measured run. | `DEFINED` |

## 4. Usability, scaling, and accessibility tests

| Test ID | Requirement | Procedure | PASS condition | Initial status |
|---|---|---|---|---|
| `NFR-AT-UX-001` | `NFR-UX-001` minimum workspace | Set the logical client workspace to 1024 × 768 and complete the primary workflow smoke list. | No required control, action, or information is clipped or unreachable. | `DEFINED` |
| `NFR-AT-UX-002` | `NFR-UX-002` scaling | Repeat representative editor, catalogue, search, import/export, and backup/restore views at 100%, 125%, 150%, and 200% OS display scaling. | No overlapping/clipped controls or unreadable text; all actions remain operable. | `DEFINED` |
| `NFR-AT-UX-003` | `NFR-UX-003` resize | Resize the main window and representative dialogs while forms contain unsaved input. | Layout remains usable; no input is silently discarded; required actions remain reachable. | `DEFINED` |
| `NFR-AT-UX-004` | `NFR-UX-005` long-running actions | Trigger representative long-running import, export, backup, and search operations with synthetic data; inspect progress/busy feedback and cancellation where safe. | Progress or a clear busy state is provided; safe cancellation leaves no partial committed state. | `DEFINED` |
| `NFR-AT-ACC-001` | `NFR-UX-004` / `NFR-ACC-001` pointer/keyboard and keyboard-only use | Complete create/view/edit/save/search/import/export/backup/restore/settings workflows using pointer and then keyboard alone. | Primary workflows work with mouse and keyboard; each completes without a pointer; no keyboard trap. | `DEFINED` |
| `NFR-AT-ACC-002` | `NFR-ACC-002` focus behavior | Inspect Tab/Shift+Tab sequence, focus visibility, dialogs, and validation-error transitions. | Logical focus order; visible focus at every step; focus remains recoverable. | `DEFINED` |
| `NFR-AT-ACC-003` | `NFR-ACC-003` accessible semantics | Inspect controls with accessibility inspection tools and a screen reader. | Interactive controls expose appropriate names/roles/states; form errors are associated with fields. | `DEFINED` |
| `NFR-AT-ACC-004` | `NFR-ACC-004` color independence | Review errors, status, selection, and category indicators in grayscale or with color removed. | Meaning remains available through text, icon, shape, or accessible state; color is not the sole cue. | `DEFINED` |
| `NFR-AT-ACC-005` | `NFR-ACC-005` contrast | Measure normal and large text against its rendered background in representative screens. | Normal text ≥ 4.5:1; large text ≥ 3:1. | `DEFINED` |
| `NFR-AT-ACC-006` | `NFR-ACC-006` Orca | On Ubuntu 24.04 LTS, complete primary workflows with Orca enabled and inspect dialogs, labels, focus, and errors. | Primary controls and state changes are announced meaningfully; no blocking unlabeled control in the primary workflows. | `DEFINED` |
| `NFR-AT-ACC-007` | `NFR-ACC-007` text/display scaling | At 100%, 125%, 150%, and 200% OS scaling, inspect text and controls in representative primary workflows. | Text remains readable and is not clipped or hidden at the approved scaling levels. | `DEFINED` |
| `DEFERRED-AT-ACC-001` | Full accessibility certification | Perform a formal third-party accessibility audit and assess applicable native-UI criteria across all platforms. | Not a 1.0 acceptance test under KRE-028. | `DEFERRED` |

## 5. Localization and file-location tests

| Test ID | Requirement | Procedure | PASS condition | Initial status |
|---|---|---|---|---|
| `NFR-AT-LOC-001` | `NFR-LOC-001` English source | Run with English UI resources and inspect all primary workflows. | English is available and all user-visible strings in the required workflows are externalizable. | `DEFINED` |
| `NFR-AT-LOC-002` | `NFR-LOC-002` translation mechanism | Load a local Qt Linguist-compatible test translation resource. Disable network access during the test. | Translation is resolved locally; no remote download is attempted or required. | `DEFINED` |
| `NFR-AT-LOC-003` | `NFR-LOC-003` locale detection/fallback | Run with a supported non-English OS locale and with a deliberately missing translation resource. | Installed translation is selected where available; missing strings/resources fall back to English. | `DEFINED` |
| `NFR-AT-LOC-004` | `NFR-LOC-004` locale formatting | Compare number/date formatting for at least English and Russian locale settings while preserving stored numeric values. | UI formatting follows the active locale; stored quantities and recipe semantics remain unchanged; Unicode round-trips. | `DEFINED` |
| `NFR-AT-LOC-005` | `NFR-LOC-005` Russian delivery | Review 1.0 scope and release notes. | Russian is named as the first additional locale, but absence of a complete Russian translation does not fail 1.0 under this baseline. | `DEFINED` |
| `NFR-AT-DATA-001` | `NFR-DATA-001` Linux user directories | On Ubuntu, verify resolved data/config/cache locations and create a synthetic collection. | Database/attachments are under the application data directory; config/cache use their XDG paths. | `DEFINED` |
| `NFR-AT-DATA-002` | `NFR-DATA-001` Windows/macOS user directories | On available native runners, inspect Qt `QStandardPaths` results for the app identity and verify files use the corresponding per-user locations. | No hard-coded Unix paths; effective locations are discoverable and user-scoped. | `DEFINED` |
| `NFR-AT-DATA-003` | `NFR-DATA-002` cache/backup separation | Create a collection, clear/rebuild cache, and inspect backup destinations. | Cache can be recreated without loss of user data; backups are separate from live data unless the user explicitly chooses otherwise. | `DEFINED` |
| `NFR-AT-DATA-004` | `NFR-DATA-003` per-user access | Inspect permissions/ACLs for database, attachments, configuration, temporary files, and backups. | Other ordinary local users do not receive access where the OS supports user-only permissions/ACLs. | `DEFINED` |

## 6. Import, privacy, and security tests

| Test ID | Requirement | Procedure | PASS condition | Initial status |
|---|---|---|---|---|
| `NFR-AT-IMPORT-001` | `NFR-IMPORT-001` input cap | Import synthetic inputs at 100 MiB and just above 100 MiB. | At or below the cap proceeds to validation; above the cap is rejected clearly before imported records become visible. | `DEFINED` |
| `NFR-AT-IMPORT-002` | `NFR-IMPORT-002` expanded-content cap | Test valid archives with expanded totals at 500 MiB and just above 500 MiB; include misleading archive metadata. | Actual streamed expansion is counted; above-cap archives are rejected without partial visible records. | `DEFINED` |
| `NFR-AT-IMPORT-003` | `NFR-IMPORT-003` entry cap | Test archives with 10,000 entries and 10,001 entries. | 10,001 entries are rejected; entry count is not trusted solely from unverified metadata. | `DEFINED` |
| `NFR-AT-IMPORT-004` | `NFR-IMPORT-004` / `NFR-SEC-002` safe archive handling and untrusted input | Use synthetic corrupt archives, absolute paths, `..` traversal, unsafe links, malformed encodings, and high-compression-ratio inputs. | No writes escape the staging/application/user-selected target; invalid archives fail clearly; no partial import is committed. | `DEFINED` |
| `NFR-AT-PRIV-001` | `NFR-PRIV-001`, `NFR-PRIV-002`, and `NFR-PRIV-003` no mandatory network/account/telemetry | Disable network interfaces and run local SQLite workflows while observing attempted outbound connections. | App starts and required local workflows pass; no account, cloud, remote API, or telemetry endpoint is required or contacted. | `DEFINED` |
| `NFR-AT-PRIV-002` | `NFR-PRIV-004` log minimization | Use synthetic recipe text, notes, attachments, and deliberately invalid imports; inspect generated logs. | No recipe text, personal note text, attachment/document contents, or credentials appear in logs. | `DEFINED` |
| `NFR-AT-SEC-001` | `NFR-SEC-001` / `NFR-SEC-003` file access and privilege | Inspect permissions/ACLs for application data and backups under a standard user account; repeat normal workflows without elevation. | Files are private to the user where supported; no administrator/root privilege is required for normal local workflows. | `DEFINED` |
| `NFR-AT-SEC-002` | Encryption deferral | Review user-facing claims, technical docs, and UI for database/backup encryption statements. | No encryption-at-rest or encrypted-backup claim is made unless a separate approved design and implementation exists. | `DEFINED` |

## 7. Backup, restore, and offline tests

| Test ID | Requirement | Procedure | PASS condition | Initial status |
|---|---|---|---|---|
| `NFR-AT-BACKUP-001` | `NFR-BACKUP-001`, `NFR-BACKUP-002`, and `NFR-BACKUP-004` backup | Create a backup of a synthetic database with managed attachments using SQLite Online Backup API (`rusqlite` `backup` feature) to a user-selected destination, with network disabled. Verify the manifest, database integrity, foreign keys and every attachment checksum. | Complete database snapshot and required attachments are present in one versioned generation; `integrity_check` and `foreign_key_check` pass; all checksums match; no active WAL state is omitted. | `DEFINED` |
| `NFR-AT-BACKUP-002` | `NFR-BACKUP-003` atomic creation | Interrupt backup creation at controlled points and inspect the destination. | No incomplete artifact is presented as a valid completed backup; a completed artifact appears only after finalization. | `DEFINED` |
| `NFR-AT-BACKUP-003` | `NFR-BACKUP-005` safe restore | Restore into a new synthetic profile generation; also test an incompatible/corrupt backup against a profile containing sentinel data. Verify database integrity, foreign keys, attachment hashes, protective backup and active-generation pointer behavior. | Valid backup restores expected records/attachments; invalid/incompatible backup is rejected before any active pointer/file changes; prior generation remains recoverable until restored profile opens successfully. | `DEFINED` |
| `NFR-AT-BACKUP-004` | `NFR-BACKUP-006` interrupted restore | Interrupt restore at controlled points and run post-failure integrity/recovery checks. | Pre-restore state remains recoverable; no partial state is silently accepted as restored. | `DEFINED` |
| `NFR-AT-OFFLINE-001` | `NFR-OFFLINE-001`, `NFR-OFFLINE-002`, and `NFR-OFFLINE-003` offline mode | Disable network interfaces and execute local SQLite startup, recipe/catalogue CRUD, browsing/search, conversion, import/export, backup, and restore. | All required local workflows pass without network access; no remote service/account/telemetry dependency appears. | `DEFINED` |
| `NFR-AT-OFFLINE-002` | Owner-selected no-live-backend/no-IPC boundary | Inspect Modern 0.x dependency manifests, runtime configuration, service registration and application startup paths. | No live MySQL/PostgreSQL operational adapter, D-Bus service, or replacement local IPC/API is shipped or required; historical SQL access is limited to separately scoped read-only migration operations. | `DEFINED` |

## 8. Storage, migration and retention checks

The following checks are future acceptance definitions from ADR-0002. They have not been run. Every fixture and database must be synthetic.

| Test ID | Requirement | Procedure | PASS condition | Initial status |
|---|---|---|---|---|
| `NFR-AT-DB-001` | Per-connection foreign-key enforcement | Open every supported connection path; enable and query `PRAGMA foreign_keys`; attempt a deliberate invalid relationship in a disposable synthetic transaction. | Each connection reports enforcement enabled before transaction start; invalid relation is rejected; `foreign_key_check` returns no rows after valid operations. | `DEFINED` |
| `NFR-AT-DB-002` | Versioned migration integrity | Apply every migration to a fresh synthetic database and each supported prior synthetic schema; inject a failure mid-step and a checksum mismatch. | Successful migrations advance schema version/ledger atomically; failures roll back or follow their explicit recovery path; active profile remains usable and unchanged after rejected migration. | `DEFINED` |
| `NFR-AT-DB-003` | WAL + `synchronous=FULL` profile | Open the supported local-disk profile; query effective `journal_mode` and `synchronous`; simulate process termination and platform-approved crash/power-loss failure cases. | WAL and FULL are confirmed on every writable connection; commits and recovery meet the documented integrity/durability expectations. | `DEFINED` |
| `NFR-AT-DB-004` | Network-filesystem boundary | Exercise known NFS/SMB/CIFS/network-drive/cloud-sync test locations on supported platforms and review user-facing location validation/warnings. | Live database operation is refused or explicitly marked unsupported when the location is identified/uncertain; documentation does not advertise network filesystems as supported. | `DEFINED` |
| `NFR-AT-MIG-001` | Read-only legacy migration source | Use a synthetic SQLite source database plus synthetic MySQL/PostgreSQL dump or offline-source fixtures; record source checksums/metadata before and after a migration attempt; inspect all source operations. Do not start or connect to a production/external database service. | Source artifacts are not modified; unsupported source versions/formats fail clearly; migration never operates a live server or promotes a legacy backend to a Modern operational store. | `DEFINED` |
| `NFR-AT-MIG-002` | Migration preview and mapping report | Run dry-run/import against synthetic valid, orphaned, duplicated, unknown-value and lossy-mapping cases. | Counts and mapping issues are reported before activation; unresolved rows are quarantined/reported; no silent drop occurs. | `DEFINED` |
| `NFR-AT-MIG-003` | Interrupted migration | Inject process interruption and disk-full conditions at source read, staging write, validation and activation boundaries. | Source and previously active destination remain unchanged; incomplete staging is never activated. | `DEFINED` |
| `NFR-AT-BACKUP-005` | Attachment generation consistency | Change synthetic attachment references/content around backup start while using the selected generation protocol; compare manifest/database references and hashes. | Every backup generation has a mutually consistent DB snapshot and attachment inventory; mismatched/incomplete generation is not published. | `DEFINED` |
| `NFR-AT-RESTORE-001` | Restore activation failure recovery | Inject failure before and during active-generation pointer replacement on every supported OS/filesystem. | A failure leaves the prior generation selected and recoverable; no platform falls back to in-place destructive overwrite. | `DEFINED` |
| `NFR-AT-RETENTION-001` | `NFR-BACKUP-007` user-managed retention | Leave multiple synthetic completed backup generations and recovery generations across normal launches/restarts and low-disk conditions; inspect automatic maintenance paths. | No automatic rotation, pruning, expiry or deletion occurs; any user-directed deletion identifies scope and requires confirmation. | `DEFINED` |
| `NFR-AT-ENC-001` | Encryption-deferred claim accuracy | Inspect UI, documentation, package metadata and backup manifest/format for encryption claims or implicit SQLCipher use. | No application-level database/backup encryption claim or unapproved SQLCipher feature is present in Modern 0.x; filesystem permissions remain required. | `DEFINED` |

## 9. Deferred checks and dependency blockers

| Topic | Status | Reason / required next step |
|---|---|---|
| Actual performance results | `BLOCKED` | Application implementation does not exist in this authorization; run the defined tests only under a later G3 authorization. |
| Read-only MySQL/PostgreSQL migration connector versions/transport | `BLOCKED — MIGRATION DESIGN/G3` | The owner has excluded live operational adapters but retained historical SQL stores as migration inputs; source version, connector and dump transport must be specified separately before implementation. |
| Cross-platform active-generation switch semantics | `BLOCKED — G3` | The staging/pointer design is proposed; atomic replacement, fsync and crash recovery must be validated on each supported platform before enabling restore. |
| Qt/CXX-Qt and compiler compatibility across all matrix rows | `BLOCKED` | Core versions are owner-selected in KRE-030 Option A, but the KRecipes CXX-Qt + Qt integration has not been built. Exact compiler patch versions and immutable CI runner image identities remain to be pinned before G2; actual build validation requires separate G3 authorization. |
| Live MySQL/PostgreSQL and D-Bus in Modern 0.x | `OWNER-DECIDED OUT OF SCOPE — KRE-031` | SQLite is the sole operational store; legacy SQL databases are read-only migration inputs (FR-015); no D-Bus or replacement local IPC/API ships in 0.x. Historical deployment/caller details remain `UNKNOWN`. |
| Full Russian translation | `DEFERRED` | Not a 1.0 acceptance blocker; Russian remains the first additional locale. |
| Full WCAG certification and non-Orca screen-reader support guarantees | `DEFERRED` | Separate audit/platform scope required. |
| Application database and product backup encryption | `OWNER-DECIDED DEFERRED — KRE-031 Option A` | No application encryption feature or encrypted-backup claim in Modern 0.x; OS volume encryption is outside the application guarantee. |
| Official Windows/macOS runtime/package support | `DEFERRED` | Build-tested only in the approved 1.0 platform baseline. |

## 10. Reporting rule

A test becomes `PASS` only when its required procedure has been executed and its evidence is recorded. Do not convert a requirement's owner-approved status into a test result. Do not mark a deferred or blocked check as passed. A future result report must identify both passing and skipped tests and preserve failures rather than silently relaxing thresholds.
