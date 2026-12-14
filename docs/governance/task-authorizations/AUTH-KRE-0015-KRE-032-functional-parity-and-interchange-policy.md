# AUTH-KRE-0015 — KRE-032 Functional Parity and Interchange Compatibility Policy

- **Authorization ID:** `AUTH-KRE-0015`
- **State:** `COMPLETED — ONE-TIME DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-032` — Propose and decide functional parity and interchange compatibility policy (ADR-0003).
- **Authorizing human:** Human Project Owner.
- **Date granted:** `2026-12-14`.
- **Approval reference:** Explicit selection of Option A and approval of the associated recommendations in the project conversation dated `2026-12-14`; no durable GitHub issue/comment reference was supplied.
- **Repository:** `https://github.com/Revival-Labs/krecipes`.
- **Branch / baseline:** `main` at commit `de210d8cf36f1a6e2a9dac54c4f74caafb4a133c31d89c600f0f966518ba1caf`.
- **Archive availability:** The archive referenced in the task was not present in the execution file environment. The patch is therefore based on the exact public `main` commit above, not on an unverified local archive.
- **Change category:** `DOCUMENTATION`.
- **Risk level:** `LOW` (documentation-only; no application, database, fixture payload or user data accessed).
- **AI capability:** `L0–L2` only; no L3 implementation authority.
- **ADR decision:** ADR-0003 individually accepted by the Human Project Owner at G2 on `2026-12-14`; aggregate KRE-034 cross-ADR review remains pending.

## 1. Owner decisions recorded

The Human Project Owner explicitly approved on `2026-12-14`:

1. **Option A — Evidence-bounded Functional Parity** as the compatibility policy for ADR-0003.
2. Native `.kreml` / `.kre` as the highest-fidelity boundary, with native semantic field fidelity a release blocker.
3. MasterCook MX2, Meal-Master, RecipeML and Rezkonv as target import/export formats.
4. Ordinary supported MasterCook MXP and Now You're Cooking Generic as target import-only formats; MXP Generic and Mac variants remain unsupported and must produce actionable errors.
5. CookML deferred and unsupported in Modern 0.x because its historical implementation was not normally exposed through the UI.
6. Plain text, standalone HTML, HTML web book, clipboard and print as output-only paths, not structured interchange formats.
7. Per-format field mapping, explicit known-loss and unknown-field declarations, pre-export loss warnings, and the `LOSS_NONE` / `LOSS_PARTIAL` / `LOSS_METADATA` / `LOSS_MEDIA` / `LOSS_STRUCTURE` / `LOSS_UNKNOWN` taxonomy.
8. Synthetic golden fixtures, semantic field comparison, malformed-input coverage, version/variant declarations and no historical round-trip claims.

This authorization records the ADR-specific G2 decision for ADR-0003 only. It does not close KRE-027, complete the KRE-034 cross-ADR review, or accept ADR-0001, ADR-0002 or ADR-0004.

## 2. Authorized objective and scope

Create original documentation recording the owner-approved compatibility policy, the format support/field-loss matrix, the golden-fixture strategy, deferred/unsupported formats, and the associated requirements/governance cross-references. Record ADR-0003 as accepted for this individual G2 decision while retaining the aggregate architecture review and all implementation/release gates accurately.

### Permitted files

- `docs/adr/ADR-0003-functional-parity-and-interchange-compatibility.md`
- `docs/adr/README.md`
- `docs/formats/compatibility-matrix.md` (new)
- `docs/formats/golden-fixture-strategy.md` (new)
- `docs/product/functional-parity-spec.md`
- `docs/governance/gate-status.md`
- `docs/governance/unresolved-question-register.md`
- `docs/governance/task-authorizations/README.md`
- `docs/governance/task-authorizations/AUTH-KRE-0015-KRE-032-functional-parity-and-interchange-policy.md` (this record)

### Explicit exclusions

This authorization does **not** permit:

- application/source/build/dependency/manifest/schema/test implementation;
- fixture payload creation or execution of any test, parser, importer, exporter, application or legacy binary;
- dependency installation, build, benchmark, runtime or test execution;
- opening, creating, modifying, migrating, backing up or restoring any real or synthetic database;
- access to real user recipe data, credentials, backups or private configuration;
- importing, copying, modifying, mirroring or redistributing upstream source, fixtures, images or other assets;
- changing G1 beyond the already-recorded accepted baseline;
- accepting ADR-0001, ADR-0002 or ADR-0004, completing aggregate KRE-034 G2, closing KRE-027 or changing G3/G4;
- GitHub writes, including issue closure/editing, labels, milestones, branches, rulesets, tags, Releases, pull requests, commits, pushes or merges;
- software publication or release.

## 3. Permitted tools, commands and checks

- Read-only GitHub connector fetches to verify public repository metadata and the exact baseline documents.
- Local shell/container, Git and Python 3 standard library to create original documentation and generate an English unified diff.
- Documentation-only checks: patch syntax/stat inspection, `git diff --check`, `git apply --check` only when run against the exact baseline snapshot, required-content assertions, and relative Markdown-link checks for changed/new documents.
- No dependency installation, build, application/test execution, legacy code execution, database access or external service operation.
- No remote GitHub write operations or changes to remote repository state.

## 4. Acceptance criteria and outcome

- [x] Record the owner's Option A decision and the associated approved format/output scope.
- [x] Define native fidelity as a release blocker without promising byte-identical or historical round-trip behavior.
- [x] Declare every scoped external format's direction, known mapped fields, known omissions/limits and unknowns.
- [x] Distinguish output-only, deferred, unsupported and not-yet-implemented paths.
- [x] Define a synthetic golden-fixture and semantic verification strategy.
- [x] Record the individual G2 decision for ADR-0003 without completing aggregate KRE-034 or changing G3/G4.
- [x] Produce an English unified diff against the exact `main` baseline identified above.
- [x] Perform documentation/patch-format checks; any validation not executable against the exact full working tree must be reported as not run.

## 5. Human approval and gate effects

The owner-approved ADR-0003 decision is `ACCEPTED` at the ADR-specific G2 level. The project-wide architecture decision set remains pending KRE-034 review, including the remaining ADRs and cross-ADR conflicts. KRE-027 remains separately tracked and is not closed or represented as resolved by this record. The pre-decision G2 summary in `AGENTS.md` is intentionally unchanged; its governance-controlled status snapshot requires a separate explicit authorization for modification. This task-specific owner decision is recorded here and in the current gate/ADR records.

- **G1:** unchanged — `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- **G2:** ADR-0003 accepted individually; aggregate KRE-034 G2 remains pending.
- **G3:** unchanged — `NOT GRANTED`; no implementation, fixture execution, database access, dependency installation, build or test is authorized.
- **G4:** unchanged — `NOT GRANTED`; no merge or release is authorized.
- **Real user data:** excluded; no personal recipe data was accessed.
- **Legacy source/assets:** no source import, modification or redistribution authority is granted.

This one-time documentation authorization is consumed by delivery of the KRE-032 diff. It grants no standing authority for later tasks. Each implementation task requires separate G3 authorization; merge and release require G4. The Human Project Owner may revoke or supersede this record through a durable governance decision.
