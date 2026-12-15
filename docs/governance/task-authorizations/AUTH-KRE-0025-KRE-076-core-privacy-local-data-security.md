# AUTH-KRE-0025 — KRE-076 Core Privacy and Local-Data Security

- **Authorization ID:** `AUTH-KRE-0025`
- **State:** `G3 GRANTED — ONE-TIME — CONSUMED BY DELIVERY OF THE SCOPED IMPLEMENTATION PATCH; NATIVE VALIDATION PENDING`
- **Issue / task:** `KRE-076` — Establish the core privacy and local-data security baseline for 0.1.0 (`#68`)
- **Authorizing human:** Nikolay Iankovich, Human Project Owner (identity recorded in EVIDENCE-0016)
- **Date granted:** `2026-12-15`
- **Approval reference:** The Human Project Owner's direct instruction in the project conversation dated `2026-12-15` to execute KRE-076 as the current implementation stage, with approval to proceed under a task-specific G3 authorization. The owner separately approved the KRE-042 A1/B1 design choices; those choices are not part of this authorization.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / exact baseline:** `main` at commit `d8011cb21e2c3602c5f786b17b9fc3fb22fba2541034eacd827caf0a03d620d6`
- **Change category:** `MODERNIZATION` and `DOCUMENTATION`
- **Risk level:** `HIGH` — local-data access boundaries, file permissions, diagnostic redaction and CI security gates.
- **AI capability authorized:** `L3 — Implementer`, limited strictly to this record.
- **Expiry / consumption:** This one-time authorization is consumed by delivery of the scoped `.diff` and execution report. It expires if the baseline changes materially, the file scope changes, new dependencies or permissions are required, or the Human Project Owner revokes it.

## 1. Authorized objective

Implement the KRE-076 core privacy/local-data baseline for the independently authored Modern desktop shell, using the existing owner-approved NFR, platform and ADR constraints. No new online capability, encryption guarantee, backup/restore workflow or import-parser behavior is authorized.

## 2. Authorized implementation scope

- Resolve and create the OS-standard per-user data, configuration and cache directories before normal shell startup.
- Enforce and verify owner-only `0700` directory permissions and `0600` preferences-file permissions on Unix-like platforms; reject leaf symlinks and non-regular preferences files.
- Keep preferences limited to the currently defined theme and window-geometry values.
- Redact Qt log messages and Rust panic payloads so private content, notes, attachment bytes, credentials and filesystem paths are not emitted.
- Keep runtime network and telemetry integrations out of the local application and add source/dependency regression checks.
- Bound managed attachment writes to `100 MiB`, use exclusive private staging files, avoid path-derived error messages, and test cleanup after injected failure plus preservation of pre-existing collision paths.
- Document data locations, permission behavior, retention, privacy limitations and CI gates.
- Add a privacy check to CI and a synthetic runtime Qt log-redaction test.

## 3. Exact authorized file scope

Only the following paths may be created or modified:

### Application and persistence

- `CMakeLists.txt`
- `src/qt/infrastructure/application_paths.h` (new)
- `src/qt/infrastructure/application_paths.cpp` (new)
- `src/qt/infrastructure/privacy_log.h` (new)
- `src/qt/infrastructure/privacy_log.cpp` (new)
- `src/qt/infrastructure/qsettings_preferences_repository.cpp`
- `src/qt/main.cpp`
- `src/qt/main_window/main_window.cpp`
- `tests/application_paths_test.cpp` (new)
- `tests/privacy_log_test.cpp` (new)
- `crates/persistence/src/attachments.rs`
- `crates/persistence/src/lib.rs`
- `crates/persistence/tests/attachment_store.rs`
- `crates/qt-bridge/src/qt_object.rs`

### Validation and CI

- `.github/workflows/build.yml`
- `scripts/check-privacy-baseline.py` (new)
- `scripts/test_privacy_log.py` (new)

### Documentation and authorization

- `docs/security/core-local-data-threat-model.md` (new)
- `docs/development/desktop-shell.md`
- `docs/development/ci-quality-security.md`
- `docs/provenance/approved-input-ledger.md`
- `docs/governance/task-authorizations/README.md`
- `docs/governance/task-authorizations/AUTH-KRE-0025-KRE-076-core-privacy-local-data-security.md` (new)

No other path is authorized.

## 4. Approved inputs and baseline

The exact requirements and source blob identities used by this task are recorded in the KRE-076 extension to `docs/provenance/approved-input-ledger.md`. The implementation is limited to the independently authored Modern project. No KDE Invent/legacy source, historical fixture, upstream asset, real recipe data, user backup or credential is an approved input.

## 5. Permitted tools and commands

Permitted tools:

- Read-only public GitHub repository inspection through the approved connector for the exact baseline and listed files.
- Local patch-generation shell, Git diff/apply parsing, and Python 3 standard library.
- The repository-pinned Rust 1.100.1/Cargo, Qt 6.12.1, CMake 3.31.6 and Ninja 1.13.2 when already available in the approved environment.
- Temporary directories, synthetic file payloads, and synthetic SQLite databases only.

Only read-only public GitHub repository inspection through the approved connector is permitted; no other network access is authorized. Do not install dependencies, update the toolchain, fetch Cargo crates, run CMake FetchContent downloads, contact services, or change dependency versions. If pinned sources are not already present, report affected checks as `NOT RUN`.

Permitted validation commands, from the exact authorized worktree:

```sh
git status --short --branch
git rev-parse HEAD
python3 scripts/check-privacy-baseline.py
cargo metadata --format-version 1 --locked --offline
cargo fmt --all -- --check
cargo test -p krecipes_persistence --locked --offline
cargo test --workspace --exclude krecipes_qt_bridge --locked --offline
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked --offline -- -D warnings
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
git diff --check
```

The CTest suite runs `application-paths-private-permissions` and invokes `scripts/test_privacy_log.py` against the dedicated synthetic Qt logging test executable. CMake commands may run only when all pinned FetchContent inputs are already available locally; they must not acquire sources over the network.

## 6. Required tests and acceptance criteria

1. Startup creates the approved per-user data/config/cache directories and verifies Unix owner-only permissions; the application-path CTest verifies `0700` behavior and symlink rejection. Startup fails closed on a symlink/non-directory or an inability to restrict permissions.
2. Preferences remain limited to theme and geometry; on Unix the file is owner-only and a symlink/non-regular file is rejected.
3. Synthetic Qt warning/critical messages containing a recipe-body canary and a fake local path produce only the fixed severity markers.
4. Rust panic diagnostics discard the panic payload and emit no text.
5. The static source/dependency guard rejects direct production logging sinks, known runtime network APIs, telemetry SDKs and prohibited network/telemetry crates.
6. A synthetic attachment at or below `100 MiB` is accepted; a subsequent byte above the ceiling is rejected before that chunk is written.
7. An injected attachment-reader failure leaves no staging file; a create-new collision preserves the pre-existing file; Unix directory and published-file permissions are checked.
8. The `privacy-baseline` CI job is a dependency of final artifact metadata/attestation, so a failed guard prevents the provenance-ready artifact.
9. Formatting, Rust tests, C++ build and CTest pass, or unavailable checks are explicitly reported as `NOT RUN` with the reason.

## 7. Explicit exclusions

This authorization does not permit:

- KRE-042 backup, restore, generation-pointer, rollback or retention implementation;
- KRE-060 archive/XML/HTML parser hardening or any importer/exporter feature;
- changes to the legacy source tree, upstream assets or historical fixtures;
- access to real user recipe databases, backups, credentials, personal data or production profiles;
- runtime network services, telemetry, analytics, cloud sync or crash upload;
- application-level or backup encryption, or any encryption-at-rest claim;
- database schema/migration changes or new external dependencies;
- modification of `AGENTS.md`, gate definitions, accepted ADRs or unrelated governance files;
- branch protection/ruleset configuration, GitHub issue-state changes, remote file writes, branch creation, commits, pushes, PRs, merge, tags, packages or release;
- any G1/G2/G4 decision or any claim that a patch is merged, released or production validated.

## 8. Required execution report and gate effect

Report exact changed paths, checks actually run, test results, tests not run, known Windows ACL/runtime limitations, and confirmation that no real data or external service was used.

- G1: unchanged.
- G2: unchanged; existing owner-approved requirements are implemented without amending an ADR.
- G3: `GRANTED — ONE-TIME — KRE-076 ONLY` under this record; consumed by patch delivery.
- G4: unchanged — `NOT GRANTED`.

This authorization does not authorize merge, release or implementation of KRE-042 or any other issue.

## 9. Delivery and validation report

- The English unified `.diff` is prepared against the exact `main` baseline above.
- The patch adds no external dependency and does not modify `Cargo.lock`.
- The patch-generation environment has Python 3.13.5, CMake 3.31.6, Ninja 1.12.1 and Git 2.47.3, but no `cargo`, `rustc`, Qt SDK or local repository worktree/archive. Rust formatting/tests/Clippy, CMake configure/build, CTest and worktree `git diff --check` are therefore `NOT RUN`.
- Patch syntax/stat parsing is performed with Git against the generated diff; that does not prove clean application to a local working tree or successful native behavior.
- No GitHub writes, issue-state changes, branch operations, commits, pushes, PRs, merge, tags or releases were performed.
