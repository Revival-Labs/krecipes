# AUTH-KRE-0026 — KRE-042 Verifiable Backup, Restore and Recovery

- **Authorization ID:** `AUTH-KRE-0026`
- **State:** `G3 GRANTED — ONE-TIME — NOT YET CONSUMED`
- **Issue / task:** `KRE-042` — Implement verifiable backup, restore and recovery workflows (`#34`)
- **Authorizing human:** Nikolay Iankovich, Human Project Owner (identity recorded in the project governance records)
- **Date granted:** `2026-12-15`
- **Approval reference:** The Human Project Owner's direct instruction in the project conversation dated `2026-12-15`: “Отдельной G3-авторизации KRE-042 в реестре нет — нужно сделать”, read together with the owner's previously recorded selection of A1 (Generation Directory) and B1 (Versioned Active-Generation Pointer) for KRE-042. This record formalizes that task-specific G3 grant; it does not rely on issue state as authorization.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / exact baseline:** KRE-076 implementation commit `cc33a252e2d8dace047e076501a7fcb72095e732bd48a2407138fae1bf88fccc` (`[KRE-076] Establish the core privacy and local-data security baseline for 0.1.0`). The implementation patch must be based on this exact commit or stop for a refreshed authorization.
- **Accepted ADR:** [ADR-0002 — Local-First Storage and Data Migration](../../adr/ADR-0002-local-first-storage-and-data-migration.md), `ACCEPTED WITH CONDITIONS — G2`.
- **Owner-selected KRE-042 design:** `A1 — Generation Directory`; `B1 — Versioned Active-Generation Pointer`.
- **Change category:** `MODERNIZATION`, `RECOVERY`, and `DOCUMENTATION`.
- **Risk level:** `HIGH` — backup integrity, active profile selection, restore and rollback.
- **AI capability authorized:** `L3 — Implementer`, limited strictly to this record.
- **Expiry / consumption:** One-time. It is consumed by delivery of the scoped KRE-042 implementation patch and execution report. It expires if the baseline changes materially, an unlisted path or dependency version is required, the approved A1/B1 semantics must change, or the Human Project Owner revokes it.

## 1. Authorized objective

Implement local, verifiable backup and recovery use cases for the independently authored KRecipes Modern persistence layer. The implementation must preserve the active collection on failed or interrupted backup/restore and must use synthetic databases and attachments only.

KRE-076 is treated as completed by the Human Project Owner. Its implementation is present in the pinned KRE-076 baseline. KRE-076's remaining native-validation status, if any, is not silently represented as passed by this authorization.

## 2. Binding design contract

### 2.1 A1 — Generation Directory

A completed backup is one uniquely named generation directory on the destination filesystem. It contains:

```text
krecipes-backup-<timestamp>-<generation-id>/
  manifest.json
  database.sqlite
  attachments/<sha256>
  checksums.sha256
```

The manifest is versioned and records application/backup/schema versions, generation ID, creation time, SQLite database length and SHA-256, and the sorted attachment inventory with lengths, media types and SHA-256 values. It must not contain recipe bodies, notes, credentials or private absolute paths. The checksum list covers the manifest and every payload file; it does not checksum itself.

Create the generation in an exclusive private staging directory on the same filesystem as its final destination. Use SQLite's Online Backup API through the already-enabled `rusqlite` `backup` feature; never copy the live database file directly. Copy only verified, database-referenced content-addressed attachments. Verify the database with `PRAGMA integrity_check` and `PRAGMA foreign_key_check`, verify every payload digest/length, flush files and directories, then publish the complete generation with a same-filesystem atomic rename to a previously unused final name. A staging directory is never presented as a completed backup.

### 2.2 B1 — Versioned Active-Generation Pointer

An active profile is selected by immutable, monotonically versioned pointer records under a private `active-generation/` directory. Each record contains a pointer-format version, monotonically increasing sequence, target generation ID and integrity checksum. Write and flush a uniquely named temporary record, then atomically rename it to a new, previously unused sequence filename. Do not overwrite or truncate an existing pointer record. The highest valid sequence selects the active generation.

A successful restore stages a new profile generation, verifies it completely, creates and verifies a protective backup of the current active profile, and only then publishes the next pointer record. Retain the previous generation and all prior pointer records. Rollback is a new, higher-sequence pointer record that references the prior generation; it is not destructive replacement or deletion. If publication fails, the previously selected generation remains active.

