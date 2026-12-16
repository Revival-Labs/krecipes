# AUTH-KRE-0027 — KRE-044 Catalogue Maintenance and Category Hierarchy

- **Authorization ID:** `AUTH-KRE-0027`
- **State:** `GRANTED — ONE-TIME — NOT YET CONSUMED`
- **Issue / task:** `KRE-044` — Implement catalogue maintenance and category hierarchy ([#36](https://github.com/Revival-Labs/krecipes/issues/36))
- **Authorizing human:** Nikolay Iankovich, Human Project Owner
- **Date granted:** `2026-12-15`
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / exact baseline:** `main` at `b31b2de4d1e1a4cb4918bd887f359a1111ef3a1c6d031b47b5f5132a09d5e66a`
- **Accepted ADRs:** `ADR-0001`, `ADR-0002`, `ADR-0005`, `ADR-0006`
- **Change category:** `MODERNIZATION` and `DOCUMENTATION`
- **Risk level:** `HIGH` — catalogue identity, referential integrity, schema evolution and destructive operations
- **AI capability granted:** `L3 — Implementer`, limited strictly to this record
- **Expiry / consumption:** One-time. It is consumed by delivery of the scoped KRE-044 implementation patch. It expires if the baseline changes materially, an unlisted path or dependency is required, the accepted domain semantics must change, or the Human Project Owner revokes it.

## 1. Authorized objective

Implement the shared catalogue maintenance layer and its desktop editors for the independently authored Modern application. Catalogue changes must preserve existing recipe relationships or return an actionable conflict requiring explicit resolution. All implementation and tests use synthetic data only.

This authorization is the prerequisite selected by the Human Project Owner under the agreed KRE-043 execution order: complete KRE-044 first, then separately authorize and implement KRE-043. It does not authorize KRE-043 implementation.

## 2. Scope and semantic boundaries

### In scope

- CRUD and deterministic name/alias validation for ingredient catalogue items and aliases.
- CRUD for measurement units, including explicit unit aliases. Existing physical dimensions and conversion rules must not be changed implicitly.
- CRUD for preparation methods.
- CRUD for hierarchical categories, including parent validation and cycle rejection.
- CRUD for recipe-credit authors.
- CRUD for yield types, including unit-required semantics.
- CRUD for ingredient-property definitions using the accepted semantic kind, measurement dimension and measurement-basis meanings in ADR-0005/ADR-0006.
- Reference/dependency previews for delete and merge operations.
- Transactional merges for relationships whose mapping is unambiguous. Ambiguous duplicate values, incompatible conversion rules, unit-dimension changes, or yield incompatibilities must return typed conflicts and leave all records unchanged.
- Revision-aware writes for mutable catalogue roots, append-only schema migration where required, and referential-integrity enforcement.
- Accessible Qt Widgets catalogue editors, keyboard-operable CRUD flows, validation messages and synthetic UI smoke coverage.
- Application-facing use cases and repository contracts; SQL remains confined to the persistence adapter.
- Documentation for catalogue semantics, delete/merge policy, unit aliases, validation, migration and tests.

### Accepted domain-model constraint — ingredient groups

`IngredientGroup` is owned by a `Recipe` aggregate under accepted ADR-0005. This task must **not** create a global/shared ingredient-group catalogue or introduce group ownership independent of a recipe. Group create/edit/delete belongs to the recipe editor and the KRE-043 implementation. This is a scope clarification from the accepted G2 domain model, not a new architecture decision.

### Exact authorized file scope

Domain and application:

- `crates/domain/src/catalogue.rs`
- `crates/domain/src/measurement.rs`
- `crates/domain/src/properties.rs`
- `crates/domain/src/quantity.rs`
- `crates/application/src/lib.rs`
- `crates/application/src/repositories.rs`
- `crates/application/src/unit_of_work.rs`
- `crates/application/src/catalogues.rs` (new)

Persistence and tests:

- `crates/persistence/migrations/0003_catalogue_maintenance.sql` (new, append-only)
- `crates/persistence/src/migration.rs`
- `crates/persistence/src/schema.rs`
- `crates/persistence/src/repositories.rs`
- `crates/persistence/tests/repositories.rs`
- `crates/persistence/tests/migration_paths.rs`
- `crates/persistence/tests/catalogue_maintenance.rs` (new)
- `crates/domain/tests/domain_invariants.rs`

Qt bridge and desktop UI:

- `crates/qt-bridge/Cargo.toml`
- `crates/qt-bridge/src/qt_object.rs`
- `src/qt/navigation/navigation_model.cpp`
- `src/qt/navigation/navigation_model.h`
- `src/qt/main_window/main_window.cpp`
- `src/qt/main_window/main_window.h`
- `src/qt/pages/catalogue_page.cpp` (new)
- `src/qt/pages/catalogue_page.h` (new)
- `CMakeLists.txt`
- `tests/catalogue_page_smoke_test.cpp` (new)

Documentation and authorization records:

- `docs/architecture/sqlite-schema.md`
- `docs/development/catalogue-management.md` (new)
- `docs/governance/task-authorizations/README.md`
- `docs/provenance/approved-input-ledger.md`

No other path is authorized. In particular, do not modify `AGENTS.md`, existing migration SQL, accepted ADRs, legacy source trees, CI workflows, repository settings, or files outside this list.

## 3. Approved inputs and dependency boundary

Use only the exact pinned baseline and owner-approved Modern material already present in the repository: ADR-0001/0002/0005/0006, the aggregate G2 decision and its addenda, the Modern domain model, SQLite schema, KRE-039 domain implementation, KRE-040 migrations, KRE-041 repository/Unit-of-Work implementation, and independently authored Modern tests and documentation.

No new third-party dependency or feature is authorized. `Cargo.lock` must remain unchanged. If a capability cannot be implemented with the existing dependency graph, stop and request a revised authorization. No KDE Invent source, upstream assets/tests, historical fixtures, real user recipe data, private backups, credentials, or external data are approved inputs.

## 4. Permitted tools, commands and tests

Permitted tools:

- Read-only GitHub repository inspection for the exact baseline and approved input paths.
- Local file editing, Git diff/apply parsing, and Python 3 standard library for synthetic SQLite checks and patch validation.
- The repository-pinned Rust/Cargo and Qt/CMake toolchains already present in the approved environment; no installation or substitution.
- Temporary directories and synthetic SQLite databases only.

Network policy: no runtime network, Cargo registry access, dependency downloads, CMake FetchContent, database server or external service. Read-only GitHub inspection is the only permitted remote read.

Permitted validation commands, only in the exact authorized worktree:

```sh
git status --short --branch
git rev-parse HEAD
cargo metadata --format-version 1 --locked --offline
cargo fmt --all -- --check
cargo check -p krecipes_domain --locked --offline
cargo check -p krecipes_application --locked --offline
cargo check -p krecipes_persistence --locked --offline
cargo test -p krecipes_domain --locked --offline
cargo test -p krecipes_application --locked --offline
cargo test -p krecipes_persistence --locked --offline
cargo test --workspace --exclude krecipes_qt_bridge --locked --offline
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked --offline -- -D warnings
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
git diff --check
```

The exact pinned toolchain and offline cache must already exist. Unavailable checks are `NOT RUN`; do not install, substitute, fetch or claim a pass.

## 5. Required synthetic tests and acceptance criteria

1. CRUD round trips preserve typed identities and all accepted catalogue semantics.
2. Case-insensitive duplicate canonical names, symbols and aliases are rejected deterministically; an alias cannot silently shadow another canonical name or alias.
3. Category insert/update rejects missing parents and self/indirect cycles. Reparenting preserves recipe/category associations.
4. Delete previews report dependent recipe links, children and conversion/property references. A referenced entity cannot be deleted without explicit resolution.
5. Merge previews identify duplicate associations and incompatible dependent data before mutation. Failed merges roll back completely; successful merges preserve all unambiguous recipe references.
6. Unit dimension changes are rejected while dependent quantities, properties or conversions exist. Conversion factors are never guessed or silently rewritten.
7. Yield-type changes preserve the unit-required invariant. A merge that would leave a recipe without a required unit is rejected without changing any row.
8. Ingredient-property definitions and values preserve semantic kind, dimension, basis and unknown/not-applicable distinctions; incompatible units are rejected.
9. Optimistic concurrency rejects stale updates and deletes where revisioned roots are used.
10. Application operations are atomic through the Unit of Work. Injected failures leave no partial writes or orphaned records.
11. Qt catalogue editors are keyboard-operable, expose accessible names, and display validation/dependency conflicts without discarding user edits.
12. All test fixtures are synthetic. No real recipe data, historical fixtures or production database is accessed.
13. Formatting, Rust tests, Clippy, Qt build and UI smoke checks pass, or unavailable checks are explicitly reported as `NOT RUN`.

## 6. Explicit exclusions and protected behavior

This authorization does not permit:

- KRE-043 recipe list/detail/editor/lifecycle implementation.
- A global ingredient-group catalogue or changes to the accepted Recipe aggregate ownership model.
- Rating/criterion management, nutrition calculations, recipe search, shopping/menu workflows or ingredient matching.
- Native/external import-export, legacy migration, backup/restore changes, or production data migration.
- Changes to accepted ADRs, G0/G1/G2/G4 decisions, `AGENTS.md`, gate definitions or historical evidence.
- Legacy source import/redistribution, upstream artwork, historical tests/fixtures, or access to real user recipe data.
- New dependencies, lockfile changes, dependency downloads, registry/network access or external service operation.
- Changes to GitHub issue state, comments, labels, milestones, branch protection, branches or repository settings.
- Commits, pushes, pull requests, merge, tags, packages, release, or any G4 activity.

## 7. Required execution report and gate effect

The delivery report must list exact changed paths, baseline SHA, migration ID/checksum behavior, catalogue CRUD/merge/delete semantics, dependency changes (expected: none), commands actually run, test results, tests not run, unresolved risks and confirmation that no real data or external services were used.

- G0: unchanged.
- G1: unchanged — `ACCEPTED WITH LIMITATIONS`.
- G2: unchanged — aggregate `ACCEPTED WITH CONDITIONS`; ADR-0005/0006 semantics remain accepted.
- G3: `GRANTED — ONE-TIME — KRE-044 ONLY` under this record; remains unconsumed until delivery of the scoped implementation patch.
- G4: unchanged — `NOT GRANTED`.

**Approver:** Nikolay Iankovich, Human Project Owner.

**Approval reference:** The Human Project Owner explicitly approved this exact authorization record in the project conversation on `2026-12-15`. This approval grants only the one-time KRE-044 G3 scope documented above. The owner may revoke it before delivery. Any baseline, scope, file, dependency, command, test or exclusion change requires a revised authorization. KRE-043 requires its own separate G3 authorization after KRE-044 is delivered.

> This record is an authorization only because the Human Project Owner explicitly approved this exact record. The existence or state of GitHub issue #36 did not grant G3.
