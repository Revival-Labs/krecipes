# AUTH-KRE-0030 — KRE-046 Recipe Browsing and Search

- **Authorization ID:** `AUTH-KRE-0030`
- **State:** `GRANTED — ONE-TIME — CONSUMED BY PATCH DELIVERY; VALIDATION PENDING`
- **Issue / task:** `KRE-046` — Implement recipe browsing, list models and basic search ([#38](https://github.com/Revival-Labs/krecipes/issues/38))
- **Authorizing human:** Nikolay Iankovich, Human Project Owner
- **Date granted:** `2026-12-16`
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / exact baseline:** `main` at `1ecdeee7ecc740c3fa1fa9633b777090481d1da633e7b3110cafb9eb71209c35`
- **Accepted ADR:** `ADR-0009` (accepted separately at G2 on `2026-12-16`)
- **Change category:** `EVOLUTION`, `MODERNIZATION` and `DOCUMENTATION`
- **Risk level:** `HIGH` — persistent FTS index, append-only schema migration, local-profile opening, asynchronous cross-language query and performance acceptance
- **AI capability:** `L3 — Implementer`, limited strictly to this record
- **Consumption:** One-time. Consumed by delivery of the scoped `.diff` patch. It expires if `main` moves from the recorded baseline, an unlisted path/dependency is required, the accepted semantics change, or the Human Project Owner revokes it.

## 1. Authorized objective

Implement the owner-approved KRE-046 recipe list and browsing query API using FTS5 trigram title/instruction substring search, multi-value category/author/ingredient filters, expanded sorting, composite keyset pagination, an asynchronous Qt `QAbstractTableModel`/Rust query boundary, synthetic tests and supporting documentation.

## 2. Accepted target semantics

- Text: literal contiguous substring across title OR the concatenated instruction steps; quoted FTS phrase for at least three Unicode code points; deterministic Unicode-lowercase fallback for shorter input; empty text disables the text predicate.
- Filter values: multiple selected IDs; OR within category, author and ingredient groups; AND between active groups. Category selection includes all descendants. Ingredient IDs match linked catalogue rows.
- Sort: `Title`, `UpdatedAt`, `CreatedAt` and `PreparationTimeMinutes`, with explicit direction and a final `RecipeId ASC` tie-breaker.
- Recently-accessed ordering remains deferred to KRE-048.
- Paging: opaque cursor containing the last sort key and recipe ID; cursor bound to sort and direction; default 50 rows, repository maximum 200. Filter/sort change resets the cursor.
- UI: C++ Qt model, local managed-profile Rust query service, background QThreadPool calls, stale-response generation checks, stable selection by RecipeId, clear/reset and load-more.
- Performance fixture: 10,000 synthetic recipes and 100,000 synthetic ingredient entries; 30 repeated search measurements; p95 target ≤ 500 ms, reporting p50/p95/maximum.

## 3. Exact authorized files

Application query API:

- `crates/application/src/repositories.rs`
- `crates/application/src/recipes.rs`
- `crates/application/src/lib.rs`

SQLite, migration and integration tests:

- `crates/persistence/Cargo.toml`
- `crates/persistence/migrations/0006_recipe_browsing_search.sql` (new, append-only)
- `crates/persistence/src/migration.rs`
- `crates/persistence/src/schema.rs`
- `crates/persistence/src/repositories.rs`
- `crates/persistence/src/connection.rs`
- `crates/persistence/src/unit_of_work.rs`
- `crates/persistence/src/backup.rs`
- `crates/persistence/tests/migration_paths.rs`
- `crates/persistence/tests/recipe_browsing.rs` (new)
- `crates/persistence/tests/recipe_browsing_performance.rs` (new)

Rust/Qt bridge and desktop UI:

- `Cargo.lock`
- `crates/qt-bridge/Cargo.toml`
- `crates/qt-bridge/build.rs`
- `crates/qt-bridge/src/lib.rs`
- `crates/qt-bridge/src/recipe_query.rs` (new)
- `src/qt/pages/library_page.h`
- `src/qt/pages/library_page.cpp`
- `src/qt/pages/recipe_list_model.h` (new)
- `src/qt/pages/recipe_list_model.cpp` (new)
- `src/qt/pages/recipe_query_service.h` (new)
- `src/qt/pages/recipe_query_service.cpp` (new)
- `src/qt/main_window/main_window.h`
- `src/qt/main_window/main_window.cpp`
- `src/qt/main.cpp`
- `CMakeLists.txt`
- `tests/library_page_test.cpp` (new)
- `tests/recipe_list_model_test.cpp` (new)

Documentation and governance:

- `docs/adr/ADR-0009-recipe-browsing-and-search.md` (new)
- `docs/adr/README.md`
- `docs/architecture/sqlite-schema.md`
- `docs/development/recipe-browsing-search.md` (new)
- `docs/governance/gate-status.md`
- `docs/governance/task-authorizations/AUTH-KRE-0030-KRE-046-recipe-browsing-search.md` (new)
- `docs/governance/task-authorizations/README.md`

No other path is authorized. In particular, do not modify `AGENTS.md`, existing migrations `0001`–`0005`, unrelated accepted ADRs, the legacy source tree, historical preservation artifacts or user-data artifacts.

## 4. Permitted tools and commands

Permitted tools:

- Read-only GitHub inspection of the exact baseline and the paths listed above.
- Local file editing, unified-diff generation/application checks, `git diff --check`, and Python 3 standard library for synthetic SQLite/FTS migration checks.
- Repository-pinned Rust/Cargo and Qt/CMake toolchains already present in the approved environment, with offline dependency resolution only.
- Temporary directories, synthetic file-backed SQLite databases and synthetic Qt test profiles only.

Permitted validation commands, only when the pinned executables and offline dependency cache are already present:

```sh
git status --short --branch
git rev-parse HEAD
cargo metadata --format-version 1 --locked --offline
cargo fmt --all -- --check
cargo test -p krecipes_domain --locked --offline
cargo test -p krecipes_application --locked --offline
cargo test -p krecipes_persistence --test migration_paths --test recipe_browsing --test recipe_browsing_performance --locked --offline
cargo check -p krecipes_qt_bridge --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
python3 -
git apply --numstat KRE-046.diff
git diff --check
```

If a toolchain or cache is unavailable, the command is `NOT RUN`. Do not install packages, download crates, run FetchContent, access a registry, access external services or substitute a different toolchain. Do not claim a check passed unless it was executed and captured.

## 5. Acceptance checks

- Migration version 6 is append-only and backfills/maintains instruction search documents and FTS index.
- Existing managed profile generations from a supported earlier schema can be opened and migrated by the Unit of Work; profile pointer and backup-generation safety remain enforced.
- Text search covers title and ordered instructions; quoted values and hostile-looking input remain bound values; short-input fallback is tested.
- Multi-value filter groups implement OR-within and AND-between behavior; category descendants are included and tested.
- Cursor pages are deterministic for unchanged data, use ID tie-breaking and reject sort/direction mismatch.
- Synthetic performance test runs at least 30 searches on 10,000 recipes and 100,000 ingredient rows and reports p50/p95/maximum against the 500 ms p95 target.
- Qt tests cover list model ID identity, append/replace and asynchronous filter reset; stale responses are ignored and selection is keyed by RecipeId.
- Documentation records exact query semantics, migration contents and validation status.
- `git diff --check` succeeds.

## 6. Explicit exclusions

This authorization does not permit:

- Any change to the legacy source tree, upstream files/assets or historical build/test configuration.
- Opening, importing, migrating, sanitizing, backing up or otherwise accessing a real user's recipe database or personal recipe data.
- Production data migration, remote services, network search, cloud accounts, telemetry, database servers or analytics.
- Changes to `AGENTS.md`, G0/G1/G2/G4 definitions, unrelated accepted ADRs, unrelated application APIs or unrelated governance files.
- Advanced KRE-047 `all`/`any`/`without` predicate expressions, range/date/rating comparisons, saved search presets or in-memory query parity.
- KRE-048 recently accessed sorting, multi-selection actions, category navigation, smart collections or collection organization workflows beyond the basic list/selection foundation.
- Recipe detail/editor/view/duplicate/delete workflows, rating editing, new catalogue CRUD or rating aggregate behavior.
- New third-party dependencies, dependency downloads, broad lockfile regeneration or unrelated version changes.
- GitHub issue state/comments/labels/milestones, branch creation, branch protection, repository settings, commits, pushes, pull requests, merge, tags, packages, publication or release.

## 7. Required delivery report and gate effect

The report must identify the exact baseline, changed paths, schema migration behavior, query and filter semantics, Rust/SQLite and Qt test results, commands actually run, tests not run, toolchain availability and unresolved integration risks. It must confirm use of synthetic data only and no legacy-source or GitHub write operations.

- `G0`: unchanged.
- `G1`: unchanged — `ACCEPTED WITH LIMITATIONS`.
- `G2`: ADR-0009 accepted as a domain-specific decision only.
- `G3`: `GRANTED — ONE-TIME — KRE-046 ONLY` under this exact authorization; no standing G3 is created.
- `G4`: unchanged — `NOT GRANTED`.

**Approver:** Nikolay Iankovich, Human Project Owner.
**Approval reference:** User's explicit KRE-046 option selections and G3 instruction in the project conversation dated `2026-12-16`.

No issue or milestone is itself an authorization. Any baseline, scope, path, tool, command, test, decision or exclusion change requires a revised authorization.