### 2.3 Restore operations

- **Preview:** read-only validation of manifest/version, exact file inventory, path safety, regular-file/no-symlink constraints, size bounds, SHA-256, SQLite integrity/foreign keys and application/schema compatibility. It must not mutate the source backup or active profile.
- **Restore-to-copy:** build and verify a new profile generation at a caller-selected destination without changing the active-generation pointer.
- **Restore/activate:** create a verified staged generation, protect the current active profile, then publish the B1 pointer. Keep the prior generation recoverable.
- **Rollback:** publish a later B1 pointer to the retained prior generation and verify that it can be opened.

All backup/restore staging directories and files must follow the KRE-076 private-directory, exclusive-create, restrictive-permission, symlink-rejection and owned-cleanup baseline. Attachment/database mutation and the backup snapshot boundary must be serialized through one shared in-process backup barrier. Retention stays user-managed: do not automatically expire, rotate, prune or delete completed backups, generations or recovery copies.

## 3. Exact authorized file scope

Only the following paths may be created or modified.

### New application and persistence implementation

- `crates/application/src/backup.rs` (new)
- `crates/persistence/src/backup.rs` (new)
- `crates/persistence/src/backup_barrier.rs` (new)
- `crates/persistence/src/generation.rs` (new)
- `crates/persistence/src/restore.rs` (new)
- `crates/persistence/tests/backup_restore.rs` (new)
- `docs/development/backup-restore.md` (new)

### Existing application and persistence paths

- `crates/application/src/lib.rs`
- `crates/persistence/Cargo.toml`
- `crates/persistence/src/attachments.rs`
- `crates/persistence/src/lib.rs`
- `crates/persistence/src/unit_of_work.rs`
- `crates/persistence/tests/common/mod.rs`
- `Cargo.lock`

### Documentation and governance paths

- `docs/security/core-local-data-threat-model.md`
- `docs/governance/gate-status.md`
- `docs/governance/task-authorizations/README.md`
- `docs/governance/task-authorizations/AUTH-KRE-0026-KRE-042-backup-restore-recovery.md` (new)
- `docs/provenance/approved-input-ledger.md`

No other path is authorized. In particular, do not modify `AGENTS.md`, schema migration SQL, existing migration history, Qt UI/startup code, CMake configuration, CI workflow, or repository/branch settings.

## 4. Approved inputs and dependency boundary

The exact input paths and blob identities are recorded in the KRE-042 extension to `docs/provenance/approved-input-ledger.md`. The permitted technical inputs are the accepted ADR-0002 and G2 record, the KRE-076 privacy baseline and its private application-path/attachment controls, and the independently authored Modern persistence/application APIs at the pinned baseline.

The persistence crate may add direct dependencies only on versions already present in the pinned `Cargo.lock`:

- `serde = 1.0.230` (derive feature only)
- `serde_json = 1.0.157`
- `getrandom = 0.4.4`

`Cargo.lock` may change only to record the corresponding direct dependency edges for `krecipes_persistence`. Do not add a package, change an existing version/checksum, enable an unrelated feature, or update the toolchain. If the required graph cannot be resolved offline from the existing lock/index/cache, stop and report the blocker; do not install or fetch dependencies.

No KDE Invent source, legacy code/assets, historical fixtures, real user recipe data, personal backups, credentials or external data are approved inputs.

## 5. Permitted tools, commands and tests

Permitted tools:

- Read-only GitHub repository inspection for the pinned commit and listed input paths.
- Local shell, Git diff/apply parsing, and Python 3 standard library for patch preparation and structural checks.
- The repository-pinned Rust/Cargo toolchain already present in the approved environment; no toolchain installation or substitution.
- Temporary directories, synthetic SQLite databases, synthetic recipe rows and synthetic attachment bytes only.

Network policy: no runtime network, no remote filesystem, no database server, no Cargo registry access, no CMake FetchContent, and no dependency download. Read-only GitHub connector inspection is the only permitted remote read. All Cargo commands must be offline.

Permitted validation commands, only against the exact authorized worktree:

```sh
git status --short --branch
git rev-parse HEAD
cargo metadata --format-version 1 --locked --offline
cargo fmt --all -- --check
cargo check -p krecipes_application --locked --offline
cargo check -p krecipes_persistence --locked --offline
cargo test -p krecipes_application --locked --offline
cargo test -p krecipes_persistence --locked --offline
cargo test --workspace --exclude krecipes_qt_bridge --locked --offline
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked --offline -- -D warnings
git diff --check
```

If the exact pinned toolchain or crate cache is unavailable, mark the corresponding checks `NOT RUN`; do not install, substitute, fetch or claim a pass.

## 6. Required synthetic tests and acceptance criteria

1. A backup of an open WAL-mode SQLite database is a consistent Online Backup API snapshot, including committed rows and excluding an uncommitted transaction.
2. The database snapshot and attachment inventory are captured under the shared backup barrier; only attachment hashes referenced by the snapshot are copied, and every copied byte stream is length/SHA-256 verified.
3. A completed A1 generation has a valid versioned manifest and checksum list; its final directory appears only after all payloads and verification succeed.
4. Injected failures during snapshot, attachment copy, manifest/checksum writing, flush or publication do not publish a completed generation and do not remove pre-existing/colliding paths. Cleanup removes only staging paths created by the failing operation.
5. Restore preview is read-only and rejects unsupported format/schema versions, malformed or oversized manifests, duplicate/unexpected entries, path traversal, absolute paths, symlinks/non-regular files, missing payloads, checksum/length mismatches and invalid SQLite databases.
6. Restore-to-copy creates a fully verified copy while leaving the active pointer and active generation unchanged.
7. Activation writes a new B1 pointer only after a protective backup and full staged-generation verification; an injected failure before pointer publication leaves the previous active generation selected.
8. B1 pointer records are monotonically versioned, immutable and atomically published without replacing an existing pointer. A successful rollback publishes a later pointer to the retained previous generation.
9. The prior generation, completed backup generations and previous pointer records are not automatically deleted or pruned.
10. Tests use synthetic data only; errors and diagnostics contain no recipe body, note, attachment content or sensitive local path.
11. `cargo fmt`, application/persistence tests and Clippy pass, or unavailable checks are explicitly reported as `NOT RUN` with the reason.

## 7. Explicit exclusions and protected behavior

This authorization does not permit:

- legacy import/migration, MySQL/PostgreSQL adapters, archive/XML/HTML parser work or KRE-060 changes;
- schema redesign, new migrations, edits to existing migration SQL/ledger semantics, recipe CRUD or domain-model changes;
- encryption-at-rest, backup encryption, key management or claims that database/backups are encrypted;
- network services, remote backups, cloud sync, telemetry, crash upload or hosted accounts;
- automatic retention, rotation, expiry, pruning, orphan deletion or garbage collection;
- use of real user databases, recipes, attachments, backups, credentials or production profiles;
- Qt UI workflow, shell startup/database wiring, new settings, CMake or CI workflow changes;
- changing A1/B1 semantics or weakening private staging, verification, checksum, integrity, symlink or rollback requirements;
- changing `AGENTS.md`, G0/G1/G2/G4 decisions, accepted ADRs or repository policies;
- GitHub issue-state changes, branch creation, repository writes, commits, pushes, PR creation, merge, tags, packages or release.

G4 remains required for every merge and public release. The authorization is for one KRE-042 implementation patch only; it creates no standing G3 authority and authorizes no other issue.

## 8. Required execution report and gate effect

The delivery report must list exact changed paths, the baseline SHA, backup format/pointer semantics, dependencies and lockfile delta, checks actually run, test results, tests not run, any platform limits and confirmation that no real data or external services were used.

- G0: unchanged.
- G1: unchanged (`ACCEPTED WITH LIMITATIONS`).
- G2: unchanged (`ACCEPTED WITH CONDITIONS` under KRE-034; ADR-0002 is not amended by this implementation).
- G3: `GRANTED — ONE-TIME — KRE-042 ONLY` under this record; remains unconsumed until patch delivery.
- G4: unchanged — `NOT GRANTED`.

**Approver:** Nikolay Iankovich, Human Project Owner.

**Revocation:** The Human Project Owner may revoke this one-time authorization by a recorded governance decision before delivery. Any baseline, scope, dependency or design change outside this record requires a new owner decision and authorization.
