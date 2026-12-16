# AUTH-KRE-0029 — KRE-045 Recipe Ratings and Rater Workflow

- **Authorization ID:** `AUTH-KRE-0029`
- **State:** `COMPLETED — ONE-TIME AUTHORIZATION CONSUMED BY PATCH DELIVERY; VALIDATION PENDING`
- **Issue / task:** `KRE-045` — Implement recipe ratings, criteria and metadata behavior ([#37](https://github.com/Revival-Labs/krecipes/issues/37))
- **Authorizing human:** Nikolay Iankovich, Human Project Owner
- **Date granted:** `2026-12-15`
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / exact baseline:** `main` at `dcb5083af2082cd9e477e346dcc3f249a0acfcbf7b1a79a12cec203e22d47028`
- **Accepted ADR:** `ADR-0008` (accepted separately at G2 on `2026-12-15`)
- **Change category:** `EVOLUTION`, `MODERNIZATION` and `DOCUMENTATION`
- **Risk level:** `HIGH` — persistent user-generated reviews, schema migration, exact aggregation and destructive rating removal
- **AI capability:** `L3 — Implementer`, limited strictly to this record
- **Expiry / consumption:** One-time. Consumed by delivery of the scoped `.diff` patch. It expires if the baseline changes materially, an unlisted file/dependency is required, the accepted semantics change, or the Human Project Owner revokes it.

## 1. Authorized objective

Implement the accepted account-free five-star rating workflow: domain validation and exact aggregation, transactional add/edit/remove, SQLite schema-v5 persistence, a reusable Qt rating editor dialog, deterministic synthetic tests and supporting documentation.

## 2. Exact authorized files

Domain and application:

- `crates/domain/src/ratings.rs`
- `crates/domain/tests/domain_invariants.rs`
- `crates/application/src/lib.rs`
- `crates/application/src/repositories.rs`
- `crates/application/src/unit_of_work.rs`
- `crates/application/src/ratings.rs` (new)

Persistence and tests:

- `crates/persistence/migrations/0005_rating_workflow.sql` (new, append-only)
- `crates/persistence/src/schema.rs`
- `crates/persistence/src/migration.rs`
- `crates/persistence/src/repositories.rs`
- `crates/persistence/tests/migration_paths.rs`
- `crates/persistence/tests/ratings.rs` (new)

Qt editor and tests:

- `src/qt/pages/rating_editor_dialog.h` (new)
- `src/qt/pages/rating_editor_dialog.cpp` (new)
- `tests/rating_editor_dialog_test.cpp` (new)
- `CMakeLists.txt`

Documentation and governance records:

- `docs/adr/ADR-0008-rating-scale-and-aggregation.md` (new)
- `docs/adr/README.md`
- `docs/architecture/modern-data-model.md`
- `docs/architecture/sqlite-schema.md`
- `docs/development/recipe-ratings.md` (new)
- `docs/governance/gate-status.md`
- `docs/governance/task-authorizations/AUTH-KRE-0029-KRE-045-recipe-ratings.md` (new)
- `docs/governance/task-authorizations/README.md`

No other path is authorized. In particular, do not modify `AGENTS.md`, existing migrations `0001`–`0004`, accepted ADRs, the legacy source tree, `Cargo.lock`, unrelated source files or any user-data artifact.

## 3. Preconditions and exact decisions

- G1 baseline remains accepted with limitations.
- ADR-0008 is accepted at G2 with the Human Project Owner's explicit selection of scale A, aggregation A and UI scope A.
- The exact source baseline is the commit SHA above; do not silently rebase or widen the patch if `main` moves.
- All test data is generated and synthetic.
- The chosen target scale is integer `1..=5`; each rating must contain at least one score.
- Aggregates use integer hundredths, per-rating means rounded to two decimals `HALF_UP`, equal rating weights, and separate criterion means.

## 4. Permitted tools and commands

Permitted tools:

- Read-only GitHub inspection of the exact baseline and the paths listed above.
- Local file editing, unified-diff generation/application checks, `git diff --check`, and Python 3 standard library for synthetic SQLite migration/constraint smoke checks.
- The repository-pinned Rust/Cargo and Qt/CMake toolchains already present in the approved environment, with offline dependency resolution only.
- Temporary directories and synthetic SQLite databases only.

Permitted validation commands, only when the pinned executables and offline dependency cache are already present:

```sh
git status --short --branch
git rev-parse HEAD
cargo metadata --format-version 1 --locked --offline
cargo fmt --all -- --check
cargo test -p krecipes_domain --locked --offline
cargo test -p krecipes_application --locked --offline
cargo test -p krecipes_persistence --test ratings --test migration_paths --locked --offline
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked --offline -- -D warnings
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
python3 -
git apply --numstat KRE-045.diff
git diff --check
```

If a toolchain or cache is unavailable, the relevant command is `NOT RUN`. Do not install packages, download crates, run FetchContent, access a registry, access a database server or replace a pinned toolchain. Do not claim a check passed unless it was executed and its result was captured.

## 5. Acceptance checks

- Domain tests cover invalid bounds, fractional values, duplicate/unknown criteria, empty scores, equal rating weights, partial criteria, empty sets, deterministic ordering and `HALF_UP` ties.
- Persistence tests cover schema version 5, transactional migration failure for legacy out-of-range values, CRUD/reload, immutable creation timestamp, update timestamp/revision, stale-write conflict, deletion cascade and stable aggregate values.
- Qt tests cover the exact six-item combo (`Not scored`, `1`–`5`), required score validation, emitted draft values and remove action.
- Documentation states scale, aggregation, rounding and migration preconditions.
- `git diff --check` succeeds.

## 6. Explicit exclusions

This authorization does not permit:

- Any change to the legacy source tree, upstream files/assets, or legacy build/test configuration.
- Opening, importing, migrating, sanitizing or accessing a real user recipe database or personal recipe data.
- Production data migration, automatic score normalization, score clamping or silently dropping invalid legacy scores.
- A user-account, authentication, identity provider, online rating service, hosted backend or network operation.
- Reworking the recipe editor, library page, navigation, main window or KRE-043 behavior. The delivered rating dialog is reusable but not claimed to be wired into a recipe editor that is not present in the current UI.
- Search dialog/query changes owned by KRE-046. Only stable domain aggregate values and their tests are in scope.
- New third-party dependencies, dependency downloads, broad lockfile regeneration or unrelated version changes.
- Changes to `AGENTS.md`, G0/G1/G2/G4 definitions, unrelated accepted ADRs or unrelated governance files.
- GitHub issue state/comments/labels/milestones, branch creation, branch protection, repository settings, commits, pushes, pull requests, merge, tags, packages, publication or release.

## 7. Required delivery report and gate effect

The report must identify the exact baseline, changed paths, schema migration behavior, domain/application/persistence/UI test results, commands actually run, tests not run, toolchain availability and unresolved integration risks. It must confirm use of synthetic data only and no legacy-source or GitHub write operations.

- `G0`: unchanged.
- `G1`: unchanged — `ACCEPTED WITH LIMITATIONS`.
- `G2`: ADR-0008 accepted as a domain-specific decision only.
- `G3`: `GRANTED — ONE-TIME — KRE-045 ONLY` under this exact authorization; no standing G3 is created.
- `G4`: unchanged — `NOT GRANTED`.

**Approver:** Nikolay Iankovich, Human Project Owner.
**Approval reference:** User's explicit G3 authorization in the project conversation and subsequent selection of the exact ADR-0008 options on `2026-12-15`.

No issue or milestone is itself an authorization. Any baseline, scope, path, tool, command, test, decision or exclusion change requires a revised authorization.
