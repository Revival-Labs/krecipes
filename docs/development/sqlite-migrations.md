# SQLite Migration and Persistence Development Guide

- **Status:** `KRE-040 IMPLEMENTATION PATCH DELIVERED; CARGO LOCKFILE AND RUST VALIDATION PENDING`
- **Current schema version:** `2` (KRE-041 patch; validation pending)
- **Owner decision:** [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md)
- **Physical schema:** [sqlite-schema.md](../architecture/sqlite-schema.md)

## 1. First open and migration sequence

A caller opens the database with `krecipes_persistence::open_database(path)`. The path must be a writable local file on a supported local filesystem; its parent directory must already exist. The helper configures and verifies foreign keys, WAL and `synchronous=FULL` on that connection. It does not migrate automatically.

The caller then invokes `migrate_to_latest(&mut connection)`. Migration preflight and execution follow this order:

1. Verify the per-connection foreign-key, WAL and FULL synchronous policy.
2. Validate that the compiled migration slice is non-empty, IDs are unique, SQL sources are non-empty, and the complete sequence starts at version `0` with contiguous one-step transitions.
3. Read `PRAGMA user_version`. Reject negative/corrupt values or a version greater than the highest compiled migration.
4. Find the `schema_migrations` ledger. If absent, create it only when the database has no user schema tables and `user_version=0`. A database containing tables but no ledger is not assumed to be fresh.
5. Verify the exact ledger table definition and the exact `UPDATE`/`DELETE` rejection triggers. If a ledger is malformed, reject it. If an empty ledger accompanies any unrelated schema object at version `0`, reject it; an untracked view/index/trigger is not a fresh database.
6. Compare every applied ledger row to the corresponding compiled migration ID, from/to versions and SHA-256 checksum of the exact source bytes. Also compare the latest ledger schema fingerprint with a deterministic SHA-256 fingerprint of the current `sqlite_schema` catalog. Reject gaps, unknown entries, mismatched versions, changed migration bytes or out-of-band schema drift before executing another migration.
7. For each unapplied migration, start `BEGIN IMMEDIATE`, execute its embedded SQL, fingerprint the resulting schema catalog, insert its ledger row with both source checksum and schema fingerprint, and set `PRAGMA user_version` in the same transaction. Run `integrity_check` and `foreign_key_check`, then commit. Any SQL or check failure rolls back the migration DDL, ledger insert and version update together.
8. Re-verify the complete ledger chain, latest schema fingerprint, connection policy and database integrity after the full chain.

The empty ledger table and its two immutability triggers are bootstrapped in a small transaction before the first schema migration. If the first migration fails, an empty ledger remains, but no migration row, application table, schema fingerprint or schema version increment is committed. A subsequent open can safely retry from version `0`.

## 2. Adding a migration

A migration is an immutable source file under `crates/persistence/migrations/` with a monotonically increasing number and descriptive name, for example `0002_add_recipe_visibility.sql`.

For each new migration:

- Add a `Migration` entry to the compiled list in `src/migration.rs`, with a stable unique ID and the exact `from_version -> to_version` step.
- Keep the SQL source embedded with `include_str!`; the runner hashes the exact source bytes using SHA-256.
- Never edit a migration after it has shipped or been applied to a user database. Add a new forward migration instead.
- Avoid external filesystem/network work inside a schema migration. SQLite DDL and data transformations in the migration must be transaction-safe.
- If a future SQLite operation cannot run transactionally, it requires a separately designed recoverable protocol and explicit owner approval; do not silently weaken atomicity.
- Add synthetic tests for fresh installation, upgrade from every supported prior version, rollback, migration checksum changes and corruption/newer-version rejection.
- Update `SCHEMA_VERSION`, schema documentation and this guide consistently.

The runner treats migration IDs, order and checksums as an append-only history. Do not remove an old migration from the compiled chain after users may have applied it.

## 3. Database invariants to preserve

- Do not use SQLite `REAL`/`NUMERIC` for domain quantities or conversion ratios. IDs are unsigned 8-byte BLOBs, Decimal coefficients and rational values are 16-byte BLOBs, and decimal scale is `0..=18`.
- Never cast the full `NonZeroU64` ID or `i128` coefficient through a signed SQLite integer.
- Maintain foreign-key enforcement on every connection and fail closed if the effective pragma differs.
- Writable connections must remain in WAL mode with `synchronous=FULL`; local filesystem operation is a deployment precondition.
- Use prepared statements and explicit transactions for multi-row persistence operations.
- Preserve aggregate ownership: cascade only recipe-owned rows; restrict shared catalogue, unit, author, criterion, property and attachment references.
- Preserve ordered positions as `u32`, unique per parent. Gaps are valid.
- Keep category cycles and cross-dimension generic unit conversions prohibited. Do not add a substitute link while its endpoint decision remains open in ADR-0005.
- Keep the migration ledger immutable. Any schema state not represented by the expected contiguous migration history must fail closed.

## 4. Attachment write protocol

Large payloads are streamed through `AttachmentStore::put_reader`; callers should not buffer large files into one byte vector. The store writes and hashes a staging file, flushes it, derives the final path from the verified SHA-256 digest, and publishes it without replacing existing content. `register_for_recipe` verifies the published object then writes attachment metadata and a recipe association in one SQLite transaction.

