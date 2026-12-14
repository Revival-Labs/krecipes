# Task Authorization — KRE-072 AGENTS.md Governance Reconciliation

- **Authorization ID:** `AUTH-KRE-0012`
- **State:** `COMPLETED — ONE-TIME DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-072`
- **Authorizing human:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in the existing charter and governance records; independent GitHub account-to-person linkage remains unverified.
- **Date granted:** `2026-12-14` (explicit owner approval of the exact proposal text and one-time authorization)
- **Expiry / review condition:** One-time authorization; expires when the approved KRE-072 diff is delivered, or earlier if revoked. No standing permission is created.
- **AI capability:** `L0–L2` documentation-only; no `L3` implementation authority

+## Authorized target

- Repository: KRecipes Revival repository supplied in the KRE-072 archive
- Branch / working copy: `main`, HEAD `c568a0875fc8fc4ed9878484f85d0e447d2a9bdb8e5b16ad940468edead62024` (SHA-256 object format); existing working-tree changes must be preserved
- Supplied archive: `krecipes(1).zip`
- Archive SHA-256: `4e80bc65c658c669b508fe25a2e9c876412026ce6cb73da542e013166d8ec718`
- Archive size: `848,919` bytes
- Accepted ADRs: `NONE`
- Change category: `DOCUMENTATION`
- Risk level: `MEDIUM` (operational instruction file)
- Exact text proposal: [KRE-072 AGENTS.md reconciliation proposal](../proposals/KRE-072-agents-reconciliation-proposal.md)

## Objective and scope

Prepare and, only after the required approvals below, apply the exact minimal reconciliation of stale G1 and KDE Invent/GitHub `master` statements in `AGENTS.md`.

### In scope — only after this authorization becomes effective

- Replace only the seven current-state bullets at the top of `AGENTS.md` section 3 with the exact seven bullets in proposal section 2.1; preserve the section heading and every following paragraph and bullet unchanged.
- Replace only the first two bullets of `AGENTS.md` section 8 with the exact two bullets in proposal section 2.2; preserve all following bullets unchanged.
- Update the proposal metadata and approval/execution section only to record the approval and result; preserve the exact approved replacement text in proposal sections 2.1 and 2.2 verbatim.
- Update this authorization record from `PROPOSED` to `AUTHORIZED` before editing `AGENTS.md`, then to `COMPLETED` after successful delivery.
- Update this directory's `README.md` to record the authorization and its consumed/completed state.
- Create an English unified `.diff` containing only `AGENTS.md`, this proposal, this authorization record, and this directory's `README.md`.

### Preconditions

- [x] The Human Project Owner explicitly approved the exact text in proposal sections 2.1 and 2.2 on `2026-12-14`.
- [x] The Human Project Owner explicitly granted this dedicated one-time task authorization on `2026-12-14`.
- [x] The approval and authorization were recorded as effective in the repository before editing `AGENTS.md`; the authorization was consumed after the approved edit and checks.
- [x] The supplied working-tree changes were preserved; no unrelated changes were included.

### Out of scope

- Any change to `AGENTS.md` outside section 3 and the first two bullets of section 8.
- Any change to G0/G1/G2/G3/G4 definitions or states.
- Changes to `gate-status.md`, `UPSTREAM.md`, evidence records, AARs, ADRs, project plan, or source provenance.
- Source import, mirroring, redistribution, or rights determination.
- Dependency installation, build, test, script, binary, runtime, or database execution/access.
- Real user recipe data, credentials, or personal data access.
- Remote GitHub writes, issue closure, branch creation, push, merge, or release.

### Protected areas

- All files and paths except the four exact in-scope governance records above.
- All existing user working-tree changes not explicitly listed in scope.
- `.github/project-plan/plan.json`, `gate-status.md`, `UPSTREAM.md`, all evidence, AARs, ADRs, provenance, source, build, dependency, data, and release artifacts.

## Permitted actions

- File edits: After owner approval and the one-time grant were recorded, only the exact edits listed above were permitted; the authorization is now consumed.
- Commands: Read-only inspection; `git diff`; `git diff --check`; `git apply --check` against a disposable copy; SHA-256 calculation; local Markdown-link and text-consistency checks.
- Dependency installation: No.
- Network access: None.
- Test execution: No build, application, script, unit, integration, or runtime tests. Documentation-only static checks are permitted after authorization.
- Commit creation: No.
- Pull request creation: No.
- Merge and release: Never delegated to AI; separately gated by G4.

## Acceptance criteria

- [x] `AGENTS.md` was changed only after exact-text owner approval and this authorization were recorded as effective.
- [x] Only the seven approved current-state bullets in section 3 and the first two bullets in section 8 changed in `AGENTS.md`.
- [x] The result agrees with `gate-status.md`, `UPSTREAM.md`, KRE-017, EVIDENCE-0013, and EVIDENCE-0014.
- [x] All source-import, execution, privacy, authorization, and gate restrictions remain intact.
- [x] A clean English unified `.diff` was produced and passed static patch checks.

## Required reporting

Report the exact changed files, approved text reference, diff/check results, preserved pre-existing changes, and all actions not performed. Record that no gate, rights status, remote GitHub state, branch, merge, or release was changed.

## Human approval and revocation

- **Approver:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in `docs/charter.md`.
- **Approval reference:** Human Project Owner's `A. APPROVE` response on `2026-12-14`, explicitly approving proposal sections 2.1 and 2.2 verbatim and granting the one-time `AUTH-KRE-0012` authorization. No durable GitHub issue/comment reference was supplied.
- **Execution record:** Authorization was marked effective before `AGENTS.md` was edited and marked completed/consumed after the approved changes and static checks were complete.
- **Revocation method:** The Human Project Owner could revoke this one-time authorization through a recorded governance decision before completion; it is now consumed.
