# AUTH-KRE-0022 — KRE-039 Domain Model Implementation (Proposed)

- **Authorization ID:** `AUTH-KRE-0022`
- **State:** `PROPOSED — NOT GRANTED; EXPLICIT HUMAN G3 APPROVAL REQUIRED`
- **Issue:** `KRE-039` — Define and implement the modern domain model and invariants (`#31`)
- **Proposed by:** AI assistant, following the Human Project Owner's G2 design approval dated `2026-12-15`
- **Authorizing human:** `PENDING — Human Project Owner must explicitly grant this exact G3 scope`
- **Date proposed:** `2026-12-15`
- **Expiry / review condition:** This proposal expires if the baseline changes, the scope is amended, or the Human Project Owner rejects/revokes it. If granted, it is one-time and consumed by patch delivery.
- **AI capability requested:** `L3 — Implementer`, limited to the exact paths and actions below

## 1. Authorized target (proposed)

- Repository: `https://github.com/Revival-Labs/krecipes`
- Branch / baseline observed: `main` at `0622452be4fbf7c90172dec6f6222cbb1d1a05dc9d12fe35cfc36e26dd694b3b`
- Change category: `MODERNIZATION`
- Risk level: `HIGH` (foundational domain contracts)
- Accepted ADRs: ADR-0005 `ACCEPTED WITH OPEN ITEM — G2 (2026-12-15)` and ADR-0006 `ACCEPTED — G2 (2026-12-15)` by the Human Project Owner
- Dependency boundary: no new crate or runtime dependency; do not edit workspace manifests or lockfiles

This record is a request for authorization, not an authorization. No code change, build, test or dependency operation is permitted by its `PROPOSED` state. Before granting it, the Human Project Owner must also select the `SubstituteLink` endpoint scope (catalogue-to-catalogue or recipe-entry-to-catalogue) in a G2 addendum.

## 2. Objective and scope (proposed)

Implement independently authored Rust domain types for recipe and catalogue semantics, including typed identity, recipe instructions, ingredient entries, shared catalogue items, substitution links, quantities/ranges, units/conversions, preparation methods, ingredient groups, categories, authors, yield, ratings/criteria and ingredient properties. Implement the accepted local and cross-association validation rules, serialization-boundary documentation and deterministic synthetic unit tests.

### In-scope files — only these paths if this authorization is granted

Existing file permitted for update:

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

The ADR files and their index entry record the already-given G2 decision. The authorization file must be changed from `PROPOSED` to `AUTHORIZED` only after the Human Project Owner grants this exact G3 scope.

### Protected files and areas

- `AGENTS.md`, `docs/governance/gate-status.md`, `docs/governance/G2-DECISION-KRE-034.md` and all gate definitions/status records.
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, all crate manifests and dependency pins.
- `crates/application/**`, `crates/qt-bridge/**`, `src/**`, build configuration and CI workflows.
- SQL/SQLite schema, repositories, migrations, import/export adapters and storage DTOs.
- Existing legacy source tree, historical assets and upstream material.
- Real user recipe databases, personal recipe data, credentials and external services.
- Issue state, branches, tags, commits, pull requests, repository settings, merge and release state.

## 3. Proposed permitted tools, commands and tests

Tools requested:

- Local shell/container and Git for read-only inspection, local diff generation and patch validation.
- Python 3 standard library for deterministic patch/static validation helpers, if needed.
- The repository-pinned Rust/Cargo toolchain already available in the environment.
- Read-only GitHub repository inspection.

No network access, dependency installation, GitHub write API, external service operation or new dependency is requested. If the pinned toolchain/dependencies are unavailable, record the affected checks as `NOT RUN`; do not install anything or change pins to make them pass.

Commands requested after explicit G3 grant:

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

Tests must use synthetic in-memory values only. No test may open a user database, access the filesystem for recipe content, contact a network service or use legacy data/assets.

## 4. Proposed acceptance criteria

- [ ] Recipe-line `IngredientEntry` and shared `IngredientCatalogueItem` are distinct types with distinct typed IDs and lifecycles.
- [ ] A recipe line can exist without a catalogue link and retains its own wording; present catalogue links are validated.
- [ ] All ordered collections have explicit, unique per-parent positions; gaps are valid and identity is unaffected by reordering.
- [ ] Typed IDs prevent accidental cross-entity ID substitution.
- [ ] Quantity precision is represented by exact decimal coefficient/scale; range validation and explicit rounding rules match ADR-0006.
- [ ] Unit dimensions and conversion definitions are explicit; incompatible or unknown conversions fail without guessing.
- [ ] Invalid group, category, author, preparation, rating and property associations are rejected; substitution links are not implemented until their owner-approved endpoint scope is recorded.
- [ ] Nullable, unknown, not-applicable, zero, empty and `ToTaste` semantics remain distinct.
- [ ] Domain code has no Qt, `QWidget`, CXX-Qt, SQL, `rusqlite` or filesystem dependency.
- [ ] Domain types do not own external JSON/XML/database serialization formats; boundaries are documented.
- [ ] Synthetic unit and integration tests cover the documented invariants and error cases.
- [ ] `cargo fmt`, domain tests, clippy and workspace tests pass when the pinned toolchain is available.
- [ ] Documentation links and the task authorization register remain consistent.

## 5. Explicit exclusions

This proposed authorization does not permit:

- changes to any path outside the exact in-scope list;
- dependency additions/updates, Cargo manifest/lockfile/toolchain edits or network installation;
- SQL schema, repository, persistence, migration, import/export or production data implementation;
- Qt Widgets, CXX-Qt bridge, application/UI or filesystem integration;
- source import, upstream code/assets reuse or legacy source-tree changes;
- real-user data access or external service operation;
- build configuration or CI changes beyond the listed Rust checks;
- commit, push, branch creation, PR creation, issue closure, merge, package publication, tag or release.

G4 remains `NOT GRANTED` and is not requested here.

## 6. Required reporting if granted

Report each changed path, the exact base commit, domain contracts implemented, tests actually run and their outputs, tests not run and why, `git diff --check` / patch validation results, dependency status, and unresolved limitations. State explicitly that no G4 action occurred.

## 7. Human approval and grant

- **Approver:** Human Project Owner.
- **Required approval:** An explicit response granting `AUTH-KRE-0022` exactly as written, or a separately recorded replacement authorization with its own exact scope, files, tools, commands, tests and exclusions.
- **Approval reference:** `PENDING`.
- **Grant status:** `NOT GRANTED`.
- **Revocation method:** The Human Project Owner may revoke the authorization through a recorded governance decision before completion.
