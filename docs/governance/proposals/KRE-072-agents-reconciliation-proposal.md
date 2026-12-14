# KRE-072 — Proposed AGENTS.md Reconciliation

- **Issue:** `KRE-072`
- **Proposal state:** `APPROVED — APPLIED UNDER AUTH-KRE-0012`
- **Exact-text approval:** `APPROVED` by the Human Project Owner on `2026-12-14` for sections 2.1 and 2.2 verbatim.
- **Task authorization:** `AUTH-KRE-0012` explicitly granted on `2026-12-14`; completed and consumed by this delivery.
- **Target file:** `AGENTS.md`
- **Target sections:** `3. Current project state and authorization`; the first two bullets of `8. KRecipes-specific investigation cautions`
- **Repository baseline:** `main` at `c568a08` (the supplied archive's HEAD)
- **G1 decision:** `ACCEPTED WITH LIMITATIONS` for the one pinned static source commit/tree only
- **G2 / G3 / G4:** `NOT GRANTED`

The Human Project Owner explicitly approved the exact replacement text in sections 2.1 and 2.2 and granted the one-time `AUTH-KRE-0012` authorization on `2026-12-14`. The approved text is applied below without modification. This authorization changes no gate and permits no source import, execution, data access, implementation, merge, or release.

## 1. Line-by-line change proposal

Only the following existing statements are proposed for replacement. All other text in `AGENTS.md`, including the authorization exclusions in section 3, source-handling requirements in section 7, security/data restrictions in section 9, and governance-change rule in section 12, remains unchanged.

| Current location | Current statement | Proposed treatment |
|---|---|---|
| Section 3, current line 34 | `Project status: INTAKE`. | Replace with the first proposed bullet below, matching the recorded project charter and roadmap state. |
| Section 3, current line 35 | `Current authorized scope: documentation-only repository bootstrap and read-only inspection of publicly available upstream information.` | Clarify that the standing G0 scope remains documentation-only and that any additional activity is limited to a separately recorded, one-time task authorization. |
| Section 3, current line 36 | `Current AI capability: L0–L2 within that scope.` | Clarify that L0–L2 is the standing ceiling and that L3 requires separate task-specific authorization. |
| Section 3, current line 37 | `No G1 baseline approval has been granted.` | Replace with the recorded G1 acceptance and identify its exact, bounded baseline. |
| Section 3, current lines 38–40 | `No G2 ADR has been accepted.` / `No G3 implementation authorization exists.` / `No G4 merge or release authorization exists.` | Retain the meaning and make each unapproved state explicit as `NOT GRANTED`. |
| Section 8, current line 105 | The GitHub reference copy's relationship to KDE Invent has not yet been verified. | Replace with the exact captured `master` commit/tree equality confirmed by EVIDENCE-0014, explicitly bounded to that snapshot. |
| Section 8, current line 106 | The GitHub head is not the authoritative baseline; accepted AARs require canonical pin or approved fallback. | Retain KDE Invent as canonical, and state what the snapshot comparison does not prove. The G1 decision is already tied to the canonical pinned commit/tree. |

## 2. Exact proposed replacement text

### 2.1 Replace only the seven current-state bullets at the top of section 3 (current lines 34–40)

Leave the section heading and all following paragraphs/bullets unchanged. Replace only the seven bullets beginning with `Project status` and ending with `No G4 merge or release authorization exists.` with these seven bullets:

```markdown
- Project status: `G1 ACCEPTED WITH LIMITATIONS — TARGET DESIGN PROPOSED; G2/G3/G4 NOT GRANTED`.
- Current standing authorization: documentation-only repository bootstrap and read-only inspection of publicly available upstream information under G0. Any additional task-specific activity is permitted only under a separate, unconsumed Human Project Owner authorization that names its scope; it does not create standing permission.
- Current AI capability: `L0–L2` within the applicable documented scope. `L3` is not a standing capability and requires a separate, task-specific Human Project Owner authorization.
- G1 baseline: `ACCEPTED WITH LIMITATIONS` only for the exact static KDE Invent `refs/heads/master` commit `d67998d70c2544d4d869b636558d9283215757ad` and root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`. This is not runtime or test verification, complete provenance, legal clearance, or permission to import or redistribute source.
- G2: `NOT GRANTED`; no ADR has been accepted.
- G3: `NOT GRANTED`; no implementation authorization exists.
- G4: `NOT GRANTED`; no merge or release authorization exists.
```

### 2.2 Replace only the first two bullets of section 8

```markdown
- The current KDE Applications page links its `Browse source code` action to `https://invent.kde.org/unmaintained/krecipes`. Treat KDE Invent as the canonical source locator. The separate `KDE/krecipes` GitHub repository is a secondary reference copy. EVIDENCE-0014 confirms that, for the captured snapshot only, `refs/heads/master` in both repositories resolves to commit `d67998d70c2544d4d869b636558d9283215757ad` and root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`; the matching root tree establishes the same 615 file paths, modes, and blob-object IDs for that exact `master` tree.
- This snapshot equality does not establish equality of the complete server-side history, all refs across the two repositories, release artifacts, hidden or unreachable objects, Git LFS payloads, external submodule contents, or ownership. EVIDENCE-0013 records the owner-run KDE Invent capture of the 43 refs advertised at capture time and its integrity checks, while also documenting that unadvertised refs/objects, LFS payloads, and separate submodule repositories were not captured. EVIDENCE-0014 limits the GitHub comparison to the exact `master` tree and records unresolved file-level rights. Neither evidence record grants source-import or redistribution permission.
```

## 3. Evidence and rationale

- **KRE-017 / G1 decision:** The Human Project Owner explicitly selected Option B — `ACCEPT WITH LIMITATIONS` on `2026-12-13`. The accepted baseline is the exact static KDE Invent commit/tree named above. The G1 review expressly leaves runtime behavior, tests, broader provenance, legal questions, and execution limitations open. It also records G2, G3, and G4 as not granted. See `docs/governance/g1-baseline-review-KRE-017.md` and `docs/governance/gate-status.md`.
- **EVIDENCE-0013:** Records the owner-run private KDE Invent capture `20261213T123713Z`, symbolic `HEAD` `refs/heads/master`, commit `d67998d70c2544d4d869b636558d9283215757ad`, 43 advertised refs, and bundle integrity checks. It expressly does not establish the existence/identity of hidden or unadvertised refs and unreachable objects, separate submodule contents, LFS payload availability, complete file-level license coverage, or redistribution rights. Its capture manifest did not separately record the root tree SHA; the later tree recomputation/comparison is recorded in EVIDENCE-0014.
- **EVIDENCE-0014:** Records the recomputed KDE Invent root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` and confirms that the captured KDE Invent `master` and GitHub `KDE/krecipes` `master` have the same commit and root tree. The matching root tree establishes identical path, mode, and blob-object entries for the exact 615-file `master` snapshot (650 recursive entries including directories). The evidence explicitly says this is not proof of equivalence for every ref, historical state, hidden object, LFS payload, or external submodule repository. It also records that ownership and many file-level rights remain unresolved.
- **Cross-document consistency:** `docs/governance/gate-status.md`, `docs/charter.md`, `docs/roadmap.md`, `UPSTREAM.md`, and the KRE-017 decision record already carry the bounded G1 result and/or the exact source identity. The proposed replacement makes `AGENTS.md` agree with those records without changing their status.

## 4. Preserved restrictions and non-effects

The proposal does not change:

- any source-import, preservation, license, redistribution, or upstream-history restriction;
- any build, dependency-installation, script-execution, test, runtime, or database restriction;
- any privacy, credential, synthetic-data, or personal-recipe-data restriction;
- task-specific authorization requirements;
- the definition or state of G0, G1, G2, G3, or G4;
- the requirement for separately approved G2 decisions, G3 implementation authorization, and G4 merge/release approval.

No source is imported, no code is executed, no dependencies are installed, no build/tests/runtime/database operations are run, and no remote GitHub writes, branch changes, merges, or releases are performed by this proposal.

## 5. Approval and execution record

- **Exact-text approval:** `APPROVED` on `2026-12-14` by the Human Project Owner. The owner's `A. APPROVE` response explicitly approved the exact replacement blocks in sections 2.1 and 2.2 without changes.
- **Dedicated task authorization:** `AUTH-KRE-0012` was explicitly granted on `2026-12-14`, executed within its one-time documentation-only scope, and marked `COMPLETED — ONE-TIME AUTHORIZATION CONSUMED`.
- **Execution result:** The seven current-state bullets at the top of `AGENTS.md` section 3 and only the first two bullets of section 8 were replaced with the approved text. All other `AGENTS.md` content remains unchanged.
- **Governance result:** G1 remains `ACCEPTED WITH LIMITATIONS` for the one pinned static commit/tree only. G2, G3, and G4 remain `NOT GRANTED`; no gate definition or state was changed.
- **Restrictions:** Source import, execution, data access, implementation, dependency installation, remote GitHub writes, issue closure, merge, and release were not performed or authorized.
