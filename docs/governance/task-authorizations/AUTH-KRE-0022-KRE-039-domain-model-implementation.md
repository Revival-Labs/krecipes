# AUTH-KRE-0022 — KRE-039 Domain Model Implementation

- **Authorization ID:** `AUTH-KRE-0022`
- **State:** `GRANTED — ONE-TIME G3 AUTHORIZATION CONSUMED BY PATCH DELIVERY`
- **Issue:** `KRE-039` — Define and implement the modern domain model and invariants (`#31`; remains `CLOSED — completed`, observed `2026-12-15`)
- **Proposed by:** AI assistant, following the Human Project Owner's domain G2 approvals
- **Authorizing human:** Human Project Owner recorded in EVIDENCE-0016
- **Date proposed:** `2026-12-15`
- **Date granted:** `2026-12-15`
- **Approval reference:** The Human Project Owner's explicit message in the project conversation dated `2026-12-15`: `Закроем открытый пункт ADR-0005 и перейдем к реализации по AUTH-KRE-0022.` The message approves the distinct substitution semantics recorded in ADR-0005 and grants the exact one-time G3 scope below.
- **Expiry / review condition:** The grant is one-time and consumed by delivery of the scoped patch and execution report. Any change to the authorized file list, dependency boundary, tools, commands or exclusions requires a separate authorization. No standing G3 is created.
- **AI capability:** `L3 — Implementer`, limited to the exact paths and actions below

## 1. Authorized target

- Repository: `https://github.com/Revival-Labs/krecipes`
- Branch / baseline observed and revalidated before the grant: `main` at `a7ebe1062c1f69467255ff7307c27b4affcd0bd88afd3d62593bcc123d0b15ed`
- Change category: `MODERNIZATION`
- Risk level: `HIGH` (foundational domain contracts)
- Accepted ADRs: ADR-0005 `ACCEPTED — G2 (2026-12-15)`, including the distinct-substitution G2 addendum in this patch; ADR-0006 `ACCEPTED — G2 (2026-12-15)`.
- Dependency boundary: no new crate or runtime dependency; do not edit workspace manifests or lockfiles.

The original AUTH-KRE-0022 proposal named an earlier baseline. Before the owner's grant was recorded, the current `main` head was re-read as `a7ebe106...`; the grant is recorded against this current baseline. The authorized paths, tools, commands and exclusions remain the exact scope listed below. The KRE-040 changes already present at the new baseline are not part of this task and must not be changed.

## 2. Objective and scope

Implement independently authored Rust domain types for recipe and catalogue semantics, including typed identity, recipe instructions, ingredient entries, shared catalogue items, the two separate substitution associations (`CatalogueSubstitution` and `RecipeIngredientAlternative`), quantities/ranges, units/conversions, preparation methods, ingredient groups, categories, authors, yield, ratings/criteria and ingredient properties. Implement the accepted local and cross-association validation rules, serialization-boundary documentation and deterministic synthetic unit tests.

The G2 addendum makes the following separation normative:

- `CatalogueSubstitution` is a directed catalogue-item-to-catalogue-item recommendation, ordered per source item. It is not automatically reciprocal or transitive. Self-substitution and duplicate pairs/positions are invalid; reciprocal direct recommendations are allowed.
- `RecipeIngredientAlternative` is a recipe-entry-to-catalogue-item association, ordered per ingredient entry. It does not mutate the entry's wording or primary catalogue link, is not copied automatically from catalogue substitutions, and must not repeat the primary catalogue item.
- A generic/untyped `SubstituteLink` abstraction is not authorized.

### In-scope files — only these paths are authorized

Existing files permitted for update:

- `crates/domain/src/lib.rs`
- `docs/architecture/modern-data-model.md`
- `docs/adr/README.md`
- `docs/governance/task-authorizations/README.md`

New files permitted:

- `crates/domain/src/identity.rs`
- `crates/domain/src/quantity.rs`
- `crates/domain/src/measurement.rs`
- `crates/domain/src/recipe.rs`
- `crates/domain/src/catalogue.rs`
- `crates/domain/src/ratings.rs`
- `crates/domain/src/properties.rs`
- `crates/domain/tests/domain_invariants.rs`
- `docs/adr/ADR-0005-recipe-and-catalogue-domain-model.md`
- `docs/adr/ADR-0006-quantity-and-measurement-semantics.md`
- `docs/governance/task-authorizations/AUTH-KRE-0022-KRE-039-domain-model-implementation.md`

No other path may be created, updated, renamed or deleted under this authorization. ADR-0006 is permitted by the original proposal but is unchanged by this delivery.

### Protected files and areas

- `AGENTS.md`, `docs/governance/gate-status.md`, `docs/governance/G2-DECISION-KRE-034.md` and all gate definitions/status records.
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, all crate manifests and dependency pins.
- `crates/persistence/**`, `crates/application/**`, `crates/qt-bridge/**`, `src/**`, build configuration and CI workflows.
- SQL/SQLite schema, repositories, migrations, import/export adapters and storage DTOs.
- Existing legacy source tree, historical assets and upstream material.
- Real user recipe databases, personal recipe data, credentials and external services.
- Issue state, branches, tags, commits, pull requests, repository settings, merge and release state.

