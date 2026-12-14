# AUTH-KRE-0010 — KRE-028 Non-Functional Requirements and Platform Policy

- **Authorization ID:** `AUTH-KRE-0010`
- **State:** `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED; KRE-027 DEPENDENCY OPEN`
- **Issue / task:** `KRE-028` — Approve non-functional requirements and supported-platform policy.
- **Authorizing human:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in the existing intake and evidence records; independent GitHub account-to-person verification remains unresolved.
- **Date granted:** `2026-12-14` (explicit owner approval in the project conversation).
- **Owner decision:** Select platform Option A — Linux-first; Ubuntu 24.04 LTS x86_64 officially supported for 1.0; Debian 12, Windows 11, and macOS 14.4+ build-tested only as specified in the platform matrix. Approve the remaining proposed NFR values, including performance, usability, accessibility, localization direction, user file locations, import limits, privacy/security boundaries, backup/restore expectations, and offline behavior.
- **Approval reference:** Human Project Owner's explicit response approving Option A and all remaining proposals on `2026-12-14`; no durable GitHub issue/comment reference is present in the supplied archive.
- **Repository:** `Revival-Engineering/krecipes`, owner-supplied archive.
- **Supplied archive:** `krecipes(20261214-032404).zip`.
- **Archive SHA-256:** `5caf49e1cf94b5c8e8a0c061c36cd5c562e74e87168ddea71b64a95ae3a250c8`.
- **Archive size:** `817,925` bytes.
- **Branch / HEAD:** `main` / `c568a0875fc8fc4ed9878484f85d0e447d2a9bdb8e5b16ad940468edead62024` (repository object format `sha256`).
- **Existing working-tree changes:** The supplied archive contains pre-existing KRE-026 documentation modifications and an untracked `AUTH-KRE-0009` record. These are preserved. This diff is incremental against the exact supplied working-tree state, not against `HEAD` alone.
- **Change category:** `DOCUMENTATION` (recording owner-approved product requirements; no application behavior change).
- **Risk level:** `LOW` (documentation-only; no executable or user-data operations).
- **AI capability:** `L0–L2` within this documentation-only scope; no L3 implementation authority.
- **Accepted ADRs:** `NONE`; ADR-0001 through ADR-0004 remain proposed.

## 1. Authorized objective

1. Record the Human Project Owner's approval of Linux-first platform Option A and the remaining NFR proposals.
2. Publish measurable non-functional requirements, a named supported-platform matrix, and observable acceptance-test definitions.
3. Cross-reference the approved baseline from product, architecture, validation, governance, and project-planning documentation without silently changing unresolved functional decisions.
4. Keep KRE-027's dependency open because FR-018 (live MySQL/PostgreSQL adapters) and FR-019 (D-Bus/local automation) remain undecided in the supplied project state.
5. Keep G1, G2, G3, and G4 states unchanged. Do not authorize implementation, builds, tests, merge, or release.

## 2. Permitted files

New files:

- `docs/product/non-functional-requirements.md`
- `docs/product/supported-platforms.md`
- `docs/validation/nfr-acceptance-matrix.md`
- `docs/governance/task-authorizations/AUTH-KRE-0010-KRE-028-nfr-platform-policy.md`

Existing files permitted for scoped documentation edits:

- `README.md`
- `docs/product/functional-parity-spec.md`
- `docs/architecture/target-architecture.md`
- `docs/validation/README.md`
- `docs/governance/unresolved-question-register.md`
- `docs/governance/task-authorizations/README.md`
- `docs/charter.md`
- `docs/roadmap.md`
- `docs/project-management/github-plan.md`
- `docs/releases/versioning-branch-release-strategy.md`

Protected and excluded files include `AGENTS.md`, gate-status and G1 decision records, `.github/project-plan/plan.json`, all AAR/evidence/provenance and rights records, methodology adoption records, ADR decision statuses, upstream/legacy source, application code, build files, dependency manifests, database schemas, test suites, and release configuration.

## 3. Preconditions and permitted activities

