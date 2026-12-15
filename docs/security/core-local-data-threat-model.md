# Core Local-Data Security Baseline

- **Issue:** `KRE-076`
- **Status:** `IMPLEMENTATION PATCH PREPARED — TOOLCHAIN VALIDATION PENDING`
- **Baseline:** `main` at `d8011cb21e2c3602c5f786b17b9fc3fb22fba2541034eacd827caf0a03d620d6`
- **Classification:** `MODERNIZATION` plus `DOCUMENTATION`
- **Data rule:** synthetic data only; no real user database, recipe, attachment or backup was accessed.
- **Related requirements:** [Non-Functional Requirements](../product/non-functional-requirements.md), [Supported Platform Policy](../product/supported-platforms.md), [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md), [Desktop Shell](../development/desktop-shell.md).

## 1. Security objective and trust boundaries

Protect the local desktop process and its per-user files against accidental disclosure, unintended cross-user access, unsafe temporary-file reuse and unbounded local attachment writes. The application remains offline-first and has no telemetry, account, hosted API, crash-upload service or network requirement.

| Boundary | Assets | Required handling |
|---|---|---|
| Per-user application data | SQLite database, managed attachments and future local profile generations | Store below the OS-standard application data location; use owner-only POSIX directory permissions on Unix-like systems. |
| Preferences | Theme and window geometry only | Store below the per-user configuration location; reject a symlink/non-regular preferences file; restrict Unix file permissions. |
| Cache | Reproducible, non-authoritative files only | Store below the OS-standard per-user cache location; never use cache as the only copy of user data. |
| Managed attachments | User-provided image/document bytes | Stream with a fixed maximum, write to a create-new staging file below a private directory, hash before publication, and remove failed staging files without unlinking a pre-existing colliding path. |
| Process diagnostics | Qt messages and Rust panic payloads | Never emit message text, recipe content, notes, image bytes, credentials or local paths. Emit only fixed Qt severity markers; discard Rust panic payloads. |
| Build and CI | Source and synthetic test values | Static privacy checks and the runtime Qt log-redaction test must pass before the final CI artifact/attestation jobs run. |

The application's current Library page is still a placeholder and does not open a recipe database. The controls in this document establish the local-data boundary for the existing shell and persistence primitives; they do not claim that recipe CRUD or backup/restore is already wired into the UI.

## 2. Application data locations

On Linux, use the per-user XDG roots returned by Qt `QStandardPaths`:

| Purpose | Location |
|---|---|
| Data and database | `${XDG_DATA_HOME:-$HOME/.local/share}/krecipes/` |
| Configuration | `${XDG_CONFIG_HOME:-$HOME/.config}/krecipes/` |
| Cache | `${XDG_CACHE_HOME:-$HOME/.cache}/krecipes/` |

The application creates these directories before normal startup continues. It rejects a symlink or non-directory at the application-specific leaf. On Unix-like platforms it sets and verifies directory mode `0700`. If the permissions cannot be established, startup fails closed with a generic message that does not contain the path.

On Windows and macOS, use the application-specific `QStandardPaths::AppDataLocation`, `AppConfigLocation` and `CacheLocation`. Windows uses the inherited ACL of the per-user application location; Qt's `QFile::setPermissions()` does not edit or verify NTFS ACLs. Windows and macOS remain build-tested rather than officially supported under the current platform policy. Do not claim an independently verified Windows ACL as part of this baseline.

The preferences file is `preferences.ini` and contains only `appearance/theme` and `window/geometry`. On Unix-like platforms it is restricted to mode `0600`. Existing symlinks and non-regular files are rejected before use. `QSettings::setAtomicSyncRequired(true)` remains enabled for writes.

## 3. File and temporary-file handling

- Managed attachments are streamed; the whole input is not loaded into memory by the persistence adapter.
- One managed attachment is limited to `100 MiB`, matching the approved single local-input ceiling in the NFR baseline. The limit is checked before the next chunk is written.
- The attachment root and shard directories are set to mode `0700` on Unix-like platforms. Windows relies on the inherited per-user ACL of the application-data location; this ACL is not independently verified by the current Qt API.
- Staging files use exclusive `create_new` creation and mode `0600` on Unix. The file is changed to owner-read-only before publication. User-controlled names are not used as path components; final paths are derived from SHA-256 content digests.
- A failed stream removes only the staging file created by that operation; an exclusive-create collision never unlinks a pre-existing path. A successful stream publishes only the verified content-addressed object. The store does not silently garbage-collect immutable attachment objects.
- KRE-042 implements A1 backup generations using SQLite Online Backup API snapshots, private same-filesystem staging, exact manifest/checksum inventory and atomic directory publication. It copies only database-referenced content-addressed attachments under the shared backup barrier.
- KRE-042 implements B1 profile generations and append-only active-generation pointer records. Restore preview is read-only; restore-to-copy never changes the active profile; activation first verifies a new generation and makes a protective backup; rollback publishes a later pointer to a retained previous generation.
- Backup/profile staging uses exclusive creation, restrictive permissions, symlink/regular-file checks and owned cleanup on normal operation failures. A process/power failure can leave an unreferenced hidden staging directory; it is never listed as a completed generation and is not automatically deleted. Completed backups, generations and pointer history remain user-managed.

## 4. Logging and crash diagnostics

The Qt message handler discards debug/info message text and replaces warning/critical/fatal message text with fixed severity-only strings. It never writes the supplied `QString`, logging context, source file, function, line, recipe text, notes or local path. The current shell's previous `qWarning` call on preference persistence failure is removed.

