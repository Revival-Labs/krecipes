# AUTH-KRE-0005 — KRE-015 Data and Persistence As-Is Architecture Record

- **Authorization ID:** `AUTH-KRE-0005`
- **State:** `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-015 — Produce the data and persistence As-Is Architecture Record`
- **Authorizing human:** Nikolay Iankovich (Human Project Owner self-identified in `docs/governance/intake.md`; supplied GitHub login `NYankovich`; account-to-person linkage is not independently verified).
- **Date granted:** `2026-12-13`.
- **Expiry / review condition:** One task only; consumed by delivery of KRE-015 documentation. Any later database access, restore/migration execution, credential/process inspection, build/test execution, broader source archaeology or implementation requires a new task-specific written authorization.
- **AI capability:** `L0–L2` documentation and static investigation only; no `L3` implementation authority.

## Authorized target

- **Repository:** <https://github.com/Revival-Engineering/krecipes>.
- **Working copy:** owner-supplied `krecipes(20261213-172216).zip`; branch `main`; base commit `2be70fe8eb8f28484952412c31f41d15dc722fbb501a1671990649764b2ab3bc`; working-tree base tree `5d13314f44f75a7145935d3c7c1abbbac41f795a04ba860d08198075c79c9610`.
- **Supplied archive SHA-256:** `0fb016784c36cca03f8591af982bef700be62b5890e022a91d3b65bddfd8b143`.
- **Pre-existing working-tree changes:** 5 modified tracked files and 3 untracked KRE-014 files were present at intake; all are preserved and are not overwritten or included as changes from this task unless listed below.
- **Canonical upstream:** <https://invent.kde.org/unmaintained/krecipes>.
- **Exact upstream baseline:** `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Methodology review pin:** Revival Methodology `0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`.
- **Accepted ADRs:** `NONE`.
- **Change category:** `DOCUMENTATION`.
- **Risk level:** `HIGH` — the review concerns potentially personal recipe content, database credentials, backups and a source-confirmed destructive restore path; no such live data or secrets are in scope.

## Objective and scope

Complete the KRE-011 data-model/persistence investigation as the KRE-015 As-Is record, consolidating the domain model, 21-table schema inventory, engine-specific DDL, backend adapters, database initialization, seed/USDA paths, migration/versioning, transaction behavior, backup/restore, SQLite 2-to-3 conversion, data classification and unresolved ownership/privacy boundaries.

### In scope

- Read `AGENTS.md`, the owner-supplied current repository ZIP, `UPSTREAM.md`, source manifest, the current KRE-011 AAR/evidence, existing schema inventory, risk register, methodology adoption record and task-authorization records.
- Read-only retrieval of public source files at the exact immutable KDE Invent baseline. The `KDE/krecipes` GitHub reference copy may be used solely as a transport for this exact commit/tree already matched to the owner-captured canonical KDE Invent snapshot; no equivalence claim is made for other refs/history.
- Static inspection of recipe/domain model, `RecipeDB`, `QSqlRecipeDB`, SQLite/MySQL/PostgreSQL adapters, DDL and migrations, setup/initialization paths, backup/restore orchestration and SQLite conversion code.
- Expand the existing `AAR-0003` in place so the KRE-011 and KRE-015 findings remain one traceable As-Is record; add a separate `EVIDENCE-0022` for supplementary observations.
- Update only the documentation/evidence/authorization indexes, risk register and changelog listed below.
- Deliver a documentation-only unified diff against this exact supplied ZIP while preserving its prior dirty and untracked work.

### Out of scope

- Opening, querying, creating, modifying, migrating, backing up, restoring, converting or otherwise accessing any real database or recipe collection.
- Reading any live `krecipesrc`, password, database credentials, user data, seed SQL payload, USDA data payload, backup dump, SQLite database file or conversion artifact.
- Running KRecipes, SQL clients, database drivers/servers, backup/restore commands, converters, scripts, CMake, builds, tests, generators or release tooling.
- Installing dependencies, downloading new source archives, contacting upstream maintainers, querying external bug trackers, or using the private preservation bundle as a source to copy files into this repository.
- Changing application source, build files, schema, data formats, public interfaces, dependencies, configuration, source history, or any non-documentation artifact.
- Creating commits, branches, pull requests, merging, releasing, accepting an AAR/ADR, or changing G0–G4.
- Selecting target-state architecture, recommending a replacement database/framework or designing migration code.

### Protected areas

- `AGENTS.md`, all upstream source/build/test/data files, schemas, fixtures, private preservation artifacts, credentials, personal recipe data and source history.
- Existing AAR/evidence findings except for additive KRE-015 updates and cross-links; methodology adoption and G0–G4 gate status.
- All files not explicitly listed in Permitted file edits.

## Preconditions and constraints

- [x] Human Project Owner identity and G0 documentation-only intake are recorded.
- [x] Exact canonical source commit/tree are pinned by the owner capture and recorded in `UPSTREAM.md` and `source-manifest.md`.
- [x] The current archive baseline, Git branch/head/tree and pre-existing dirty/untracked paths are recorded above.
- [x] No G1 baseline acceptance or G2/G3/G4 authority is granted or needed for a descriptive draft.
- [x] Recipe content, rating/rater fields, author references, backups and conversion files are treated as potentially personal/private data.
- [x] Synthetic data is the default requirement for any future testing; sanitized real data needs separate written approval and a documented handling plan.

## Permitted actions

- **File edits:** only `docs/aar/AAR-0003-data-model-and-persistence.md`, `docs/evidence/EVIDENCE-0022-data-ownership-and-persistence-lifecycle.md`, `docs/aar/README.md`, `docs/evidence/README.md`, `docs/governance/task-authorizations/README.md`, this authorization record, `docs/governance/risk-register.md`, and `CHANGELOG.md`.
- **Commands/tools:** archive listing/extraction and hashing; read-only Git status/revision/tree inspection; text inspection of approved project documentation; read-only GitHub source retrieval at the immutable baseline; diff creation and documentation/diff-only validation.
- **Network access:** read-only pinned public GitHub source retrieval and read-only access to the pinned Revival Methodology standards; no external application/database services, external bug trackers or upstream contact.
- **Dependency installation:** `NO`.
- **Application/source/script/build/test/database/SQL/backup/restore/converter/process-list execution:** `NO`.
- **Commit creation:** `NO`.
- **Pull request creation:** `NO`.
- **Merge and release:** `NO`; never delegated to AI.

## Acceptance criteria

- [x] AAR identifies exact canonical commit/tree and keeps `DRAFT` state.
- [x] All 21 schema tables and application-level entity relationships remain linked to source evidence.
- [x] SQLite, MySQL and PostgreSQL DDL, connection and migration differences are described with source anchors.
- [x] Data initialization, locale seed fallback, optional USDA path, backup/restore and SQLite 2-to-3 conversion are traced separately.
- [x] Restore's target-emptying sequence and GUI warning are both recorded; cancellation behavior is source-confirmed without claiming a runtime result.
- [x] Personal-data classes, credential/configuration exposure points, unknown ownership/access controls and synthetic-data requirements are explicit.
- [x] Migration/restore/round-trip/engine compatibility guarantees are not inferred.
- [x] Material claims use `CONFIRMED`, `INFERRED`, `HYPOTHESIS`, `UNKNOWN` or `CONTRADICTED` distinctly and link to immutable evidence.
- [x] No source, build, schema, user data, secret or G0–G4 status is changed.
- [x] The patch contains only the permitted documentation paths as incremental changes over the supplied archive.

## Required reporting

Deliver the English unified diff; list changed paths, supplementary evidence and risks, validation results, unexecuted database/runtime/build/test checks, unresolved questions and gate status. The authorization is consumed on delivery. The owner may revoke it by explicit written instruction before delivery; after consumption, later work requires a new authorization.

## Human approval

- **Approver:** Nikolay Iankovich (`NYankovich`; Human Project Owner self-identified and recorded in the intake record; account-to-person linkage is not independently verified).
- **Approval reference:** direct written Human Project Owner request to execute KRE-015 in this project conversation on `2026-12-13`.