A failure after file publication but before metadata commit can leave an orphan payload. That is deliberate and safer than deleting potentially shared data. KRE-040 does not provide delete, garbage collection, backup-set coordination or restore. Never infer that a missing database reference authorizes deletion of an attachment file.

## 5. Synthetic test strategy

All tests create private temporary directories and temporary database files. Fixtures use generated IDs and synthetic recipe/catalogue values only.

The current suite is organized as:

- `fresh_install.rs`: version 0 to latest, expected tables and integrity checks; ID sequence allocation including exhaustion.
- `migration_paths.rs`: incremental supported chain and repeat invocation.
- `rollback.rs`: injected SQL failure rolls back schema DDL, ledger row and version.
- `migration_integrity.rs`: checksum tampering, immutable/shape-checked ledger, newer schema, gaps, untracked schema, schema-fingerprint drift, empty chain and empty-ledger corruption.
- `foreign_keys.rs`: per-connection settings, invalid references, composite same-recipe grouping, aggregate cascade/shared restrict, category cycles, dimension compatibility, yield-unit rules and unit-dimension stability.
- `attachment_store.rs`: digest naming, duplicate reuse, streaming, metadata/link transaction, tamper detection and unsupported media types.

No test opens a real KRecipes database or uses a historical fixture.

## 6. Toolchain and dependency validation gate

The direct pins in `crates/persistence/Cargo.toml` are `rusqlite = 0.44.0` (`bundled`, `backup`) and `sha2 = 0.11.3`. The persistence crate declares Rust `1.89`; the project-selected toolchain is Rust `1.100.1`. The root `Cargo.lock` has not been regenerated in this patch because Cargo/Rust tooling was unavailable in the patch-generation environment.

Before fetching crate archives or compiling, run Cargo metadata resolution in the approved environment, inspect the exact `Cargo.lock` diff and complete normal/build dependency closure, and review the declared licenses of rusqlite, sha2, bundled SQLite and every transitive package. Do not proceed to `cargo fetch` if a package license is missing, unresolved or unacceptable. Do not change versions or use unrelated lockfile refreshes to make resolution succeed.

After the resolved graph and licenses have been reviewed, run:

```sh
cargo fetch --locked
cargo fmt --all -- --check
cargo check -p krecipes_persistence --all-targets --locked
cargo test -p krecipes_persistence --locked
cargo clippy -p krecipes_persistence --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The patch-generation environment did not contain `cargo`, `rustc` or `rustfmt`. Those commands were therefore `NOT RUN`; SQLite DDL checks using Python's SQLite `3.46.1` are not a substitute for Rust compilation, rusqlite integration tests or validation against bundled SQLite `3.55.0`.

## 7. Explicit non-goals

This migration framework is not a historical-data importer, production migration tool, schema detector, backup/restore implementation, SQLCipher integration, network database adapter or repository CRUD layer. Do not alter the legacy source tree, inspect real user data, change issue state, push, create a PR, merge or release as part of KRE-040.

## 8. KRE-041 migration 0002 — revisions and substitution relationships

KRE-041 appends `0002_repository_revisions_and_substitutions.sql`; migration `0001_initial_schema.sql` remains byte-for-byte immutable. The new migration:

1. Adds positive `revision` columns to recipes, ingredient catalogue items and units. Existing rows start at revision `1`.
2. Adds revision-advance triggers requiring each root update to change the revision by exactly one. Repository updates include `WHERE id = ? AND revision = ?`; a zero-row result is surfaced as a typed optimistic-concurrency conflict.
3. Adds the distinct `catalogue_substitutions` and `recipe_ingredient_alternatives` tables accepted in ADR-0005. The migration does not map historical `substitute_for` data into either relation.
4. Adds triggers that enforce the accepted source/target dimension rules for ingredient-specific weight conversions and prevent a recipe alternative from duplicating its primary catalogue item.

The migration is applied by the existing `BEGIN IMMEDIATE` migration runner. Schema DDL, ledger checksum/fingerprint, and `PRAGMA user_version` are committed atomically. If the migration fails, none of its tables, triggers, ledger entry or schema-version update is committed. A version-1 database is upgraded to version 2 without rewriting existing recipe, catalogue, unit, quantity or conversion rows.

Revision values use SQLite's positive signed 64-bit INTEGER range, not the domain's `NonZeroU64` identity encoding. Revisions never wrap; an exhausted revision is rejected by SQLite and reported as a persistence failure. The Unit of Work's `BEGIN IMMEDIATE` transaction serializes writes through the same connection, while the expected revision protects against stale values loaded by earlier transactions.

The version-2 Rust migration and repository integration tests are included in KRE-041, but were not executed in the patch-generation environment. A separate Python standard-library SQLite 3.46.1 smoke check passed against a minimal synthetic version-1 table set; it exercised the version-2 DDL and selected constraints, but does not validate the full version-1 schema, rusqlite adapter or bundled SQLite 3.55.0. Record Rust formatting, tests, Clippy and workspace checks as `NOT RUN` until performed in the authorized offline toolchain environment.