The Rust bridge installs a silent panic hook before constructing the startup QObject. It discards the panic payload and emits no panic text to stdout or stderr. No crash-reporting SDK, minidump uploader, telemetry endpoint or remote diagnostic service is included. Operating-system crash dumps/core files remain controlled by the operating system and user environment, not by a KRecipes upload feature.

The application-path CTest verifies private directory permissions on Unix-like systems and rejects a symlinked application leaf. The Qt redaction test sends synthetic recipe text and a synthetic local path through debug/info/warning/critical messages and requires exact fixed warning/critical output with no canary content. A source-level CI guard rejects direct logging sinks in production source. Any future diagnostic feature must use an explicit privacy review and must not add free-form user data to messages.

## 5. Network and telemetry boundary

The shipped desktop target links Qt Core/Gui/Widgets and does not link Qt Network. The current locked Rust graph contains no approved runtime HTTP/socket client or telemetry SDK. A CI source guard rejects known Qt/Rust network APIs, network/telemetry dependencies and common telemetry/crash-reporting integrations.

Build-time dependency acquisition in CMake/CI is distinct from application runtime behavior. The application must not perform an outbound request as part of startup, local recipe access, local preferences or ordinary local workflows. No account, telemetry, cloud sync, remote backup or crash upload is authorized by KRE-076.

The static guard is a regression barrier, not a proof against every possible indirect or dynamically loaded network path. A future network-capable feature requires separate scope, threat analysis and approval; it must not weaken this local-first baseline.

## 6. Retention and deletion

- The cache is reproducible and is never the sole copy of user data.
- The application does not automatically delete, expire, rotate or prune user backups or recovery generations.
- The attachment store does not automatically garbage-collect immutable content-addressed files.
- Any future user-directed deletion must identify the affected data and require confirmation. Backup retention remains user-managed under ADR-0002.
- This issue does not implement backup retention, profile cleanup, export, import or restore.

## 7. Secure-defaults checklist

| Control | Implementation / evidence | Status |
|---|---|---|
| OS-standard per-user data/config/cache paths | `ApplicationPaths` and `QStandardPaths` | `IMPLEMENTED IN PATCH; RUNTIME CHECK PENDING` |
| Unix private directories | Mode `0700`, verified during startup, smoke test and application-path CTest | `IMPLEMENTED IN PATCH; RUNTIME CHECK PENDING` |
| Unix preferences file | Mode `0600`; symlink/non-regular file rejected | `IMPLEMENTED IN PATCH; RUNTIME CHECK PENDING` |
| Prepared SQL statements | Existing repository boundary and bound rusqlite parameters unchanged | `CONFIRMED AT SOURCE BASELINE; NO NEW SQL PATH` |
| No runtime network/telemetry | Source/lockfile policy guard and no Qt Network link | `IMPLEMENTED IN PATCH; STATIC CHECK PENDING` |
| Qt log redaction | Fixed-message handler and synthetic CTest | `IMPLEMENTED IN PATCH; RUNTIME CHECK PENDING` |
| Rust panic redaction | Silent panic hook discards payload | `IMPLEMENTED IN PATCH; RUST VALIDATION PENDING` |
| Bounded attachment writes | `100 MiB` hard ceiling | `IMPLEMENTED IN PATCH; RUST TEST PENDING` |
| Temporary attachment staging | Exclusive create-new; injected-reader cleanup and pre-existing collision regression tests | `IMPLEMENTED IN PATCH; RUST TEST PENDING` |
| Backup/restore staging and recovery | A1 private generation directories, SQLite Online Backup API, manifest/checksum verification, restore-to-copy, B1 append-only pointer, protective backup and rollback tests | `IMPLEMENTED IN KRE-042 PATCH; RUST VALIDATION PENDING` |
| CI gate | `privacy-baseline` required by artifact metadata job; Qt test in CTest | `IMPLEMENTED IN PATCH; CI RERUN PENDING` |

## 8. Claim status and limitations

- `CONFIRMED` — the pinned source baseline uses QSettings only for theme and window geometry; the Library page is not connected to a recipe database.
- `CONFIRMED` — the existing attachment store uses content-addressed paths, streamed writes, exclusive staging-file creation and SHA-256 verification; this patch adds private permissions, a fixed size ceiling and failure cleanup coverage.
- `CONFIRMED` — the build links Qt Core/Gui/Widgets and does not list Qt Network as a linked module.
- `INFERRED` — application-specific Windows paths normally inherit the current user's profile ACL; Qt's permission API does not independently establish or verify that ACL.
- `UNKNOWN` — native build/runtime results for this patch until the pinned Rust/Qt toolchain runs the tests.
- `UNKNOWN` — KRE-042 Rust formatting, type checking, native tests and Clippy until they run under the repository-pinned offline toolchain.
- `UNKNOWN` — Windows NTFS ACL quality on a specific machine; Windows is not an official supported runtime target in the current matrix.
- `UNKNOWN` — operating-system core-dump policy on a particular user system.

No real user database, recipe, attachment, backup, credential or configuration was opened. No new dependency is added. No G1/G2/G4 decision, branch protection setting, issue state, merge or release is changed.

## 9. Validation commands

```sh
python3 scripts/check-privacy-baseline.py
cargo fmt --all -- --check
cargo test -p krecipes_persistence --locked --offline
cargo test --workspace --exclude krecipes_qt_bridge --locked --offline
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked --offline -- -D warnings
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
git diff --check
```

Do not allow CMake FetchContent or Cargo to download dependencies during this task. If the exact pinned sources/toolchain are not already available locally, report the corresponding commands as `NOT RUN`; do not install or substitute toolchains.
