# AUTH-KRE-0024 — KRE-041 Repositories, Unit of Work and Measurement Conversion

- **Authorization ID:** `AUTH-KRE-0024`
- **State:** `GRANTED — ONE-TIME G3 — CONSUMED BY DELIVERY OF THE SCOPED IMPLEMENTATION PATCH; RUST VALIDATION PENDING`
- **Issue / task:** `KRE-041` — Implement repositories, transaction boundaries and measurement conversion (`#33`; observed `OPEN` on `2026-12-15`)
- **Authorizing human:** Human Project Owner identified in `docs/governance/intake.md`
- **Date granted:** `2026-12-15`
- **Approval reference:** The Human Project Owner's explicit message in the project conversation dated `2026-12-15`: approval of A1 (transaction-scoped repositories), B1 (revision-based optimistic concurrency), C1 (explicit conversion rules), approval of the remaining KRE-041 recommendations, and direction to issue the KRE-041 G3 authorization.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / exact baseline:** `main` at commit `590e4c4f8c77c7f1e6e74d90cf8fd3d876b447dc3fc3b219e5fbe33d87e83c95`; root tree `1d6a49dad4443492e7ee5fa98a3115d3b466d3927cc393b4676fd52f506b44da`.
- **Baseline observation:** The commit and root tree were inspected read-only through the repository API. Apply only to this exact baseline; re-inspect and review authorization before applying to a different commit.
- **Change category:** `MODERNIZATION`
- **Risk level:** `HIGH` — persistence boundaries, multi-entity transactions, concurrency control and exact measurement calculations.
- **AI capability authorized:** `L3 — Implementer`, limited strictly to this record.
- **Expiry / consumption:** This one-time authorization is consumed by delivery of the scoped implementation `.diff` and execution report. It expires if the baseline changes materially, the scope/files/dependencies change, or the Human Project Owner revokes it. Any expansion requires a new explicit G3 authorization.

## 1. Approved decisions and architecture constraints

The Human Project Owner approved the following target decisions for this task:

1. **Repository / Unit of Work:** A1 — transaction-scoped `RecipeRepository` and `CatalogueRepository` interfaces are available only inside one Unit of Work transaction. One transaction owns the shared SQLite connection and commits or rolls back the complete operation.
2. **Optimistic concurrency:** B1 — use monotonically increasing integer revisions on mutable recipe, ingredient-catalogue item and unit aggregate roots. Updates and deletes must include the caller's expected revision. A stale revision returns an explicit conflict; timestamps are not concurrency tokens.
3. **Unit conversion:** C1 — use explicit conversion definitions and exact mathematical inverses where the affine transform is invertible. No conversion is inferred from names, symbols, magnitude or arbitrary graph paths. When only the opposite directional rule is stored, the service may derive its exact inverse; if both directions are stored, they must agree exactly.
4. **Ingredient-specific weight conversion:** keep it separate from generic unit conversion. A rule is keyed by ingredient, source unit, target unit and optional preparation method. Its positive rational factor may be inverted exactly for the reverse request; when both directions are stored, their factors must be exact reciprocals. Preparation context must match exactly.
5. **Numeric semantics:** follow accepted ADR-0006 exactly: `i128` coefficient, decimal scale `0..=18`, exact rational factors/offsets, checked arithmetic, no `f32`/`f64`, and no implicit rounding.
+6. **Persistence semantics:** follow ADR-0002 and the existing KRE-040 SQLite migration/connection policy: prepared statements, bound SQL values, foreign keys enabled, WAL, `synchronous=FULL`, immutable append-only migrations, and transaction-safe schema changes.
7. **Domain boundary:** follow accepted ADR-0005. Domain/application APIs must not expose SQL rows, SQL text, SQLite handles or persistence DTOs as domain entities.

No new G1, G2, G3 or G4 decision is implied by implementation. The selected choices are task-scoped implementation directions and do not amend ADRs or gate definitions.

### KRE-041 approved-input extension

The owner-approved KRE-041 inputs are recorded in `docs/provenance/approved-input-ledger.md` under the task-specific extension dated `2026-12-15`. That extension pins the accepted ADRs, aggregate G2 decision, KRE-040 schema/migration documentation, and the exact Modern domain/persistence source blobs used for this task. The extension supersedes earlier KRE-036-only permitted-use wording only for the listed inputs and only within this KRE-041 authorization. It does not permit any legacy source, upstream fixture, artwork, historical database or real user data.

## 2. Authorized implementation scope

Implement the KRE-041 deliverables only:

- repository contracts for recipe aggregate access and catalogue lookup/maintenance needed by recipe persistence and conversion, including unit insert/update;
- typed query specifications and deterministic SQL query composition;
- transaction-scoped SQLite repository adapters;
- a Unit of Work boundary that commits all repository writes atomically and rolls back the complete transaction on failure;
- revision-based optimistic concurrency for mutable recipe, ingredient-catalogue item and unit aggregate roots;
- explicit generic unit conversion and ingredient-specific weight conversion services;
- migration(s) strictly required for revision columns and approved relationship persistence, without modifying an existing applied migration;
- unit and SQLite integration tests using synthetic data only;
- architecture/development documentation for repository, transaction, conversion and migration behavior.

The implementation must preserve all existing KRE-039 domain invariants and KRE-040 storage invariants. A repository-loaded aggregate must pass domain validation before it is returned to application code. A SQL failure or domain validation failure during a Unit of Work must leave no partial database changes.

## 3. Exact authorized file scope

Only the following paths may be created or modified:

### Application contracts

- `crates/application/Cargo.toml`
- `crates/application/src/lib.rs`
- `crates/application/src/repositories.rs` (new)
- `crates/application/src/unit_of_work.rs` (new)

### Domain conversion services

- `crates/domain/src/lib.rs`
- `crates/domain/src/conversions.rs` (new)
- `crates/domain/tests/conversion_services.rs` (new)

### SQLite adapters and migration

- `Cargo.lock` — only the internal workspace dependency edges required by this task; no external dependency version or feature changes.
- `crates/persistence/Cargo.toml`
- `crates/persistence/src/lib.rs`
- `crates/persistence/src/migration.rs`
- `crates/persistence/src/schema.rs`
- `crates/persistence/src/repositories.rs` (new)
- `crates/persistence/src/unit_of_work.rs` (new)
- `crates/persistence/migrations/0002_repository_revisions_and_substitutions.sql` (new; append-only)
- `crates/persistence/tests/repositories.rs` (new)
- `crates/persistence/tests/unit_of_work.rs` (new)
- `crates/persistence/tests/optimistic_concurrency.rs` (new)

### Documentation and authorization record

- `docs/architecture/sqlite-schema.md`
- `docs/development/sqlite-migrations.md`
- `docs/development/repositories-and-conversions.md` (new)
- `docs/provenance/approved-input-ledger.md` — append the exact KRE-041 task-specific input extension; preserve all historical entries unchanged
- `docs/governance/task-authorizations/README.md`
- `docs/governance/task-authorizations/AUTH-KRE-0024-KRE-041-repositories-uow-and-conversions.md` (new)

No other path is authorized. In particular, do not modify `AGENTS.md`, gate-status records, existing ADRs, prior authorization records, legacy source trees, UI/Qt bridge files, CI/build configuration, or unrelated dependencies.

## 4. Permitted tools, commands and network

Permitted tools:

- read-only GitHub repository inspection for the exact baseline and the paths listed above;
- local text editor / patch-generation tools;
- Git for local status, diff generation and patch validation only;
- the repository-pinned Rust toolchain, Cargo, rustfmt and Clippy for the exact commands below;
- Python standard-library SQLite for isolated DDL checks where useful;
- temporary directories and synthetic test databases.

Permitted commands (run from the authorized repository worktree):

```sh
git status --short --branch
git rev-parse HEAD
cargo metadata --locked --offline --format-version 1
cargo fmt --all -- --check
cargo test -p krecipes_domain --locked --offline
cargo test -p krecipes_application --locked --offline
cargo test -p krecipes_persistence --locked --offline
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
git diff --check
```

Cargo is offline and locked: do not fetch dependencies or contact registries. If the approved toolchain or cached dependency set is unavailable, record the affected checks as `NOT RUN`; do not install or substitute toolchains/dependencies under this authorization. Record exact command output and toolchain versions.

No GitHub write operation or external network operation is authorized.

## 5. Required tests and acceptance criteria

The scoped implementation must add or extend tests for all of the following:

