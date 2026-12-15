# AUTH-KRE-0023 — KRE-040 SQLite Schema and Transactional Migrations (G3 Execution Record)

- **Authorization ID:** `AUTH-KRE-0023`
- **State:** `ONE-TIME G3 AUTHORIZATION CONSUMED BY PATCH DELIVERY — IMPLEMENTATION PATCH DELIVERED; CARGO LOCKFILE AND RUST VALIDATION INCOMPLETE`
- **Issue / task:** `KRE-040` — Create the normalized SQLite schema and transactional migration framework (`#32`; currently `CLOSED — completed`, observed `2026-12-15T03:57:57Z`)
- **Prepared by:** AI assistant, following the Human Project Owner's explicit selection of the KRE-040 design options
- **Authorizing human:** Human Project Owner recorded in EVIDENCE-0016
- **Date granted:** `2026-12-15`
- **Approval reference:** The Human Project Owner's explicit response in the project conversation on `2026-12-15`: `Я подтверждаю и разрешаю приступить к разработке.`
- **Expiry / review condition:** The one-time grant is limited to the exact baseline, dependencies, files, commands and exclusions in this record. Any scope or dependency change requires a revised authorization and a new explicit grant. The grant is consumed by delivery of this implementation patch and execution report.
- **AI capability requested:** `L3 — Implementer`, limited to the exact paths, commands and actions below

## 1. Authorized target

- Repository: `https://github.com/Revival-Labs/krecipes`
- Branch / baseline observed: `main` at `498f8736814066e1492313ff7ea26394eb448e696ee3330f138e690101d6d761`
- Change category: `MODERNIZATION`
- Risk level: `HIGH` (durable storage, schema integrity, migrations and attachment lifecycle)
- Accepted architecture records:
  - ADR-0002 — `ACCEPTED WITH CONDITIONS — G2 (2026-12-14)`; its implementation-level conditions remain binding.
  - ADR-0005 — `ACCEPTED WITH OPEN ITEM — G2 (2026-12-15)`; no `SubstituteLink` schema or endpoint interpretation is permitted while its endpoint scope remains open.
  - ADR-0006 — `ACCEPTED — G2 (2026-12-15)`.
- Issue-state note: GitHub issue `#32` was observed as `CLOSED / completed`. This authorization did not reopen, edit or otherwise change the issue. The Human Project Owner explicitly granted implementation while the issue remained closed; the authorization did not change the issue state.

### Approved dependency pins

- `rusqlite = "=0.44.0"`, with `default-features = false` and features `bundled` and `backup`. Use the bundled SQLite engine identified as `3.55.0` in EVIDENCE-0026. The `backup` feature is enabled for the accepted storage direction, but no backup/restore workflow is implemented by KRE-040.
- `sha2 = "=0.11.3"` for SHA-256 migration checksums and content-addressed attachment verification; package metadata and license observations are recorded in EVIDENCE-0027.
- No other new direct dependency is permitted. Transitive packages may enter `Cargo.lock` only as required by these exact pins and only after their resolved licenses have been reviewed. If the required dependency closure is not acceptable, stop and request a new owner decision; do not silently substitute versions or libraries.
- The new persistence crate must declare `rust-version = "1.89"` explicitly because rusqlite 0.44.0 declares that MSRV. Do not change the workspace-wide Rust version (`1.88`), edition, toolchain pin or unrelated dependency pins.

The Human Project Owner explicitly granted this exact G3 scope on `2026-12-15`. The grant was one-time and is consumed by delivery of the scoped local implementation patch and this execution report. It does not grant GitHub writes, issue-state changes, branch/commit/PR creation, merge or release.

## 2. Objective and scope

Create an independently authored, normalized SQLite schema for the accepted modern recipe/catalogue model; a Rust persistence crate with safe per-connection configuration, exact-value storage codecs, a small transactional migration runner and an immutable external attachment store; schema/migration documentation; and temporary-database integration tests using synthetic data only.

The physical schema must be derived from ADR-0005/ADR-0006 and the modern target model. It must not be copied from or reverse-engineered into a presumed equivalent of the historical schema. No legacy schema import or compatibility migration is included.

### In-scope files — only these paths were authorized

Existing files permitted for update:

