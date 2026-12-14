# AUTH-KRE-0003 — KRE-013 Test and Historical Project Inventory

- **Authorization ID:** `AUTH-KRE-0003`
- **State:** `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-013 — Inventory tests, fixtures, known issues, and historical project notes`
- **Authorizing human:** Nikolay Iankovich (Human Project Owner self-identified in `docs/governance/intake.md`; supplied GitHub login `NYankovich`; account-to-person linkage is not independently verified)
- **Date granted:** `2026-12-13`
- **Expiry / review condition:** One task only. Authorization is consumed by delivery of KRE-013 documentation; any later execution, fixture-content review, database access, or expanded issue/archive research requires a separate written authorization.
- **AI capability:** `L0–L2` documentation and static investigation only; no `L3` implementation authority.

## Authorized target

- **Repository:** <https://github.com/Revival-Engineering/krecipes>
- **Working-copy baseline:** owner-supplied `krecipes(20261213-160143).zip`; Git `HEAD` `c303fffd5e232fd278850f7a03a71d585514131727621d50353eb36affa5a`, branch `main`; existing dirty and untracked work was preserved.
- **Canonical upstream source:** <https://invent.kde.org/unmaintained/krecipes>
- **Exact upstream baseline:** `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Methodology review pin:** `Revival Methodology 0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`.
- **Accepted ADRs:** `NONE`
- **Change category:** `DOCUMENTATION`
- **Risk level:** `HIGH` — legacy database tests contain an explicit database wipe path; fixture and configuration contents are not inspected.

## Objective and scope

Produce an evidence-backed inventory of the historical test groups, source fixtures, test setup dependencies, destructive/potentially private-data risks, root TODO/BUGS records, changelog and release timeline, release procedure, and issue/archive material available in the owner-supplied files and read-only public repository metadata.

### In scope

- Read `AGENTS.md`, the current Revival documentation records, and the pinned Revival Methodology AAR/Evidence standards.
- Read-only listing and integrity identification of the owner-supplied repository ZIP and preservation 7-Zip archive.
- Static read-only inspection of the owner-supplied preserved upstream bundle and source objects at the pinned KDE Invent commit.
- Read CMake test declarations, test source, fixture names and metadata, root `README`, `TODO`, `BUGS`, `ChangeLog`, `RELEASE-PROCEDURE`, and version/tag metadata.
- Read-only GitHub repository metadata and issue-search query for the public `KDE/krecipes` reference repository.
- Documentation-only edits to the KRE-013 AAR/evidence registers, this authorization register, changelog, and risk register.

### Out of scope

- Executing the KRecipes application, tests, scripts, installers, generators, CMake configuration, builds, database clients, migration/conversion tools, backup/restore tools, or release utilities.
- Installing dependencies, downloading new upstream archives, contacting upstream parties, or querying external bug trackers beyond the stated read-only GitHub repository issue search.
- Opening the recipe-text fixture payloads, image payload, or embedded database configuration values.
- Opening, creating, modifying, migrating, backing up, restoring, or otherwise accessing a real recipe database or personal recipe data.
- Importing source into the Revival repository, redistributing source or fixtures, modifying application/build files, creating commits/branches/PRs, merging, or releasing.
- Changing G0–G4 definitions or gate status, accepting an AAR/ADR, or authorizing any future task.

### Protected areas

- `AGENTS.md`, upstream history/objects, application source, CMake/build configuration, fixture bytes, database resources and schemas, public interfaces, project license/provenance records, and G0–G4 status.

## Preconditions

- [x] G0 documentation-only intake and Human Project Owner self-identification are recorded.
- [x] Current working-copy state and upstream baseline are identified.
- [x] The preservation archive is owner-supplied; its inventory and SHA-256 are recorded in EVIDENCE-0020.
- [x] Recipe-data privacy and destructive database-test risks are explicitly constrained; fixture/config contents are not opened.
- [x] Acceptance criteria and validation checks are defined in the KRE-013 issue and AAR-0005.

## Permitted actions

- **File edits:** documentation-only; new AAR/evidence/authorization files and narrowly scoped updates to their indexes, `CHANGELOG.md`, and risk register.
- **Commands/tools:** archive metadata listing and hashing; read-only Git object inspection of the supplied preserved bundle; read-only Git status/revision checks; text inspection of approved source/documentation files; read-only GitHub repository metadata and issue search.
- **Source object handling:** temporary read-only inspection outside the Revival repository only; no source checkout, publication, or addition to the project repository.
- **Dependency installation:** no.
- **Test/build/database execution:** no.
- **Network access:** read-only access to the pinned Revival Methodology standards and public GitHub repository metadata/issues only; no external bugtracker access or source archive download.
- **Commit creation:** no.
- **Pull request creation:** no.
- **Merge and release:** never delegated to AI.

## Acceptance criteria

- [x] All test groups explicitly listed in the pinned CMake source are categorized and inventoried.
- [x] Fixture names and configuration resource names are recorded without opening potentially sensitive payloads/values.
- [x] All test statuses are `NOT RUN`; no current pass/fail state is invented.
- [x] Database wipe and fixed-output-file side effects are recorded with their evidence and uncertainty.
- [x] Historical TODO/BUGS entries are not represented as current confirmed defects.
- [x] Changelog, version/tag and release-procedure observations distinguish confirmed source records from unknown release outcomes.
- [x] Available issue/archive material and missing ticket/test-result records are described without implying exhaustive history.
- [x] No source/build/test/database/fixture/gate changes are made.

## Required reporting

Deliver an English `.diff` patch and summarize the added AAR/evidence/authorization records, risks, checks performed, unexecuted commands, and unresolved questions. The AAR must remain `DRAFT`; the task must not change governance gate status.

## Human approval and revocation

- **Approver:** Nikolay Iankovich (Human Project Owner as self-identified in the intake record).
- **Approval reference:** Human Project Owner's explicit KRE-013 task request in the project conversation dated `2026-12-13`.
- **Revocation method:** The Human Project Owner may revoke the task-specific authorization by an explicit instruction in the project conversation; any affected activity must stop and this record must be updated to `REVOKED`.
