# AUTH-KRE-0006 — KRE-016 Build, Integration, and Verification As-Is Record

- **Authorization ID:** `AUTH-KRE-0006`
- **State:** `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-016 — Produce the build, integration, and verification As-Is Architecture Record`
- **Authorizing human:** Nikolay Iankovich (Human Project Owner self-identified in `docs/governance/intake.md`; supplied GitHub login `NYankovich`; account-to-person linkage is not independently verified)
- **Date granted:** `2026-12-13`
- **Expiry / review condition:** One task only; consumed by delivery of KRE-016 documentation. Any CMake configure, generator/build/test execution, dependency installation, package resolution, release-tool execution, source/build modification, publication, or further recovery experiment requires separate task-specific written human authorization.
- **AI capability:** `L0–L2` documentation and static investigation only; no `L3` implementation authority.

## Authorized target and supplied baseline

- **Repository:** `Revival-Engineering/krecipes` (owner-supplied archive; no GitHub write action authorized).
- **Working copy:** `krecipes(20261213-180144).zip`.
- **Archive SHA-256:** `28c5b6ee678052f16e35282077953742c12d3c5a0839c10d5c48198d16ac0004`.
- **Branch / HEAD:** `main` / `2be70fe8eb8f28484952412c31f41d15dc722fbb501a1671990649764b2ab3bc`.
- **Working-tree context:** the archive contains pre-existing KRE-014/KRE-015 documentation changes in a dirty working tree. They must be preserved and must not be represented as KRE-016 changes.
- **Canonical upstream:** <https://invent.kde.org/unmaintained/krecipes>.
- **Exact upstream baseline:** commit `d67998d70c2544d4d869b636558d9283215757ad`, root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Methodology review pin:** Revival Methodology baseline `0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`, tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e`. The formal adoption state remains as recorded in `docs/governance/methodology-adoption.md`; this task does not claim G1/G2 acceptance.
- **Accepted ADRs:** `NONE`.
- **Change category:** `DOCUMENTATION`.
- **Risk level:** `HIGH` — legacy dependencies, unverified build/test environment, destructive database-test setup, external release tooling, and unresolved source/license constraints are in scope for documentation only.

## Objective and permitted scope

Document the historical build organization, build/runtime/test/release dependency classes, KDE/Qt/database/XML/XSLT/WebKit integrations, CMake target and installation model, README build/test procedure, the 19 source-declared test groups, the historical upstream release procedure, and reproducibility unknowns. Expand existing `AAR-0001` rather than create a duplicate build AAR; add `EVIDENCE-0023` for additional source-backed observations.

### Permitted activities

- Read this `AGENTS.md`, task/issue record, current owner-supplied ZIP, existing AAR/evidence/dependency records, and documentation indexes.
- Read-only retrieval of public source and documentation at the exact immutable KDE Invent baseline. The `KDE/krecipes` GitHub reference copy may be used solely as a transport for the same commit/tree already matched to the canonical capture; no general mirror/history equivalence may be asserted.
- Inspect CMake declarations, README/INSTALL/RELEASE-PROCEDURE text, source tree path inventory, dependency names, install rules, test registrations, and version metadata.
- Edit only the following documentation records: `docs/aar/AAR-0001-build-system-and-dependencies.md`, new `docs/evidence/EVIDENCE-0023-build-integration-packaging-verification.md`, `docs/provenance/dependency-inventory.md`, `docs/provenance/unresolved-build-questions.md`, `docs/releases/README.md`, `docs/validation/README.md`, `docs/aar/README.md`, `docs/evidence/README.md`, `docs/governance/task-authorizations/README.md`, `docs/governance/risk-register.md`, `CHANGELOG.md`, and this authorization record.
- Use read-only file/ZIP inspection, read-only GitHub GET retrieval, and local diff/check operations on a disposable working copy only.

### Prohibited activities

- No CMake configure, generator, compiler, `make`, CTest, test executable, application, script, installer, release tool, package manager, or database client execution.
- No dependency installation, package resolution, build, test, runtime verification, release packaging, upload, publication, or contacting external services.
- No SQL, live database, user recipe data, test payload, embedded DB configuration values, credential, backup, or personal data access.
- No upstream source import/redistribution, source/build configuration change, implementation, migration, merge, release, or GitHub mutation.
- No changes to `AGENTS.md`, project permissions, gate status, or owner-decision fields.

## Acceptance criteria

- The AAR names the exact canonical source commit and root tree.
- Build-time, target link-time, runtime plugin/service, test-only, and external release-tool boundaries are separated.
- CMake targets, generated build helpers, install rules, test declarations, README commands, and historical release steps are linked to immutable evidence.
- Every test group remains `NOT RUN`; there is no claim of a successful build or release.
- Historical documentation is not presented as a verified contemporary procedure.
- CI/package-manifest absence is bounded to the inspected source tree and path inventory.
- Unknown toolchain versions, macro behavior, transitive dependencies, packaging details, and release-tool provenance remain explicit.
- Only documentation changes listed above are included in the delivered diff; pre-existing archive changes are preserved.

## Tools and command boundary

Read-only GitHub connector retrieval at the pinned source commit/tree; Python standard-library ZIP/hash/path operations; filesystem reads/writes restricted to the disposable documentation working copy; and Git diff/check operations against that copy. No repository-provided script, CMake configuration, generator, compiler, test command, installer, SQL client, database, or release utility is permitted.

## Completion and revocation

This one-time authorization is consumed when the KRE-016 documentation diff is delivered. It does not grant standing permission for KRE-018 recovery planning, any build/test/release experiment, source modification, or another task. The Human Project Owner may revoke or supersede it by a recorded decision. G1–G4 and owner-decision fields remain unchanged.