## 3. Permitted tools, commands and tests

Tools authorized:

- Local shell/container and Git for read-only inspection, local diff generation and patch validation.
- Python 3 standard library for deterministic patch/static validation helpers, if needed.
- The repository-pinned Rust/Cargo toolchain already available in the user's environment.
- Read-only GitHub repository inspection.

No network access, dependency installation, GitHub write API, external service operation or new dependency is authorized. If the pinned toolchain/dependencies are unavailable, record affected checks as `NOT RUN`; do not install anything or change pins to make them pass.

Commands authorized:

```sh
git status --short
git diff --check
git diff --no-ext-diff
cargo fmt --all -- --check
cargo test -p krecipes_domain --locked
cargo clippy -p krecipes_domain --all-targets --locked -- -D warnings
cargo test --workspace --locked
git apply --check KRE-039-domain-model-implementation.diff
```

Tests use synthetic in-memory values only. No test may open a user database, access the filesystem for recipe content, contact a network service or use legacy data/assets.

## 4. Acceptance criteria

- [x] Recipe-line `IngredientEntry` and shared `IngredientCatalogueItem` are distinct types with distinct typed IDs and lifecycles.
- [x] A recipe line can exist without a catalogue link and retains its own wording; present catalogue links are validated against a supplied catalogue snapshot.
- [x] All ordered collections have explicit, unique per-parent positions; gaps are valid and identity is unaffected by reordering.
- [x] Typed IDs prevent accidental cross-entity ID substitution and preserve the non-zero `u64` domain.
- [x] Quantity precision is represented by exact decimal coefficient/scale; range validation and explicit rounding rules match ADR-0006.
- [x] Unit dimensions and exact rational conversion definitions are explicit; incompatible or inexact conversions fail without guessing or implicit rounding.
- [x] Invalid group, category, author, preparation, rating and property associations are rejected by aggregate or snapshot validation.
- [x] `CatalogueSubstitution` and `RecipeIngredientAlternative` are separate typed relations with their own endpoint and ordering constraints; no generic `SubstituteLink` is introduced.
- [x] Nullable, unknown, not-applicable, zero, empty and `ToTaste` semantics remain distinct.
- [x] Domain code has no Qt, `QWidget`, CXX-Qt, SQL, `rusqlite` or filesystem dependency.
- [x] Domain types do not own external JSON/XML/database serialization formats; boundaries are documented.
- [x] Synthetic unit and integration tests cover the documented invariants and error cases.
- [ ] `cargo fmt`, domain tests, clippy and workspace tests: `NOT RUN` because Rust/Cargo tooling is not available in the patch-generation environment.
- [x] Documentation links and the task authorization register are updated for the G2 addendum and consumed G3 scope.

## 5. Explicit exclusions

This one-time authorization does not permit:

- changes to any path outside the exact in-scope list;
- dependency additions/updates, Cargo manifest/lockfile/toolchain edits or network installation;
- SQL schema, repository, persistence, migration, import/export or production data implementation, including mapping the new substitution associations into SQLite;
- Qt Widgets, CXX-Qt bridge, application/UI or filesystem integration;
- source import, upstream code/assets reuse or legacy source-tree changes;
- real-user data access or external service operation;
- build configuration or CI changes beyond the listed Rust checks;
- commit, push, branch creation, PR creation, issue closure, merge, package publication, tag or release.

G4 remains `NOT GRANTED` and is not requested here. Issue `#31` remains closed and unchanged.

Report each changed path, exact base commit, domain contracts implemented, tests actually run and their outputs, tests not run and why, `git diff --check` / patch validation results, dependency status and unresolved limitations. State explicitly that no G4 action occurred.

- **Base commit:** `a7ebe1062c1f69467255ff7307c27b4affcd0bd88afd3d62593bcc123d0b15ed`.
- **Delivered files:** the permitted domain modules, domain invariant tests, ADR-0005 addendum, ADR index, conceptual data-model substitution clarification, updated authorization register and this authorization execution record.
- **Dependency status:** no dependency or manifest changes.
- **Rust validation:** not run because `cargo`, `rustc` and `rustfmt` are unavailable in the patch-generation environment. This delivery does not claim successful compilation, tests or clippy.
- **Patch validation:** `git apply --check` and `git diff --check` are run against a synthetic baseline assembled from the exact preimage lines for all modified files; this does not replace applying and testing in the user's working copy.
- **GitHub:** no GitHub write, branch/commit/PR creation or issue-state change was performed. Issue `#31` remains closed. No G4 action occurred.

## 7. Human approval and grant

- **Approver:** Human Project Owner recorded in EVIDENCE-0016.
- **G2 decision:** the owner explicitly directed that catalogue-level and recipe-specific substitution relationships remain separate; this is recorded as the G2 addendum in ADR-0005.
- **G3 approval:** the owner's explicit instruction on `2026-12-15` to proceed under `AUTH-KRE-0022` grants the exact one-time scope, files, tools, commands, tests and exclusions recorded here.
- **Grant status:** `GRANTED — ONE-TIME G3 SCOPE; CONSUMED BY LOCAL PATCH DELIVERY`.
- **Revocation method:** the Human Project Owner may record revocation; no further implementation action is taken under this consumed one-time grant.
