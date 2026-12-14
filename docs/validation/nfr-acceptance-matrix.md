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
| `NFR-AT-BACKUP-001` | `NFR-BACKUP-001`, `NFR-BACKUP-002`, and `NFR-BACKUP-004` backup | Create a backup of a synthetic database with managed attachments to a user-selected destination, with network disabled. Verify the backup format and integrity metadata. | Complete DB state and attachments are present at the user-selected destination; integrity verification passes; completed backup is versioned. | `DEFINED` |
| `NFR-AT-BACKUP-002` | `NFR-BACKUP-003` atomic creation | Interrupt backup creation at controlled points and inspect the destination. | No incomplete artifact is presented as a valid completed backup; a completed artifact appears only after finalization. | `DEFINED` |
| `NFR-AT-BACKUP-003` | `NFR-BACKUP-005` safe restore | Restore into a clean test profile; also test an incompatible/corrupt backup against a profile containing sentinel data. | Valid backup restores expected records/attachments; invalid/incompatible backup is rejected before replacing the target; protective backup and confirmation are enforced. | `DEFINED` |
| `NFR-AT-BACKUP-004` | `NFR-BACKUP-006` interrupted restore | Interrupt restore at controlled points and run post-failure integrity/recovery checks. | Pre-restore state remains recoverable; no partial state is silently accepted as restored. | `DEFINED` |
| `NFR-AT-OFFLINE-001` | `NFR-OFFLINE-001`, `NFR-OFFLINE-002`, and `NFR-OFFLINE-003` offline mode | Disable network interfaces and execute local SQLite startup, recipe/catalogue CRUD, browsing/search, conversion, import/export, backup, and restore. | All required local workflows pass without network access; no remote service/account/telemetry dependency appears. | `DEFINED` |
| `NFR-AT-OFFLINE-002` | `NFR-OFFLINE-004` optional adapter isolation | If KRE-027 retains an optional remote database adapter, make its endpoint unavailable while using the independent local SQLite collection. | The remote adapter reports a clear connectivity failure and does not corrupt or disable the local collection. Skip if no server-backed adapter is approved. | `BLOCKED — KRE-027` |

## 8. Deferred checks and dependency blockers

| Topic | Status | Reason / required next step |
|---|---|---|
| Actual performance results | `BLOCKED` | Application implementation does not exist in this authorization; run the defined tests only under a later G3 authorization. |
| Qt/CXX-Qt and compiler compatibility across all matrix rows | `BLOCKED` | Core versions are owner-selected in KRE-030 Option A, but the KRecipes CXX-Qt + Qt integration has not been built. Exact compiler patch versions and immutable CI runner image identities remain to be pinned before G2; actual build validation requires separate G3 authorization. |
| Live MySQL/PostgreSQL and D-Bus effects | `BLOCKED — KRE-027` | Resolve FR-018 and FR-019 before claiming the offline/security boundary for any optional external mode. |
| Full Russian translation | `DEFERRED` | Not a 1.0 acceptance blocker; Russian remains the first additional locale. |
| Full WCAG certification and non-Orca screen-reader support guarantees | `DEFERRED` | Separate audit/platform scope required. |
| Database/backup encryption | `DEFERRED / NOT DECIDED` | Separate threat model, design, key lifecycle, and owner decision required. |
| Official Windows/macOS runtime/package support | `DEFERRED` | Build-tested only in the approved 1.0 platform baseline. |

## 9. Reporting rule

A test becomes `PASS` only when its required procedure has been executed and its evidence is recorded. Do not convert a requirement's owner-approved status into a test result. Do not mark a deferred or blocked check as passed. A future result report must identify both passing and skipped tests and preserve failures rather than silently relaxing thresholds.
