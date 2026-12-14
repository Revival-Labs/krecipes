# AUTH-KRE-0013 — KRE-030 Owner-Selected Stack and Immutable Toolchain Proposal

- **Authorization ID:** `AUTH-KRE-0013`
- **State:** `EXECUTED — ONE-TIME DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-030` — Propose and decide the modern desktop technology stack (ADR-0001).
- **Authorizing human:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in existing intake/governance records; independent GitHub account-to-person verification remains unresolved as recorded by the project.
- **Date granted:** `2026-12-14` (explicit owner selections in the project conversation).
- **Owner decisions recorded:** Preserve the previously selected **Rust + Qt 6 Widgets + CXX-Qt** architecture direction and select **Option A — Immutable baseline** with exact proposed pins: Rust `1.100.1`, Qt `6.12.1`, CXX-Qt `0.10.0`, CXX `1.0.176`, CMake `3.31.12`, Ninja `1.13.2`, and C++17 for native Qt Widgets/bridge code only.
- **Approval reference:** Human Project Owner's explicit responses `A. Immutable baseline` and prior Rust + Qt 6 Widgets + CXX-Qt selection on `2026-12-14`; no durable GitHub issue/comment reference was provided for these conversation approvals.
- **Repository:** `Revival-Labs/krecipes`, branch `main`.
- **Supplied archive:** `krecipes(1).zip`.
- **Archive SHA-256:** `4e80bc65c658c669b508fe25a2e9c876412026ce6cb73da542e013166d8ec718`.
- **Archive size:** `848,919` bytes.
- **Archive HEAD:** `c568a0875fc8fc4ed9878484f85d0e447d2a9bdb8e5b16ad940468edead62024` (repository object format `sha256`).
- **Read-only remote observation:** GitHub `main` was observed at `92846d25ff0d24c844a6bdf8bb5d0a15c619b85c98f78a518c861c62447e8543` during this task. The supplied archive is based on the parent commit and contains pre-existing KRE-026/KRE-028/KRE-029 working-tree changes; the delivered patch is incremental against the exact supplied archive working-tree state, not against `HEAD` alone.
- **Change category:** `DOCUMENTATION` and `MODERNIZATION PLANNING`; no product implementation or dependency change.
- **AI capability:** `L0–L2` within this documentation-only scope.

## 1. Authorized objective

1. Record the Human Project Owner's previously selected Rust + Qt 6 Widgets + CXX-Qt architecture direction and the new Option A immutable version-policy selection.
2. Update ADR-0001 with explicit option analysis, exact version proposal, target platform/toolchain matrix, licensing/LTS boundaries, and a reproducible build/toolchain plan.
3. Add EVIDENCE-0025 with source-backed release metadata, vendor requirements, direct source locators, and limitations.
4. Align the target architecture, ADR/evidence indexes, unresolved-question register, and task authorization register with the same owner-selected proposal.
5. Preserve KRE-028 platform classifications and keep KRE-027 / FR-018 / FR-019 unresolved.
6. Reconcile only the exact-version status rows in the NFR and NFR acceptance matrix so they no longer state that the core versions are wholly unselected; retain open compiler-runner and integration verification questions.
7. Keep G1, G2, G3 and G4 unchanged. ADR-0001 remains `PROPOSED` until the Human Project Owner records the applicable G2 decision under KRE-034.

## 2. Exact permitted files

- `docs/adr/ADR-0001-modern-desktop-stack-and-application-architecture.md`
- `docs/adr/README.md`
- `docs/architecture/target-architecture.md`
- `docs/evidence/EVIDENCE-0025-modern-stack-and-toolchain-validation.md` (new)
- `docs/evidence/README.md`
- `docs/governance/unresolved-question-register.md`
- `docs/product/non-functional-requirements.md` (exact toolchain status rows only)
- `docs/validation/nfr-acceptance-matrix.md` (toolchain verification status row only)
- `docs/governance/task-authorizations/AUTH-KRE-0013-KRE-030-stack-and-toolchain-policy.md` (this record)
- `docs/governance/task-authorizations/README.md`

All other files are protected and excluded, including `AGENTS.md`, `gate-status.md`, `.github/project-plan/plan.json`, `docs/product/supported-platforms.md`, EVIDENCE-0024, EVIDENCE-0015, AAR records, historical source/evidence/provenance, all application source, build files, dependency manifests, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, CMake/CI/package configuration, and legacy source/assets/data. The only NFR/validation edits permitted are the exact toolchain-status rows listed in Section 2.

## 3. Preconditions and permitted activities

