# AUTH-KRE-0004 — KRE-014 System Context and Component As-Is AAR

- **Authorization ID:** `AUTH-KRE-0004`
- **State:** `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-014 — Produce the system-context and component As-Is Architecture Record`
- **Authorizing human:** Nikolay Iankovich (Human Project Owner self-identified in `docs/governance/intake.md`; supplied GitHub login `NYankovich`; account-to-person linkage is not independently verified).
- **Date granted:** `2026-12-13`.
- **Expiry / review condition:** One task only; consumed by delivery of KRE-014 documentation. Any later runtime inspection, broader source analysis, D-Bus invocation, application execution, or implementation requires a new task-specific authorization.
- **AI capability:** `L0–L2` documentation and static investigation only; no `L3` implementation authority.

## Authorized target

- **Repository:** <https://github.com/Revival-Engineering/krecipes>.
- **Working copy:** owner-supplied `krecipes(20261213-170013).zip`; branch `main`; baseline commit `2be70fe8eb8f28484952412c31f41d15dc722fbb501a1671990649764b2ab3bc`; working-tree base tree `5d13314f44f75a7145935d3c7c1abbbac41f795a04ba860d08198075c79c9610`.
- **Supplied archive SHA-256:** `3826ff4c40fd039cdbc5214151a0fa48f54e83428ca436c55cafe6760af39b60`.
- **Canonical upstream:** <https://invent.kde.org/unmaintained/krecipes>.
- **Exact upstream baseline:** `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Methodology review pin:** Revival Methodology `0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`.
- **Accepted ADRs:** `NONE`.
- **Change category:** `DOCUMENTATION`.
- **Risk level:** `MEDIUM` — system-context documentation exposes an unreviewed session D-Bus interface including `emptyData()`; external callers and access policy remain unknown.

## Objective and scope

Produce a source- and evidence-backed As-Is description of the KRecipes system boundary, users/external actors, executable entry points, logical components, source-supported relationships, external interfaces and runtime-unverified interactions at the pinned KDE Invent baseline.

### In scope

- Read `AGENTS.md`, the supplied current project documentation, AAR-0001 through AAR-0005, relevant evidence and governance records.
- Read public source/documentation files at the exact pinned commit through the read-only GitHub connector, using the previously recorded commit/tree identity match to the canonical KDE Invent capture.
- Produce `AAR-0006` and `EVIDENCE-0021` with context/component diagrams, actor classification, source links, claim states and unresolved questions.
- Update the AAR, Evidence, and authorization registers, `CHANGELOG.md`, and risk register to point to the new records and capture the D-Bus interface uncertainty.
- Deliver a documentation-only unified diff against the supplied archive baseline.

### Out of scope

- Running the application, source code, scripts, installers, generators, CMake, builds, tests, SQL, database tools, converter, D-Bus calls, or print workflows.
- Opening or modifying any database, recipe collection, credentials, fixture payload, embedded DB configuration payload, or private data.
- Creating a new source capture, importing/mirroring/re-hosting source or release artifacts, or changing the canonical baseline.
- Changing source, build files, dependency versions, database schemas, data formats, public interfaces, or application behavior.
- Designing a target architecture, choosing replacement technologies, creating an ADR, accepting any AAR, changing G1–G4, merging, or releasing.

### Protected areas

- All upstream source, build, test, fixture, data, and release files.
- `AGENTS.md`, `UPSTREAM.md`, source manifests, source history, and prior evidence/AAR content except for additive links in the designated registries.
- Gate status, project permissions, methodology adoption status, and accepted-decision records.

## Preconditions and constraints

- G0 documentation-only intake and Human Project Owner identity are recorded in the existing intake record.
- G1 remains `NOT GRANTED`; this authorization approves an AAR draft, not baseline acceptance.
- Canonical source commit/tree are already pinned by the owner preservation capture; no new capture is authorized.
- Recipe collections may contain personal data. No database or fixture/config payload may be opened.
- No accepted ADR is required to describe the current system; no ADR is created.

## Permitted actions

- **File edits:** only `docs/aar/AAR-0006-system-context-and-component-architecture.md`, `docs/evidence/EVIDENCE-0021-system-context-and-runtime-entrypoints.md`, this authorization record, `docs/aar/README.md`, `docs/evidence/README.md`, `docs/governance/task-authorizations/README.md`, `docs/governance/risk-register.md`, and `CHANGELOG.md`.
- **Commands:** local archive listing/extraction, read-only Git metadata/status inspection, documentation editing, diff generation, and documentation/diff-only validation. No project build/test or legacy commands.
- **Network access:** read-only public GitHub source retrieval at the exact immutable commit; no calls to external application services and no legacy-code network activity.
- **Dependency installation:** `NO`.
- **Application/source/script/build/test/database/D-Bus/print execution:** `NO`.
- **Commit creation:** `NO`.
- **Pull request creation:** `NO`.
- **Merge and release:** `NO`; never delegated to AI.

## Acceptance criteria

- [x] AAR identifies the exact canonical baseline commit and tree.
- [x] Primary users and external actors are classified as confirmed, inferred, or unknown.
- [x] Each material component and relationship is linked to immutable evidence.
- [x] Source/build groupings are not misrepresented as separately deployed services.
- [x] D-Bus, database, filesystem, external tool, and print interfaces are described with runtime uncertainties visible.
- [x] Historical observations are distinguished from inference and runtime-unverified behavior.
- [x] No target-state architecture is presented as As-Is.
- [x] Only the documentation files listed above are changed; no gate status is modified.

## Required reporting

Deliver the English unified diff; list changed paths, immutable evidence, validation results, unexecuted runtime/build/test checks, unresolved questions and gate status. The authorization is consumed on delivery. The owner may revoke an unconsumed authorization by a written instruction in the project conversation; after delivery, future work requires a new record.

## Human approval

- **Approver:** Nikolay Iankovich (`NYankovich`; self-identified Human Project Owner as recorded in the intake record).
- **Approval reference:** direct written request to execute KRE-014 in the project conversation dated `2026-12-13`.
- **Account verification:** GitHub login/account-to-person linkage is not independently verified; see the intake and methodology-adoption records.