- G1 remains `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- The supplied archive and working-tree state are fixed by the hash, size, branch, and HEAD above.
- No G2 decision is a precondition for recording these product requirements; no ADR is accepted and no G2 authority is created by this task.
- Read the exact supplied ZIP, `AGENTS.md`, the KRE-027/KRE-028 plan records, current product/architecture/governance documents, and the KRE-026 working-tree changes already present in the archive.
- Edit only the files listed in Section 2.
- Generate one English unified `.diff` incrementally against the supplied archive working-tree state.
- Run documentation-only validation: `git diff --check`, required-content assertions, local Markdown-link checks, JSON/read-only plan consistency checks, `git apply --check` against an exact disposable copy, patch application, reverse-application check, and a comparison of changed paths.
- Use local shell/container, Git, and Python 3 standard library only. No external service writes or network operations are authorized or required.

### Tools, commands, and tests

- **Tools:** local shell/container, Git, Python 3 standard library.
- **Inspection commands:** `unzip -l`, `unzip -q`, `sha256sum`, `stat`, `git status --short`, `git log -1`, `git rev-parse`, `sed`, `grep`, and `rg`.
- **Patch/validation commands:** `git diff`, `git diff --check`, `git apply --check`, `git apply`, `git apply -R --check`, `python3` assertions and local Markdown-link checks.
- **Permitted tests:** documentation structure, requirement measurability/deferment, cross-document references, and patch-integrity checks only.
- **Not authorized or run:** application tests, builds, GUI/runtime tests, benchmarks, import/export executions, backup/database tests, and platform CI. The acceptance matrix defines future checks; it does not report them as executed.

## 4. Explicit exclusions

This authorization does **not** permit:

- editing `AGENTS.md`, gate definitions, approval policy, or project permissions;
- editing `.github/project-plan/plan.json`, closing/reopening issues, or synchronizing remote GitHub state;
- marking any ADR `ACCEPTED` or changing G1, G2, G3, or G4;
- deciding or retiring FR-018/FR-019, live database adapters, or D-Bus/local automation;
- application source-code, UI, database schema, build-system, dependency, packaging, or CI changes;
- executing applications, scripts, installers, generators, builds, tests, benchmarks, or database utilities;
- installing or resolving dependencies;
- importing, copying, porting, mirroring, publishing, or redistributing legacy source, assets, sample data, or binaries;
- accessing real user recipe databases or personal data;
- contacting upstream maintainers or editing the Revival Methodology repository;
- creating/populating branches, modifying remote issues, committing, merging, tagging, or releasing;
- treating this authorization or KRE-028 as a G2, G3, or G4 authorization.

## 5. Acceptance criteria and outcome

- [x] Record the owner's Option A platform decision and the remaining NFR approval dated `2026-12-14`.
- [x] Name the supported and build-tested platforms and their minimum OS versions.
- [x] Define measurable performance, usability, accessibility, file-location, import-limit, privacy/security, backup/restore, and offline requirements, or mark topics deferred/not decided.
- [x] Define observable PASS conditions for future platform and NFR acceptance tests.
- [x] State that English is required for 1.0 and Russian is the first additional locale, with complete Russian translation deferred.
- [x] State that offline guarantees apply to local SQLite mode only; preserve FR-018/FR-019 as KRE-027 decisions.
- [x] Preserve existing KRE-026 working-tree changes and protected files.
- [x] Keep KRE-027 dependency, issue-status manifest, and all G1–G4 states unchanged.
- [x] Produce an English unified diff and validate it without executing application code or tests.

## 6. Human approval and authority effects

The Human Project Owner explicitly approved Linux-first Option A and the remaining proposals on `2026-12-14`. The project conversation is the approval reference available in the supplied archive; no durable GitHub issue/comment reference was provided. Owner self-identification and the remaining account-verification limitation are recorded in existing governance/evidence documents.

- **NFR/platform requirements:** owner-approved and documented as a product requirements baseline.
- **KRE-027 dependency:** remains open; KRE-027 is `PLANNED` in the supplied `plan.json`, and FR-018/FR-019 remain unresolved. KRE-028 MUST NOT be claimed as fully closed until the dependency is resolved.
- **ADR status:** unchanged; ADR-0001 through ADR-0004 remain `PROPOSED`.
- **G1:** unchanged — `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- **G2:** unchanged — `NOT GRANTED`; this requirements approval is not architecture acceptance.
- **G3:** unchanged — `NOT GRANTED`; no implementation, build, or test work is authorized.
- **G4:** unchanged — `NOT GRANTED`; no merge or release is authorized.
- **Legacy source/assets/data:** no redistribution rights or source-import authority are granted.

## 7. Expiry and revocation

This one-time documentation-only authorization is consumed by delivery of the KRE-028 requirements/platform documentation diff. It grants no standing authority for later tasks. Any application implementation, build, runtime test, benchmark, database operation, CI change, merge, or release requires its own applicable authorization and gate review. The Human Project Owner may revoke or replace this authorization through a recorded governance decision.