- `Cargo.toml` — add only `crates/persistence` to workspace members.
- `Cargo.lock` — add only the exact new dependency closure needed by the approved pins; no unrelated dependency refresh.
- `docs/architecture/modern-data-model.md` — add the approved physical-persistence and attachment-boundary notes without changing domain semantics.
- `docs/evidence/README.md` — register EVIDENCE-0027.
- `docs/governance/task-authorizations/README.md` — record the granted one-time authorization and keep its consumed status accurate.

New crate and implementation files authorized:

- `crates/persistence/Cargo.toml`
- `crates/persistence/src/lib.rs`
- `crates/persistence/src/connection.rs`
- `crates/persistence/src/migration.rs`
- `crates/persistence/src/schema.rs`
- `crates/persistence/src/attachments.rs`
- `crates/persistence/migrations/0001_initial_schema.sql`
- `crates/persistence/tests/common/mod.rs`
- `crates/persistence/tests/fresh_install.rs`
- `crates/persistence/tests/migration_paths.rs`
- `crates/persistence/tests/rollback.rs`
- `crates/persistence/tests/foreign_keys.rs`
- `crates/persistence/tests/migration_integrity.rs`
- `crates/persistence/tests/attachment_store.rs`

New documentation/evidence/authorization files authorized:

- `docs/architecture/sqlite-schema.md`
- `docs/development/sqlite-migrations.md`
- `docs/evidence/EVIDENCE-0027-rust-storage-dependency-metadata.md`
- `docs/governance/task-authorizations/AUTH-KRE-0023-KRE-040-sqlite-schema-and-migrations.md`

No other path may be created, updated, renamed or deleted under this authorization.

### 2.1 Approved SQLite and connection policy

- Use bundled SQLite through the exact rusqlite pin above; do not add a system-SQLite fallback.
- Every opened connection must enable `PRAGMA foreign_keys=ON` before any transaction or statement and verify that the effective value is `1`; fail closed otherwise.
- Writable database connections must use WAL and `synchronous=FULL`, and verify their effective settings. Document that active databases on network filesystems are unsupported.
- Use prepared statements and explicit transactions for multi-row operations. No extension loading, SQLCipher, encryption claim or network database backend is in scope.

### 2.2 Approved identity and numeric storage mapping

- Persist a domain `NonZeroU64` identifier as exactly 8 bytes of unsigned big-endian BLOB. Enforce BLOB type and length in SQL and reject the all-zero value. Do not narrow IDs to SQLite's signed 64-bit INTEGER range.
- Persist an `i128` Decimal coefficient as exactly 16 bytes of big-endian two's-complement BLOB; persist scale separately as INTEGER with `CHECK(scale BETWEEN 0 AND 18)`. No `REAL`, `NUMERIC`, lossy decimal text or implicit rounding is permitted.
- Exact rational conversion numerators/denominators must use exact integer storage and be validated for a positive, non-zero denominator before acceptance. No floating-point conversion is permitted.
- Persist `u32` positions as SQLite INTEGER with an explicit `0..=4294967295` check. Persist booleans as INTEGER with `CHECK(value IN (0,1))`.
- Add an `id_sequences` table and transactional allocation that can issue the full non-zero `u64` range without using SQLite INTEGER as the identifier. Exhaustion must return an explicit error; wraparound is forbidden.
- Add deterministic encode/decode round-trip tests, including `NonZeroU64::MAX`, minimum/maximum `i128`, scale boundaries, and malformed BLOB rejection.

### 2.3 Initial normalized schema

The initial migration may define the following modern entity/association groups, with exact columns, keys, constraints and indexes documented in `sqlite-schema.md`:

- `recipes`, `instruction_steps`, `ingredient_entries`, `ingredient_groups`;
- `ingredient_catalogue_items`, `catalogue_aliases`;
- `preparation_methods`, `ingredient_entry_preparations`;
- `units`, `unit_conversions`, `ingredient_weight_conversions`, `yield_types`;
- `categories`, `recipe_categories`, `authors`, `recipe_authors`;
- `ratings`, `rating_criteria`, `rating_scores`;
- `ingredient_properties`, `ingredient_property_values`;
- `attachments`, `recipe_attachments`;
- `schema_migrations`, `id_sequences`.

