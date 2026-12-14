# AUTH-KRE-0009 — KRE-026 Methodology Adoption and Owner-Selected Architecture Documentation

- **Authorization ID:** `AUTH-KRE-0009`
- **State:** `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Task:** KRE-026 plus the explicitly requested documentation update recording the owner-selected Rust + Qt 6 Widgets + CXX-Qt target direction.
- **Authorizing human:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in the existing intake and evidence records; the GitHub account-to-person link is not independently verified.
- **Date granted:** `2026-12-14` (explicit owner instructions in the project conversation)
- **Owner decision:** Option B — approve a KRecipes-scoped commit-only deviation and formally adopt the pinned Revival Methodology commit; separately select Rust + Qt 6 Widgets + CXX-Qt as the target architecture direction.
- **Repository:** `Revival-Engineering/krecipes`, owner-supplied archive.
- **Supplied archive:** `krecipes(20261214-021905).zip`
- **Archive SHA-256:** `b07ec033941b679f2dba3e8e1d1e805b2196343e2d084f532df3c8420453aef5`
- **Archive size:** `812,634` bytes.
- **Branch / HEAD:** `main` / `c568a0875fc8fc4ed9878484f85d0e447d2a9bdb8e5b16ad940468edead62024` (repository object format `sha256`).
- **Methodology revision adopted:** `0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`, tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e`.
- **Change category:** `DOCUMENTATION` and `MODERNIZATION PLANNING`; no product implementation.

## 1. Authorized objective

1. Record the Human Project Owner's explicit Option B decision and formally adopt the exact immutable Revival Methodology commit under a project-scoped commit-only deviation.
2. Preserve the observed absence of a published release tag/GitHub Release as a dated observation; do not invent a tag or modify the upstream methodology repository.
3. Update the unresolved-question register to close the KRE-026 adoption ambiguity while keeping the upstream wording difference visible and attributable.
4. Record Rust + Qt 6 Widgets + CXX-Qt as the owner-selected target architecture direction in the architecture overview, ADR-0001, and current project summaries.
5. Keep ADR-0001 `PROPOSED`, and leave G1/G2/G3/G4 states unchanged.

## 2. Permitted files

- `README.md`
- `docs/governance/methodology-adoption.md`
- `docs/governance/unresolved-question-register.md`
- `docs/governance/task-authorizations/README.md`
- this authorization record
- `docs/architecture/target-architecture.md`
- `docs/adr/ADR-0001-modern-desktop-stack-and-application-architecture.md`
- `docs/adr/README.md`
- `docs/charter.md`
- `docs/roadmap.md`

`AGENTS.md`, gate-status records, historical AAR/evidence records, upstream/legacy source files, application code, build files, dependency manifests, database schemas, test suites, and `.github/project-plan/plan.json` are excluded and protected.

## 3. Permitted activities

- Read the exact supplied ZIP, project governance, methodology-adoption record, unresolved-question register, architecture/ADR records and current project summaries.
- Edit only the permitted documentation files listed above.
- Run documentation-only validation: `git diff --check`, textual consistency/required-string checks, `git apply --check` against a disposable copy, and reverse-apply validation where available.
- Generate an incremental `.diff` against the exact supplied archive without committing or modifying the owner's repository or GitHub.
- Use an isolated local working copy. No external service writes are authorized or required.

### Tools, commands, and tests

- **Tools:** local shell/container, Git, and Python 3 standard library for text and patch validation.
- **Inspection commands:** `unzip -l`, `unzip -q`, `sha256sum`, `stat`, `git status --short`, `git log -1`, `git rev-parse`, `sed`, `grep`, and `rg`.
- **Patch/validation commands:** `git add -N` (temporary working-copy index only), `git diff`, `git diff --check`, `git apply --check`, `git apply`, `git apply -R --check`, and local `python3` assertions/link checks. No commit is created.
- **Tests:** no application tests, builds, benchmarks, or database tests are authorized or run; validation is documentation- and patch-only.

## 4. Explicit exclusions

This authorization does **not** permit:

- editing `AGENTS.md`, gate definitions, approval policy, or project permissions;
- marking any ADR `ACCEPTED` or changing G1, G2, G3, or G4;
- application source-code, UI, database schema, build-system or dependency changes;
- executing applications, scripts, installers, generators, builds, tests, benchmarks, or database utilities;
- installing or resolving dependencies;
- importing, copying, porting, mirroring, publishing, or redistributing legacy source, assets, sample data or binaries;
- accessing real user recipe databases or personal data;
- creating/populating branches, modifying remote issues, creating tags, publishing GitHub Releases, merging, or releasing;
- contacting upstream maintainers or editing the Revival Methodology repository;
- treating this documentation authorization or KRE-026 as a G3 implementation authorization.

## 5. Acceptance criteria and outcome

- [x] Record Option B as an explicit Human Project Owner decision dated `2026-12-14`.
- [x] Record methodology `0.1.0`, exact commit SHA and exact tree SHA; do not use a moving ref.
- [x] Make the commit-only deviation visible, project-scoped and attributable.
- [x] Preserve the dated `2026-12-13` tag/release observation without inventing a tag or claiming a current unverified absence.
- [x] Close `UQ-GOV-001` and the dependent adoption-status wording question `UQ-GOV-003` without editing `AGENTS.md`.
- [x] Record Rust + Qt 6 Widgets + CXX-Qt as owner-selected while keeping ADR-0001 `PROPOSED` and G2 `NOT GRANTED`.
- [x] Keep G1, G2, G3 and G4 states unchanged.
- [x] Produce an English unified diff and validate it without executing application code or tests.

## 6. Human approval and authority effects

The Human Project Owner explicitly selected Option B and the Rust + Qt 6 Widgets + CXX-Qt direction in the project conversation dated `2026-12-14`. The conversation is the approval reference available in the supplied archive; no durable GitHub issue/comment reference was provided. The account-to-person link remains independently unverified as noted in the existing governance record.

- **Methodology adoption:** `ADOPTED` for KRecipes under the approved project-scoped commit-only deviation.
- **G1:** unchanged — `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- **G2:** unchanged — `NOT GRANTED`; ADR-0001 through ADR-0004 remain `PROPOSED`. The owner-selected stack direction is not an accepted ADR.
- **G3:** unchanged — `NOT GRANTED`; no application implementation, build, or test work is authorized.
- **G4:** unchanged — `NOT GRANTED`; no merge or release is authorized.
- **Legacy source/assets/data:** no redistribution rights or source-import authority are granted.

## 7. Expiry and revocation

This one-time documentation-only authorization is consumed by delivery of the KRE-026/architecture documentation diff. It grants no standing authority for later tasks. Every implementation issue requires a separate G3 authorization naming its scope, files, tools, commands, tests and exclusions. G4 remains separate. The Human Project Owner may revoke or replace this authorization through a recorded governance decision.
