# AUTH-KRE-0028 — KRE-043 Complete Recipe Lifecycle

- **Authorization ID:** `AUTH-KRE-0028`
- **State:** `GRANTED — ONE-TIME — NOT YET CONSUMED`
- **Issue / task:** `KRE-043` — Implement recipe create, view, edit, duplicate and delete workflows ([#35](https://github.com/Revival-Labs/krecipes/issues/35))
- **Authorizing human:** Nikolay Iankovich, Human Project Owner
- **Date granted:** `2026-12-15`
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / exact baseline:** `main` at `38910b5c53ee6ece7c04b762c4bc6c0efc452b4d4c6ab6d33dd5572243bca8e3`
- **Accepted ADRs required:** `ADR-0001`, `ADR-0002`, `ADR-0005`, `ADR-0006`, and `ADR-0007` after explicit G2 acceptance
- **Change category:** `MODERNIZATION` and `DOCUMENTATION`
- **Risk level:** `HIGH` — core user data, aggregate persistence, attachment references, optimistic concurrency and destructive operations
- **AI capability requested:** `L3 — Implementer`, limited strictly to this record and only after approval
- **Expiry / consumption:** One-time. If granted, it is consumed by delivery of the scoped KRE-043 implementation patch. It expires if `main` changes materially, an unlisted path or dependency is required, the accepted semantics must change, the offline pinned toolchain is unavailable, or the Human Project Owner revokes it.

> The Human Project Owner explicitly approved this exact AUTH-KRE-0028 record on `2026-12-15`. This is a one-time G3 authorization for KRE-043 only. It is not standing permission and does not grant G4.

## 1. Authorized objective

Implement the complete synthetic-data recipe lifecycle in the independently authored Modern desktop application: recipe list, detail, create, edit, duplicate and safe delete. All `FR-001` / `FR-002` recipe fields must persist and reload. The editor must validate input, preserve unsaved changes and be keyboard-operable. Delete must present a dependency preview and require explicit confirmation.

The work must compose the existing accepted Recipe aggregate, repository/Unit-of-Work boundary, SQLite schema, attachment store and Qt 6 Widgets shell. It must not redesign accepted domain ownership or implement adjacent product features.

## 2. Preconditions and semantic boundary

This authorization is effective from `2026-12-15`: the Human Project Owner accepted the exact ADR-0007 proposal at G2 and explicitly granted this exact one-time G3 record.

The implementation must observe these boundaries:

- `Recipe` remains the aggregate root for its ordered instruction steps, ingredient entries and ingredient groups.
- Category and author associations continue to reference shared catalogue entities; KRE-044 owns catalogue CRUD.
- `RecipeIngredientAlternative` and `CatalogueSubstitution` remain separate typed relationships as accepted in ADR-0005.
- Ingredient wording remains independent of shared catalogue identity.
- Recipe-specific groups must not become a global catalogue.
- Existing ratings are preserved and may be displayed read-only; rating CRUD and aggregation remain KRE-045.
- Advanced search/filter semantics remain KRE-046.
- Photo bytes remain in the existing content-addressed attachment store; recipe rows store only attachment references.
- Use only synthetic recipes, synthetic catalogue rows and temporary synthetic SQLite databases.

## 3. Exact authorized file scope

### Domain and application

- `crates/domain/src/recipe.rs`
- `crates/domain/tests/domain_invariants.rs`
- `crates/application/src/lib.rs`
- `crates/application/src/repositories.rs`
- `crates/application/src/recipes.rs` (new)

### Persistence and tests

- `Cargo.lock` (local workspace dependency metadata only; no third-party version or source changes)
- `crates/persistence/migrations/0004_recipe_lifecycle_metadata.sql` (new, append-only)
- `crates/persistence/src/lib.rs`
- `crates/persistence/src/migration.rs`
- `crates/persistence/src/repositories.rs`
- `crates/persistence/src/attachments.rs`
- `crates/persistence/tests/repositories.rs`
- `crates/persistence/tests/migration_paths.rs`
- `crates/persistence/tests/attachment_store.rs`
- `crates/persistence/tests/recipe_lifecycle.rs` (new)

### Qt bridge and desktop UI

- `crates/qt-bridge/Cargo.toml` (local dependency on the existing persistence crate only)
- `crates/qt-bridge/src/qt_object.rs`
- `src/qt/main.cpp`
- `src/qt/main_window/main_window.cpp`
- `src/qt/main_window/main_window.h`
- `src/qt/pages/library_page.cpp`
- `src/qt/pages/library_page.h`
- `src/qt/pages/recipe_detail_dialog.cpp` (new)
- `src/qt/pages/recipe_detail_dialog.h` (new)
- `src/qt/pages/recipe_editor_dialog.cpp` (new)
- `src/qt/pages/recipe_editor_dialog.h` (new)
- `CMakeLists.txt`
- `tests/recipe_lifecycle_ui_test.cpp` (new)

### Documentation and authorization record

- `docs/adr/ADR-0007-recipe-lifecycle-metadata-and-duplication-semantics.md` (must be G2-accepted before implementation)
- `docs/architecture/modern-data-model.md`
- `docs/architecture/sqlite-schema.md`
- `docs/development/recipe-lifecycle.md` (new)
- `docs/governance/task-authorizations/README.md`
- `docs/governance/gate-status.md`
- `docs/governance/task-authorizations/AUTH-KRE-0028-KRE-043-recipe-lifecycle.md`

No other path is authorized. In particular, do not modify `AGENTS.md`, existing migration SQL, accepted ADRs, CI workflows, release configuration, legacy source trees or files outside this list.

## 4. Included behavior and acceptance criteria

1. List recipes deterministically using the existing recipe query/repository boundary; do not add KRE-046 advanced search.
2. View a recipe with title, ordered instruction steps, photo, preparation time, yield/range/type, ordered ingredient entries, amounts/ranges/units, preparation assignments, groups, recipe-specific alternatives, authors, categories and available metadata.
3. Create and edit recipes with field-level validation. Invalid input must identify the offending field and must not be persisted.
4. Persist and reload every `FR-001` / `FR-002` field supported by the approved requirements and accepted ADRs, including created/modified/accessed metadata. Existing rating associations must not be silently removed by recipe updates.
5. Preserve stable identities for edits and reorder operations. Reject duplicate positions, invalid group ownership, missing catalogue references, invalid units, invalid yield references and malformed substitution links.
6. Save a recipe root, its children, associations and photo link atomically through the Unit of Work. An injected failure leaves the prior stored recipe unchanged.
7. Duplicate using the exact accepted ADR-0007 semantics: new recipe and recipe-owned child IDs; copy content, ordered links, categories and authors; reuse shared catalogue IDs and immutable photo digest; reset lifecycle timestamps; do not copy ratings.
8. Delete preview reports the recipe-owned dependent rows and relationships that will be removed. Confirmation deletes recipe-owned rows atomically. Shared catalogue rows and attachment bytes remain untouched. Cancel leaves all records unchanged.
9. Optimistic concurrency rejects stale edits/deletes without overwriting newer content.
10. Unsaved-change protection offers Save, Discard and Cancel on close/navigation. Validation or persistence errors retain the current editor contents.
11. The essential list/detail/editor/duplicate/delete workflows are keyboard-operable, expose accessible names and present validation/dependency messages.
12. UI end-to-end tests exercise create → view → edit → reload → duplicate → dependency preview → cancel delete → confirm delete, using a disposable synthetic profile.
13. Documentation states the field semantics, duplicate rules, deletion behavior, attachment retention, shortcuts, validation and test coverage; claims match implementation evidence.

## 5. Approved inputs and dependency boundary

Permitted inputs are limited to the exact baseline above and independently authored Modern material already in the repository: accepted ADRs, G2 decision records, `docs/product/functional-parity-spec.md`, `docs/architecture/modern-data-model.md`, `docs/architecture/sqlite-schema.md`, KRE-039 domain types, KRE-040 append-only migrations, KRE-041 repository/Unit-of-Work implementation, KRE-044 catalogue use cases and tests, KRE-076 privacy controls, and the existing synthetic Modern tests.

No KDE Invent or GitHub reference-copy source, upstream asset, historical fixture, legacy database, real user recipe, private backup, credential or externally supplied data is an approved input. No new third-party dependency is permitted. The only permitted dependency declaration change is a local workspace dependency from `krecipes_qt_bridge` to the existing `krecipes_persistence` crate. `Cargo.lock` may change only to represent that local workspace dependency; no third-party package/version/source may change.

## 6. Permitted tools, commands and network

Permitted tools:

- Read-only GitHub inspection of the exact authorized baseline and approved input paths.
- Local file editing, Git diff/apply parsing, and Python 3 standard library for synthetic SQLite checks and patch validation.
- The repository-pinned Rust/Cargo and Qt/CMake toolchains already present in the approved environment; no installation or substitution.
- Temporary directories, disposable application profiles and synthetic SQLite databases only.

Network policy: no runtime network, Cargo registry access, dependency downloads, CMake FetchContent, database server or external service. Read-only GitHub inspection is the only permitted remote read.

Permitted commands, only in a clean worktree at the exact authorized baseline:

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

The pinned toolchain and offline cache must already exist. An unavailable check is `NOT RUN`; do not install, substitute, fetch or claim a pass. Any baseline mismatch or pre-existing user change must be reported before editing.

## 7. Explicit exclusions

This authorization does not permit:

- Any change to the legacy source tree, import or redistribution of upstream source/assets, historical tests/fixtures, or access to real user recipe data.
- Production migration, opening or conversion of any real recipe database, or modifying backup/restore behavior.
- Rating creation/edit/removal or aggregation (KRE-045); advanced search (KRE-046); catalogue CRUD (KRE-044); nutrition, shopping, diet or matching workflows; import/export; printing; external services or network operations.
- New architecture decisions beyond the exact accepted ADR-0007 text; changes to accepted ADRs, `AGENTS.md`, G0/G1/G2/G4 decisions or gate definitions.
- New third-party dependencies, dependency downloads, Cargo registry access, broad lockfile regeneration or unrelated dependency updates.
- CI workflow changes, GitHub issue state/comments/labels/milestones, branch protection, branch creation, repository settings, commits, pushes, pull requests, merge, tags, packages, publication or release.
- Any G4 activity. G4 remains a separate owner decision.

## 8. Required execution report and gate effect

The delivery report must include the exact baseline SHA, exact changed paths, migration ID/checksum behavior, field-by-field round-trip results, duplicate/delete semantics, attachment retention, concurrency and rollback results, keyboard/accessibility checks, commands actually run, test results, tests not run, dependency changes and unresolved risks. It must confirm that only synthetic data and local services were used.

G3 effect:

- G0: unchanged.
- G1: unchanged — `ACCEPTED WITH LIMITATIONS`.
- G2: unchanged at aggregate level; ADR-0007 is accepted only if its separate owner decision is recorded.
- G3: `GRANTED — ONE-TIME — KRE-043 ONLY` under this exact record; consumed by delivery of the scoped patch.
- G4: unchanged — `NOT GRANTED`.

**Approver:** Nikolay Iankovich, Human Project Owner

**Approval reference:** The Human Project Owner explicitly approved the exact ADR-0007 and AUTH-KRE-0028 texts in this patch on `2026-12-15`.

The Human Project Owner may revoke this one-time authorization before delivery. Any baseline, scope, file, dependency, command, test, semantic or exclusion change requires a revised authorization. No standing G3 permission is created.