- `AGENTS.md` has been read and remains authoritative.
- G1 remains `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- G2 remains `NOT GRANTED`; ADR-0001 through ADR-0004 remain `PROPOSED`.
- G3 remains `NOT GRANTED`; no implementation/build/test work is authorized.
- G4 remains `NOT GRANTED`; no merge or release is authorized.
- KRE-027 remains unresolved for FR-018/FR-019. KRE-028's approved platform baseline is not rewritten.
- Inspect the exact supplied archive, current relevant architecture/governance records, and public official vendor documentation using read-only access.
- Edit only the files in Section 2.
- Generate one English unified `.diff` incrementally against the supplied archive working-tree state.
- Run documentation-only checks: `git diff --check`, required-content assertions, local Markdown-link checks, `git apply --check` against a disposable exact copy, patch application, reverse-application check, and changed-path comparison.

### Tools, commands, and tests

- **Tools:** local shell/container, Git, Python 3 standard library; read-only GitHub repository inspection; read-only public documentation access.
- **Permitted commands:** `sha256sum`, `unzip -l`, `unzip -q`, `git status --short`, `git diff`, `git diff --check`, `git apply --check`, `git apply`, `git apply -R --check`, `grep`, `sed`, and local Python assertions/Markdown-link checks.
- **Permitted validation:** documentation consistency, exact pin assertions, link/path resolution, patch integrity, scope and changed-file checks.
- **Not authorized or run:** installing or updating dependencies; invoking Cargo, CMake or Ninja to configure/build; executing application code; running unit/integration/UI/platform tests; creating Cargo/CMake/CI files; package generation; modifying remote GitHub state; issue closure; branch/commit/PR creation; merge; tag; release.

## 4. Explicit exclusions

This authorization does **not** permit:

- changing `AGENTS.md`, `gate-status.md`, gate definitions or approval policy;
- marking ADR-0001 or any other ADR `ACCEPTED`, or changing G1/G2/G3/G4;
- deciding KRE-027, FR-018, FR-019, KRE-033 licensing outcomes, or changing the KRE-028 platform commitments;
- installing, resolving or updating any tool or dependency;
- creating/modifying application source, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `CMakeLists.txt`, CI workflows, package definitions or generated files;
- running builds, application/test binaries, tests, benchmarks, static analyzers or runtime checks;
- importing/porting/mirroring/redistributing any legacy source, assets, sample data or binaries;
- accessing real user recipe data or production databases;
- external service operation or remote GitHub writes;
- creating branches, commits or pull requests, closing issues, merging, tagging or releasing;
- treating this authorization or KRE-030 as a G2, G3 or G4 authorization.

## 5. Acceptance criteria and outcome

- [x] Preserve Rust + Qt 6 Widgets + CXX-Qt as the owner-selected target direction.
- [x] Record Option A exact proposed pins: Rust `1.100.1`, Qt `6.12.1`, CXX-Qt `0.10.0`, CXX `1.0.176`, CMake `3.31.12`, Ninja `1.13.2`, and C++17 for native UI/bridge only.
- [x] Distinguish vendor requirement metadata from actual KRecipes integration evidence.
- [x] Retain the KRE-028 platform classifications: Ubuntu 24.04 LTS x86_64 officially supported for 1.0; Debian 12, Windows 11 and macOS 14.4+ build-tested only.
- [x] Record optional KDE Frameworks, the modular-monolith/no-microservices 0.x boundary, and Qt module/licensing/LTS caveats.
- [x] Add source-backed EVIDENCE-0025 and update relevant indexes/question register.
- [x] Align the NFR toolchain status and NFR acceptance matrix without claiming that platform builds have run.
- [x] Keep KRE-027 unresolved and G1/G2/G3/G4 unchanged.
- [x] Produce and validate an English unified diff without installing tools or executing application/build/test code.

## 6. Human approval and authority effects

The Human Project Owner explicitly selected Option A — Immutable baseline on `2026-12-14`, preserving the previously recorded Rust + Qt 6 Widgets + CXX-Qt direction. The conversation is the approval reference available for this one-time documentation task.

- **Architecture direction:** owner-selected proposal; ADR-0001 remains `PROPOSED`.
- **Version policy:** exact immutable pins recorded as an owner-selected proposal; not G2-accepted yet.
- **G1:** unchanged — `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- **G2:** unchanged — `NOT GRANTED`; KRE-034 must record an explicit durable owner decision after resolving the required dependencies and cross-ADR conflicts.
- **G3:** unchanged — `NOT GRANTED`; no implementation, dependency installation, build or test work is authorized.
- **G4:** unchanged — `NOT GRANTED`; no merge or release is authorized.
- **KRE-027:** remains unresolved; FR-018/FR-019 are not silently accepted, reduced or retired.
- **KRE-033:** remains responsible for the KRecipes new-code license and final Qt/dependency distribution review.
- **Legacy source/assets/data:** no redistribution rights or source-import authority are granted.

## 7. Expiry and revocation

This one-time documentation-only authorization is consumed by delivery of the KRE-030 ADR/evidence documentation diff. It grants no standing authority for later tasks. Any dependency installation, prototype, build, test, source change, CI modification, package, merge or release requires its own applicable authorization and gate review. The Human Project Owner may revoke or replace this authorization through a recorded governance decision.
