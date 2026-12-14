# AUTH-KRE-0011 — KRE-029 Branch and Dual Release Policy Documentation

- **Authorization ID:** `AUTH-KRE-0011`
- **State:** `EXECUTED — ONE-TIME DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-029` — Approve the legacy/modern branch and dual GitHub Release policy.
- **Authorizing human:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in the existing intake and evidence records; independent GitHub account-to-person verification remains unresolved.
- **Date granted:** `2026-12-14` (owner instruction to execute KRE-029 in the current conversation).
- **Owner decision:** Select branch-protection Option A — Balanced. This selects the documented proposal; it does not grant G2, G3, G4 or permission to configure GitHub.
- **Approval reference:** Human Project Owner's instruction to execute KRE-029 and explicit selection `A. Balanced` on `2026-12-14`. No durable GitHub issue/comment reference is present in the supplied archive.
- **Repository:** `Revival-Engineering/krecipes`, owner-supplied archive.
- **Supplied archive:** `krecipes.zip`.
- **Archive SHA-256:** `a9aa06ec6e4f5323bda42f7e74ad9a0bc28ddd7dc0613fddf0e79876a91b9d02`.
- **Archive size:** `841,572` bytes.
- **Branch / HEAD:** `main` / `c568a0875fc8fc4ed9878484f85d0e447d2a9bdb8e5b16ad940468edead62024` (repository object format `sha256`).
- **Existing working-tree changes:** The supplied archive contains pre-existing KRE-026/KRE-028 documentation changes, including edits to `docs/releases/versioning-branch-release-strategy.md`. They are preserved. The delivered diff is incremental against the exact supplied archive working-tree state, not against `HEAD` alone.
- **Change category:** `DOCUMENTATION` (branch/version/release policy records only; no software behavior change).
- **Risk level:** `LOW` (documentation-only; no source execution, personal data or external-service writes).
- **AI capability:** `L0–L2` within this one-time documentation scope; no L3 implementation authority.
- **Accepted ADRs:** `NONE`; ADR-0004 remains `PROPOSED` pending KRE-034 G2.

## 1. Authorized objective

1. Record the Human Project Owner's selection of branch-protection Option A (Balanced) as a proposed target-state policy.
2. Make the `main`/`legacy` separation, modern and legacy tag namespaces, release naming and no-merge rule explicit.
3. Record the fail-closed Legacy rights fallback and the independent G4 gate for every public release.
4. Keep ADR-0004 `PROPOSED` until KRE-034; keep G1, G2, G3 and G4 states unchanged.
5. Produce one English unified `.diff` against the supplied archive working-tree state and validate documentation/patch integrity only.

## 2. Permitted files

New file:

- `docs/governance/task-authorizations/AUTH-KRE-0011-KRE-029-branch-release-policy.md`

Existing files permitted for scoped documentation edits:

- `docs/releases/versioning-branch-release-strategy.md`
- `docs/releases/README.md`
- `docs/adr/ADR-0004-versioning-branches-and-release-channels.md`
- `docs/governance/task-authorizations/README.md`

Protected and excluded files include `AGENTS.md`, `docs/governance/gate-status.md`, G1 decision records, `.github/project-plan/plan.json`, all AAR/evidence/provenance and rights records, methodology adoption records, unrelated ADRs, upstream/legacy source, application code, build files, dependency manifests, database schemas, test suites, and release configuration.

## 3. Preconditions and permitted activities

