# AUTH-KRE-0016 — KRE-034 Aggregate G2 Decision and Documentation

- **Authorization ID:** `AUTH-KRE-0016`
- **State:** `COMPLETED — ONE-TIME DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-034` — Accept the modern target architecture ADR set at G2
- **Authorizing human:** Human Project Owner
- **Date granted:** `2026-12-14`
- **Approval reference:** Explicit owner selection in the project conversation dated `2026-12-14`: ADR-0001 `ACCEPT WITH CONDITIONS`; ADR-0002 `ACCEPT WITH CONDITIONS`; ADR-0003 `ACCEPT`; ADR-0004 `ACCEPT WITH CONDITIONS`; aggregate G2 Option A — `ACCEPT WITH CONDITIONS`.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / baseline:** `main` at `f27c47a98266fd06d46959575064f3121039e748a760c7398959332d71c99adf`
- **Archive availability:** No current repository archive was present in the execution file environment. The patch is therefore based on the exact public `main` baseline above.
- **Change category:** `DOCUMENTATION / GOVERNANCE DECISION RECORD`
- **Risk level:** `MEDIUM`
- **AI capability:** `L0–L2`; no G3 implementation authority

## 1. Owner decisions recorded

The Human Project Owner explicitly selected on `2026-12-14`:

1. ADR-0001 — `ACCEPT WITH CONDITIONS`.
2. ADR-0002 — `ACCEPT WITH CONDITIONS`.
3. ADR-0003 — `ACCEPT`.
4. ADR-0004 — `ACCEPT WITH CONDITIONS`.
5. Aggregate KRE-034 outcome — Option A, `ACCEPT WITH CONDITIONS`.

The durable decision and conditions are recorded in [G2-DECISION-KRE-034.md](../G2-DECISION-KRE-034.md).

## 2. Authorized objective and permitted files

Create the aggregate G2 decision record and update directly affected architecture, requirements, gate-status, ADR index, roadmap, charter, methodology comparison, authorization register and machine-readable plan documents. Produce an English unified diff.

Permitted files:

- `docs/governance/G2-DECISION-KRE-034.md` (new)
- this authorization record (new)
- `docs/governance/gate-status.md`
- `docs/governance/task-authorizations/README.md`
- `docs/adr/ADR-0001-modern-desktop-stack-and-application-architecture.md`
- `docs/adr/ADR-0002-local-first-storage-and-data-migration.md`
- `docs/adr/ADR-0003-functional-parity-and-interchange-compatibility.md`
- `docs/adr/ADR-0004-versioning-branches-and-release-channels.md`
- `docs/adr/README.md`
- `docs/architecture/target-architecture.md`
- `docs/product/functional-parity-spec.md`
- `docs/product/non-functional-requirements.md`
- `docs/product/supported-platforms.md`
- `docs/releases/versioning-branch-release-strategy.md`
- `docs/charter.md`
- `docs/roadmap.md`
- `docs/governance/methodology-adoption.md`
- `docs/project-management/github-plan.md`
- `README.md`
- `.github/project-plan/plan.json`

`AGENTS.md` is excluded. Its Section 12 requires separate explicit permission to edit governance-controlled instructions. Its G1 statement already agrees with the accepted G1 outcome; its G2/methodology snapshot needs a separately authorized follow-up.

## 3. Permitted tools and checks

- Read-only GitHub connector fetches for repository, branch, issue/project-plan metadata and listed documents.
- Local shell/container, Git and Python standard library to create/inspect the English unified diff.
- Documentation-only checks: exact replacement-count assertions, JSON validation, required-content assertions, changed-file allowlist and trailing-whitespace checks.
- No dependency installation, app/build/test execution, database access, user-data inspection or external service operation.
- No remote GitHub writes.

## 4. Explicit exclusions

This authorization does **not** permit:

- any edit to `AGENTS.md`;
- source import, legacy source/artwork/sample-data reuse or redistribution;
- application, build, dependency, manifest, schema, API or test implementation;
- dependency installation, Cargo/CMake/Ninja invocation, build or test execution;
- opening, creating, modifying, migrating, backing up or restoring any real or synthetic database;
- access to real user recipe data, credentials, backups or private configuration;
- live MySQL/PostgreSQL/D-Bus or other external-service operation;
- changing GitHub Issues, labels, milestones, branch protection/rulesets, branches, tags, Releases, pull requests, commits or pushes;
- merge, package publication, software release, or granting G3/G4 authority.

## 5. Acceptance criteria and outcome

- [x] Record all four explicit ADR outcomes and aggregate Option A decision.
- [x] Create the durable G2 decision record and condition tracker.
- [x] Update the four ADRs and index only to their explicitly approved outcomes.
- [x] Reconcile G2 status snapshots in directly affected documentation; keep G1 unchanged.
- [x] Preserve legacy rights blocks and KRE-033 Option C trademark-risk statement.
- [x] Keep G3/G4 `NOT GRANTED`.
- [x] Update the machine-readable plan away from the superseded C++20 recommendation.
- [x] Produce an English unified diff against the exact public `main` baseline.
- [x] Do not edit `AGENTS.md`; record the separate governance-file follow-up.

## 6. Human approval and gate effects

The Human Project Owner's selected aggregate G2 outcomes are the approval reference. This one-time authorization is consumed by documentation delivery and grants no standing authority. G1 remains `ACCEPTED WITH LIMITATIONS`; G2 is `ACCEPTED WITH CONDITIONS`; G3/G4 remain `NOT GRANTED`.

No remote GitHub writes, issue closures, branches, rulesets, tags, commits, pushes, merges or releases were performed.