Required integrity rules:

- Declare primary keys, foreign keys, `NOT NULL`, `CHECK`, `UNIQUE` constraints and indexes explicitly; index foreign-key lookup columns where useful.
- Recipe-owned children and association rows may cascade only with their owning recipe aggregate. Shared catalogue/reference records must use restrictive deletion semantics; deleting or unlinking a recipe must not delete shared catalogue data or attachment content.
- Recipe ingredient/group membership must use a composite relationship that proves the group belongs to the same recipe.
- Ordered child collections use explicit zero-based positions with per-parent uniqueness; gaps remain valid. Ordering must not be inferred from row order.
- Category hierarchy cycles must be rejected on both insert and update, including multi-row insert statements. Referenced unit dimensions, property measurement semantics and yield-unit policies must not be changed in a way that invalidates existing records. Cross-aggregate or semantic compatibility rules not expressible as a foreign key must be validated by persistence/application code and covered by tests.
- `SubstituteLink` and any historical `substitute_for` mapping are explicitly excluded until a separate owner-approved G2 addendum selects the endpoint types and cycle rules.
- The schema must not contain historical table names or silently reproduce historical relationships merely because they existed upstream.

### 2.4 Transactional migration runner

- Embed immutable SQL migration sources in the persistence crate. Each migration has a stable ID, source version, target version and SHA-256 checksum over the exact source bytes.
- Maintain a migration ledger and `PRAGMA user_version`; the ledger record, resulting schema fingerprint and version update must commit in the same SQLite transaction as the schema change.
- Verify the exact ledger table definition and immutable `UPDATE`/`DELETE` triggers. Preflight the current `user_version`, contiguous ledger chain, known migration IDs, exact source checksums and latest `sqlite_schema` fingerprint. Reject corrupt, newer, unknown, missing, out-of-order, changed-source or out-of-band schema state without applying changes.
- Apply each migration under `BEGIN IMMEDIATE`; on any SQL, ledger or version-update error, roll back the entire migration. Migration SQL must not issue its own transaction boundary or include statements that cannot run within the required transaction.
- After migration, run `PRAGMA integrity_check`, `PRAGMA foreign_key_check` and the documented application/schema invariants. Failure must be reported; it must not be silently ignored.
- KRE-040 introduces only the initial modern schema migration. Tests cover every currently embedded migration from an empty database plus synthetic test-only migration-chain/error cases. No migration from a historical KRecipes database is included.

### 2.5 Immutable external attachments

- Store image/large attachment bytes outside SQLite as immutable SHA-256 content-addressed files. Store digest, byte length, media type and recipe association metadata in SQLite; never store the file's user-supplied name as a filesystem path.
- Derive the storage path only from the verified digest. Stage writes separately, flush and verify the digest before atomically publishing the content-addressed file. If the digest path already exists, verify its content and reuse it; never overwrite different content.
- Commit metadata and recipe associations only after the immutable file has been published. A database failure may leave an unreferenced immutable file; that is an acknowledged recoverable orphan, not permission to delete it.
- Do not automatically delete, prune or garbage-collect attachment files. No attachment cleanup or retention policy is introduced.
- Tests use synthetic byte arrays and temporary directories only.

## 3. Protected files and areas

- `AGENTS.md`, `docs/governance/gate-status.md`, `docs/governance/G2-DECISION-KRE-034.md`, all gate definitions/status records, and all existing ADRs other than no edits (none are in scope).
- Existing evidence records, including `docs/evidence/EVIDENCE-0026-sqlite-storage-and-rusqlite-validation.md`; evidence history is append-only.
- All existing authorization records other than adding this new record; do not alter AUTH-KRE-0022 or prior records.
- `rust-toolchain.toml`, workspace edition/MSRV, existing CXX/CXX-Qt pins, CI workflows, build scripts and platform configuration.
- `crates/domain/**`, `crates/application/**`, `crates/qt-bridge/**`, `src/**`, UI code and public application interfaces.
- Legacy source trees, historical assets, upstream material, import/export adapters and historical database code.
- Real user recipe databases, personal recipe data, credentials, production files and external services.
- Git branches, tags, commits, pull requests, repository settings, issue state (including issue `#32`), merge and release state.

## 4. Execution record and permitted actions