- G1 remains `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- The owner instructed that preceding issues be treated as fulfilled for this task's sequencing. This instruction does not rewrite project-plan status records; `plan.json` remains untouched.
- G2 remains `NOT GRANTED`; ADR-0004 must remain `PROPOSED` pending KRE-034.
- G3 remains `NOT GRANTED`; this authorization covers documentation only, not implementation.
- G4 remains `NOT GRANTED`; no merge or release is authorized.
- Legacy path-level rights clearance and import/distribution authorization remain absent; no Legacy branch, tag or artifact may be created or published.
- The supplied archive and working-tree state are fixed by the hash, size, branch and HEAD above.
- Read the exact supplied archive, `AGENTS.md`, KRE-029/KRE-034 plan entries, current release/ADR/governance documents and official GitHub Rulesets documentation.
- Edit only the files listed in Section 2.

### Tools, commands, and tests

- **Tools:** local shell/container, Git, Python 3 standard library; read-only web access to official GitHub documentation only.
- **Inspection commands:** `unzip -l`, `unzip -q`, `sha256sum`, `stat`, `git status --short --branch`, `git log -1`, `git rev-parse`, `sed`, `grep`, and `rg`.
- **Patch/validation commands:** `git diff --check`, required-content assertions, local Markdown-link checks, `git apply --check` against an exact disposable copy, patch application, reverse-application check, and changed-path comparison.
- **Permitted checks:** document structure, branch/tag naming separation, explicit release source mapping, G4/rights-gate wording, local references and patch integrity.
- **Not authorized or run:** GitHub settings/API writes, branch creation, tag creation, Release creation, application tests, builds, GUI/runtime tests, import/export executions, benchmarks, data migration, dependency installation, commit, merge or release.

## 4. Explicit exclusions

This authorization does **not** permit:

- editing `AGENTS.md`, gate definitions, approval policy or project permissions;
- editing `.github/project-plan/plan.json`, closing/reopening issues, or synchronizing remote GitHub state;
- marking ADR-0004 `ACCEPTED` or changing G1, G2, G3 or G4;
- treating the selected Balanced proposal as accepted architecture or live GitHub configuration;
- configuring GitHub rulesets, branch protection, Actions, secrets, environments or release workflows;
- creating/populating `main` or `legacy`, creating tags, creating/uploading Releases or publishing announcements;
- application source-code, UI, database schema, build-system, dependency, packaging, CI or test-suite changes;
- executing applications, scripts, installers, generators, builds, tests, benchmarks or database utilities;
- importing, copying, porting, mirroring, publishing or redistributing legacy source, assets, sample data or binaries;
- accessing real user recipe databases or personal data;
- contacting upstream maintainers, external service operation, commit creation, merge or release;
- treating this authorization or KRE-029 as a G2, G3 or G4 authorization.

## 5. Acceptance criteria and outcome

- [x] Record the owner's selection of branch-protection Option A (Balanced), while retaining the `PROPOSED` status pending G2.
- [x] State that modern releases target `main` and use `v0.x.x`, then `v1.x.x`.
- [x] State that Legacy tags use `legacy-v<exact-upstream-version>` and Legacy releases require rights/provenance clearance.
- [x] Define distinct release titles and disjoint tag namespaces.
- [x] Define one independent PR approval, selected CI checks, stale-approval dismissal, resolved conversations, force-push/deletion protection and no routine bypass actors for `main`.
- [x] Keep `legacy` uncreated until rights/import clearance; make it read-only after authorized import and prohibit cross-line merges.
- [x] Define a no-publication fallback when rights are not cleared.
- [x] Keep every public release independently G4-gated; preserve separate G2/G3/G4 states.
- [x] Preserve pre-existing working-tree changes and protected files.
- [x] Produce and validate an English unified diff without executing application code or tests.

## 6. Human approval and authority effects

The Human Project Owner selected Option A (Balanced) on `2026-12-14`. That selection is recorded as the chosen branch-protection proposal, not as G2 acceptance or live enforcement. The detailed target-state mechanics remain `PROPOSED` until the owner records the KRE-034 G2 decision. The owner self-identification and remaining account-verification limitation are recorded in existing governance/evidence documents.

- **KRE-029 documentation proposal:** owner-selected Option A and documented; the mechanics remain `PROPOSED` pending G2.
- **ADR-0004:** unchanged status — `PROPOSED`.
- **G1:** unchanged — `ACCEPTED WITH LIMITATIONS`.
- **G2:** unchanged — `NOT GRANTED`.
- **G3:** unchanged — `NOT GRANTED`; no implementation is authorized.
- **G4:** unchanged — `NOT GRANTED`; no merge or release is authorized.
- **Legacy source/assets/data:** no redistribution rights or source-import authority are granted.
- **GitHub settings:** no rulesets or remote repository settings were created or changed.

## 7. Expiry and revocation

This one-time documentation-only authorization is consumed by delivery of the KRE-029 policy diff. It grants no standing authority for later tasks. Any GitHub ruleset configuration, implementation, branch creation, import, build, runtime test, CI change, merge, or release requires its own applicable authorization and gate review. The Human Project Owner may revoke or replace this authorization through a recorded governance decision.
