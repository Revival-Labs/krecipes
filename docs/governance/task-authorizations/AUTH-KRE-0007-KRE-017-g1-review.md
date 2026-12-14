# AUTH-KRE-0007 — KRE-017 As-Is Baseline Consolidation and G1 Review Preparation

- **Authorization ID:** `AUTH-KRE-0007`
- **State:** `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-017 — Consolidate the As-Is baseline and conduct the G1 human review`
- **Authorizing human:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in `docs/governance/intake.md` and `EVIDENCE-0016`; supplied GitHub login `NYankovich` is not independently linked to the person.
- **Date granted:** `2026-12-13` (explicit task request in the project conversation)
- **Expiry / review condition:** One task only; consumed by delivery of the KRE-017 documentation diff. Any further investigation, `AGENTS.md` change, source access beyond existing recorded evidence, runtime/build/test execution, data access, rights decision, import, implementation, merge or release requires separate explicit human authorization and applicable gate.
- **AI capability:** `L0–L2` documentation and static record review only; no `L3` implementation authority.

## Authorized target and supplied baseline

- **Repository:** `Revival-Engineering/krecipes` (owner-supplied archive; no GitHub write action authorized).
- **Working copy:** `krecipes(20261213-182746).zip`.
- **Archive SHA-256:** `64ff4f34e319f646138e07005fb3010fc8ffde6cb190d5eec58662149db52ce5`.
- **Archive size:** `685,743` bytes.
- **Branch / HEAD:** `main` / `2be70fe8eb8f28484952412c31f41d15dc722fbb501a1671990649764b2ab3bc` (repository object format `sha256`).
- **Working-tree context:** The supplied archive contains pre-existing uncommitted KRE-014/KRE-015/KRE-016 documentation changes. Preserve them; the KRE-017 diff must contain only incremental changes from this exact archive.
- **Canonical As-Is baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`; capture `20261213T123713Z`.
- **Methodology review pin:** `0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`, tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e`. Formal adoption remains pending; this authorization does not change it.
- **Accepted ADRs:** `NONE`.
- **Change category:** `DOCUMENTATION`.
- **Risk level:** `HIGH` — the review consolidates material data-loss, privacy, integration, licensing, provenance and reproducibility limits but performs no execution or data access.

## Objective and permitted scope

Prepare a traceable G1 review package covering AAR completeness, evidence coverage, contradictions, unresolved questions, provenance and license limitations, known blind spots and exact source-baseline identity. Present the explicit `ACCEPT`, `ACCEPT WITH LIMITATIONS`, and `REJECT` outcomes for the Human Project Owner. Do not select or record an owner decision on the owner's behalf.

### Permitted files

- `docs/aar/AAR-0001-build-system-and-dependencies.md`
- `docs/aar/AAR-0002-source-tree-and-component-map.md`
- `docs/aar/AAR-0003-data-model-and-persistence.md`
- `docs/aar/AAR-0004-user-workflows-and-import-export-formats.md`
- `docs/aar/AAR-0005-test-and-historical-project-inventory.md`
- `docs/aar/AAR-0006-system-context-and-component-architecture.md`
- `docs/aar/README.md`
- `docs/aar/baseline-index.md` (new)
- `docs/evidence/README.md`
- `docs/evidence/coverage-matrix.md` (new)
- `docs/governance/g1-baseline-review-KRE-017.md` (new)
- `docs/governance/unresolved-question-register.md` (new)
- `docs/governance/task-authorizations/README.md`
- this authorization record
- `docs/governance/risk-register.md`
- `CHANGELOG.md`

`docs/governance/gate-status.md`, `AGENTS.md`, methodology adoption, ADR status, source/build files and all upstream files are protected and must not be changed.

### Permitted activities

- Read this `AGENTS.md`, supplied repository ZIP, current AAR/evidence/governance/provenance/rights/risk documents and linked records already contained in the archive.
- Read-only GitHub connector retrieval of the Revival Methodology AAR, Evidence Register, governance and versioning documents at the exact immutable review-pin commit above.
- Read-only ZIP/hash/path/Markdown inventory using local standard-library utilities.
- Local document edits restricted to the permitted files above in a disposable working copy.
- Local diff generation, Markdown-link checks, whitespace checks, and patch-apply/reverse-apply checks on a disposable verification copy.

## Prohibited activities

- No changes to `AGENTS.md`, G0/G1/G2/G3/G4 definitions or `gate-status.md`, methodology adoption state, accepted-ADR state, owner-decision fields, or rights/redistribution decisions.
- No KRecipes source archaeology beyond existing captured source locators/evidence; no source import, checkout, mirror, history rewrite, or source modification.
- No CMake, generator, compiler, build, installer, test, CTest, app, script, database client, release utility, package manager or dependency resolution execution.
- No dependency installation, network execution by legacy code, contacting upstream maintainers, or external service action other than the pinned methodology read-only document retrieval.
- No SQL, live database, private recipe data, fixture payload, embedded DB configuration value, credential, backup, process listing or personal-data access.
- No legal opinion, source import, public hosting, redistribution, merge, PR, publication or release.

## Acceptance criteria

- [x] All six AARs are indexed and use one exact canonical source commit/tree.
- [x] Every AAR concern maps to existing primary/supporting evidence and the evidence limitations are recorded.
- [x] Historical evidence supersession and the stale `AGENTS.md` source-identity statement remain visible and scope-bounded.
- [x] The unresolved-question register links the existing BQ and rights registers and records runtime, provenance, governance and evidence-quality gaps.
- [x] The G1 decision record provides all three outcomes and leaves selection pending for the Human Project Owner.
- [x] No G1 acceptance or other gate decision is made by the AI.
- [x] Only documentation changes in the permitted scope are included in the delivered diff; pre-existing archive changes are preserved.

## Tools and command boundary

Read-only GitHub GET retrieval at the exact methodology commit; Python standard-library ZIP/hash/path/text processing; filesystem reads/writes restricted to the disposable documentation working copy; and Git diff/check operations against that copy. No repository-provided script, source/build command, database, test fixture, installer, package manager or release tool is permitted.

## Human approval and revocation

- **Approver:** Human Project Owner recorded in the intake/evidence records; the account-to-person link remains unverified.
- **Approval reference:** explicit KRE-017 execution request in the project conversation dated `2026-12-13`; no durable GitHub issue/comment reference is included in the supplied archive.
- **Revocation:** the Human Project Owner may revoke this one-time authorization by an explicit written instruction recorded in the project governance records. Revocation does not alter previously preserved evidence or imply G1 acceptance.