1. Recipe and ingredient-catalogue repository round trips preserve IDs, order positions, quantity modes, decimal coefficients/scales, group membership, preparation assignments, alternatives and aliases supported by the selected API.
2. Query composition supports the approved typed filters and sorting. User-supplied values, including hostile SQL-looking strings, remain bound parameters; SQL identifiers/order fragments are selected only from closed enums.
3. Unit of Work commits a multi-repository write atomically. An injected application or persistence error rolls back every write in the transaction.
4. Optimistic concurrency accepts the current revision, increments it exactly once, rejects stale updates/deletes with a typed conflict, and does not change data after a conflict.
5. Revision migration upgrades a synthetic version-1 database to the latest schema, preserves existing records with initial revision values, and rolls back atomically on failure. Existing migration source/checksum history remains unchanged.
6. Generic unit conversion covers exact linear and affine conversions, wrong endpoints, incompatible dimensions, missing rules, overflow, finite decimal results and repeating-decimal rejection.
7. Ingredient-weight conversion covers ingredient/source/target/preparation matching, exact reciprocal conversion, inconsistent directional definitions, missing rules, missing ingredient/preparation references, incompatible unit roles and exact rational arithmetic.
8. No conversion is guessed and no value is silently rounded. Missing conversions produce explicit typed outcomes.
9. Unit aggregate insertion and revision-checked updates are tested, including stale revisions; recipe and catalogue tests cover stale update/delete conflicts and revision exhaustion.
10. All test fixtures use independently authored synthetic values. No real recipe data or historical user database is opened.
11. The full workspace formatting, tests and Clippy checks pass, or each unavailable check is explicitly reported as `NOT RUN` with the reason.

## 6. Explicit exclusions

This authorization does not permit:

- any change to the legacy KRecipes source tree or KDE Invent source;
- importing, mirroring, translating, porting or redistributing upstream source, assets, tests or sample data;
- access to real user recipe databases, private backups, credentials or personal data;
- production database migration or migration of historical KRecipes schemas;
- backup/restore implementation (KRE-042), catalogue editor/UI/merge workflows (KRE-044), recipe UI workflows (KRE-043), nutrition calculations or other neighboring issues;
- Qt/C++/UI changes, new public UI behavior or changes to the accepted stack;
- external dependencies, dependency version/feature changes, package installation, Cargo registry access or other network access;
- modification of `AGENTS.md`, gate definitions, G1/G2/G4 records, accepted ADRs or prior task authorizations;
- changes to GitHub issue state, comments, labels, milestones, branch protections or repository settings;
- branch creation, commits, pushes, pull requests, merge, tags, packages or release;
- any G4 activity or any claim that a patch is merged, released or production validated.

## 7. Required execution report and revocation

The implementation report must identify changed paths, migration IDs, repository methods, transaction semantics, revision conflict behavior, conversion error behavior, all commands actually run, test results, checks not run, unresolved risks and confirmation that exclusions were respected.

The Human Project Owner may revoke this one-time authorization by an explicit recorded instruction before patch delivery. Any material baseline, file-scope, dependency, command, test or exclusion change stops the affected work and requires a new authorization.

## 8. Gate effect

- G1: unchanged — `ACCEPTED WITH LIMITATIONS`.
- G2: unchanged — aggregate `ACCEPTED WITH CONDITIONS`; ADR-0005 and ADR-0006 remain accepted as recorded.
- G3: `GRANTED — ONE-TIME — KRE-041 ONLY`, under this exact record.
- G4: unchanged — `NOT GRANTED`.

This authorization does not authorize merge, release, legacy source import, or work on another issue. The KRE-041 GitHub issue remains unchanged and open unless separately reviewed under the applicable project process.

## 9. Delivery and validation report

- The scoped implementation patch has been prepared as an English unified `.diff` against the exact baseline above. It includes the application repository contracts, SQLite adapters, append-only migration `0002_repository_revisions_and_substitutions`, Unit of Work, conversion services, synthetic tests and documentation updates listed in section 3.
- The approved-input ledger is extended with exact baseline blob IDs for each KRE-041 ADR, G2 decision, schema/migration reference and Modern source input. The prior KRE-036 ledger records are preserved unchanged.
- `git apply --stat` successfully parsed the combined authorization and implementation patch. This is a patch-format check only; it is not proof that the patch applies cleanly to a local checkout.
- A Python standard-library SQLite smoke check passed against an independently created synthetic version-1 schema using SQLite `3.46.1`. It exercised the version-2 DDL, initial revision values, one-step revision enforcement, substitution relationship constraints, primary-alternative rejection, ingredient-weight dimension enforcement and `PRAGMA foreign_key_check`.
- `cargo metadata`, `cargo fmt`, all Rust unit/integration tests, workspace tests, Clippy and `git diff --check` are `NOT RUN`: `cargo`, `rustc`, `rustfmt`, and the local repository archive/worktree were unavailable in the patch-generation environment. The Python DDL smoke check does not validate rusqlite integration or the bundled SQLite `3.55.0` runtime.
- No GitHub writes, issue changes, branch operations, commits, pushes, pull requests, merges, tags or releases were performed. Issues `#31` and `#32` were already closed; issue `#33` remains open.

The patch is delivered for application and validation in the authorized worktree. A failed Rust check must be corrected within this scope or reported for a new owner decision where it requires scope expansion.