Before exercising this authorization:

- [x] The Human Project Owner explicitly granted `AUTH-KRE-0023` exactly as proposed on `2026-12-15`.
- [x] Read-only GitHub inspection confirmed `main` at the exact baseline SHA in section 1 before patch preparation.
- [ ] Cargo registry metadata resolution, exact lockfile generation and complete transitive license review remain pending: `cargo`, `rustc` and `rustfmt` were not available in the patch-generation environment. No crate archives were downloaded and no compilation was attempted.
- [ ] The user's integrated working copy could not be inspected locally; no local `git status` or pre-existing-change inventory is claimed. The patch is prepared against the recorded repository baseline and the already-integrated AUTH-KRE-0023 proposal.
- [x] SQL validation fixtures used generated synthetic records and temporary/in-memory SQLite databases only.

Tools requested:

- Local shell/container and Git for read-only inspection, scoped file edits, test execution and local `.diff` generation.
- The repository-pinned Rust/Cargo toolchain, when available. It was not available here (`cargo`, `rustc` and `rustfmt` not found); no toolchain was installed.
- Cargo network access was not used. No registry metadata was resolved, no crate archive was downloaded and no external service was contacted.
- Python 3 standard library may be used for deterministic local patch/checksum helpers.
- Read-only GitHub repository inspection only.

Commands specified by the authorization; availability and execution status for this patch delivery:

```sh
# NOT RUN: cargo and the local repository worktree were unavailable.
git status --short
cargo metadata --format-version 1
cargo tree -e normal,build --locked
# Review the complete resolved lockfile/license closure before fetching archives.
cargo fetch --locked
cargo fmt --all -- --check
cargo check -p krecipes_persistence --all-targets --locked
cargo test -p krecipes_persistence --locked
cargo clippy -p krecipes_persistence --all-targets --locked -- -D warnings
cargo test --workspace --locked
git diff --check
git diff --no-ext-diff
```

Observed checks: Python SQLite `3.46.1` executed the complete initial-schema DDL and SQL-level integrity/constraint scenarios; static path, dependency-pin and allowlist checks were performed on the generated patch. This is not a Rust or rusqlite test. `Cargo.lock` was deliberately left unchanged because Cargo was unavailable; the approved dependency closure and all transitive package licenses remain to be resolved/reviewed before any archive download or compilation. The patch uses synthetic values only. No real user database or recipe data was accessed.

## 5. Acceptance criteria

- [ ] Rust integration test: fresh temporary database migrates from version 0 to the latest embedded schema. Test source is present; Cargo execution is `NOT RUN`.
- [x] Embedded migration path and test-only chain/error scenarios are represented in code; runtime execution remains `NOT RUN`.
- [x] An injected mid-migration failure rollback test is present; runtime execution remains `NOT RUN`.
- [x] Corrupt-ledger, exact-ledger-definition, checksum, unknown/untracked schema, schema-fingerprint drift, gap, empty-chain and newer-schema test cases are present; runtime execution remains `NOT RUN`.
- [x] Connection setup and verification plus invalid-reference tests are implemented; Rust execution remains `NOT RUN`.
- [x] The SQL was exercised with Python SQLite `3.46.1`; WAL/FULL Rust connection behavior remains `NOT RUN`.
- [x] DDL constraints and corresponding Rust integration-test sources are present; Rust tests remain `NOT RUN`.
- [x] Full-range codecs and boundary tests are implemented in source; the DDL contains no `REAL`/`NUMERIC` domain columns. Rust execution remains `NOT RUN`.
- [x] Content-addressed streaming store and synthetic integration-test source are present; Rust execution remains `NOT RUN`.
- [x] Schema and migration documentation files are delivered.
- [x] No historical schema/table assumptions or `SubstituteLink` endpoint semantics are introduced.
- [ ] Cargo formatting, check, persistence tests, clippy and workspace tests: `NOT RUN` because Rust/Cargo tooling is unavailable.
- [x] The generated patch path allowlist was statically checked; `git diff --check` against the user's integrated working tree is `NOT RUN` because that worktree is not accessible here.

## 6. Explicit exclusions

This consumed one-time authorization did not permit and did not perform:

- any path or action outside the exact scope above;
- changes to `AGENTS.md`, gate status, G2 decisions, ADR text or prior evidence records;
- implementation of KRE-039 domain entities or domain-to-row repository mappings; the current domain crate remains outside this task;
- any `SubstituteLink` table/type/endpoint mapping before its separate G2 addendum;
- CRUD repositories, application use cases, UI/Qt/CXX-Qt changes or application wiring;
- historical SQLite/MySQL/PostgreSQL schema cloning, schema detection, legacy data import, conversion, production migration or access to real user data;
- SQLCipher, encryption, external database services, network filesystem support or any new storage backend;
- backup/restore workflows, backup generations, restore staging or retention/pruning (reserved for a separately authorized task such as KRE-042); the rusqlite `backup` feature is enabled only as a dependency capability;
- automatic attachment orphan deletion, cleanup or garbage collection;
- new direct dependencies beyond the two exact pins in section 1, or any unrelated lockfile/toolchain/CI change;
- branch creation, commit creation, push, GitHub write API, PR creation, issue reopen/close/edit, merge, package publication, tag or release.

G4 remains `NOT GRANTED` and is not requested here.

## 7. Required execution report

Report the exact base commit; every changed path and its purpose; the selected dependency versions and complete license-review outcome; the schema table/key/index and deletion policies; ID/Decimal encoding; migration preflight/rollback behavior; connection pragma verification; attachment lifecycle; all commands actually run and their outputs; checks not run and why; `Cargo.lock` changes; `git diff --check` result; and all unresolved limitations. State explicitly that issue `#32` was not modified and no G4 action occurred.

## 8. Delivery and validation report

- Exact repository baseline inspected: `main` at `498f8736814066e1492313ff7ea26394eb448e696ee3330f138e690101d6d761`.
- Files delivered in the implementation patch: root `Cargo.toml`; new `crates/persistence/**` manifest, Rust modules, migration SQL and integration-test sources; `docs/architecture/modern-data-model.md`; new schema/migration documentation; this authorization record; the task-authorization register; and EVIDENCE-0027. `Cargo.lock` was not changed.
- SQL DDL was executed and checked using Python SQLite `3.46.1`; `integrity_check` returned `ok` and `foreign_key_check` returned no violations. Synthetic checks exercised cross-dimension conversion rejection, required yield units, property-value dimension/basis rejection and referenced-unit dimension stability.
- Python SQLite checks do not prove behavior of rusqlite or bundled SQLite `3.55.0`.
- `cargo metadata`, `cargo tree`, `cargo fetch`, `cargo fmt`, `cargo check`, persistence tests, clippy and workspace tests were not run because `cargo`, `rustc` and `rustfmt` were absent. No toolchain or crate archive was installed/downloaded.
- No local Git worktree was available; `git status`, `git diff --check` and applying the patch to the user's integrated working copy were not run. The downloadable diff is prepared as the incremental implementation patch to apply after the previously integrated AUTH-KRE-0023 diff.
- The full resolved dependency graph and licenses remain unreviewed; no full Cargo.lock closure is claimed. Regenerate and review the exact lockfile in the approved toolchain environment before fetching crates or compiling.
- GitHub issue `#32` remains closed and unchanged. No GitHub writes, branch creation, commit, push, PR, merge, package publication, tag or release occurred. G4 remains `NOT GRANTED`.

## 9. Recorded human approval and grant

- **Approver:** Human Project Owner recorded in EVIDENCE-0016.
- **Approval:** The Human Project Owner's explicit response on `2026-12-15`: `Я подтверждаю и разрешаю приступить к разработке.` This grant confirms that implementation is requested while issue `#32` remains closed; this authorization did not reopen or edit it.
- **Approval reference:** Project conversation dated `2026-12-15`; no GitHub approval comment was created.
- **Grant status:** `GRANTED — ONE-TIME G3 SCOPE; CONSUMED BY LOCAL PATCH DELIVERY`.
- **Delivery status:** `PARTIAL IMPLEMENTATION PATCH DELIVERED; Cargo.lock regeneration, full transitive license review, Rust compilation, Rust integration tests, clippy and workspace tests remain pending`.
- **Revocation method:** The Human Project Owner may record revocation; no further implementation action is taken under this consumed one-time grant.
