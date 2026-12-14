# AUTH-KRE-0001 — KRE-004 Read-Only Source-Lineage Comparison

- **Authorization ID:** `AUTH-KRE-0001`
- **State:** `AUTHORIZED`
- **Issue / task:** `KRE-004 — Compare official and secondary source histories`
- **Authorizing human:** Nikolay Iankovich (self-identified Human Project Owner; GitHub login `NYankovich` supplied by the owner; account-to-person linkage not independently verified)
- **Date granted:** `2026-12-13`
- **Expiry / review condition:** Authorization ends when KRE-004 documentation is delivered, or immediately before any proposed activity requiring source/archive download, clone, mirror, execution, or broader scope.
- **AI capability:** `L0–L2` only; no `L3` implementation authority.

## Authorized target

- **Repository:** <https://github.com/Revival-Engineering/krecipes>
- **Branch / working copy:** `main` is configured in the supplied repository metadata, but the supplied archive has no resolvable `HEAD` commit (`No commits yet on main`). Working-copy baseline: `krecipes(3).zip`, SHA-256 `cf156f2c9db6364c4fb10c6778c2af0f82c82d5251d842aa3385478ab511666e`.
- **Accepted ADRs:** `NONE`
- **Change category:** `DOCUMENTATION`
- **Risk level:** `LOW`

## Objective and scope

Produce an evidence-backed comparison of the official KDE Invent source locator, the KDE GitHub reference copy, historical anongit references, and relevant public release/archive metadata. Do not select or promote a canonical source revision without direct evidence and a separate human decision.

### In scope

- Read public GitHub repository, branch, tag, commit, compare, and tree metadata through read-only API requests.
- Read public KDE, SourceForge, Debian, and historical KDE infrastructure announcement pages.
- Compare immutable commit/tree identifiers, ancestry counts, recursive tree entries, ref names, archive version labels, timestamps, and published size metadata.
- Record gaps for inaccessible refs, archive digests, LFS objects, and source-content equivalence.
- Update only project documentation and provenance records: `UPSTREAM.md`, intake/task-authorization records, Evidence Register, investigation index/report, and the relevant risk-register evidence links.

### Out of scope

- Cloning, mirroring, bundling, or checking out any upstream repository.
- Downloading source archives, binaries, or other release artifacts; computing archive digests from downloaded upstream content.
- Importing, modifying, or redistributing KRecipes source or third-party material.
- Running source code, scripts, installers, generators, build configuration, builds, or tests.
- Installing dependencies, migrating data, accessing recipe databases, or processing personal data.
- Contacting KDE, SourceForge maintainers, original contributors, or other upstream parties.
- Changing governance gate status, selecting a canonical baseline, accepting an AAR/ADR, merging, or releasing.

### Protected areas

- All upstream source files and their history.
- Git refs, branches, tags, commits, and repository configuration in the supplied working copy.
- Application code, build files, dependency metadata, database schemas, data formats, and public interfaces.
- G0–G4 gate definitions and status.

## Preconditions

- [x] G0 documentation-only intake is recorded in `docs/governance/intake.md`.
- [x] Human Project Owner self-identification is recorded in the intake record; GitHub login `NYankovich` is supplied by the owner; account-to-person linkage remains independently unverified.
- [x] The supplied archive is identified by SHA-256 above; its `main` branch has no resolvable `HEAD` commit.
- [x] No upstream source archive is downloaded or captured.
- [x] Acceptance criteria and validation checks are defined below.

## Permitted actions

- **File edits:** yes, documentation-only and limited to the paths listed under In Scope.
- **Commands:** local archive listing/hash calculation and read-only Git status/revision inspection only; no project scripts or code execution.
- **Tools / network:** public web pages and read-only public repository APIs only; no authenticated upstream access, no Git transport, and no archive download.
- **Dependency installation:** no.
- **Test/build execution:** no.
- **Commit creation:** no.
- **Pull request creation:** no.
- **Merge and release:** never delegated to AI.

## Acceptance criteria

- [ ] Every compared source is identified by an immutable commit/tree ref or a stable public archive locator and available metadata.
- [ ] Commit ancestry, branch/tag names, tree comparisons, archive/version metadata, and redirect uncertainty are recorded.
- [ ] Similarities, divergences, missing refs, and unknowns remain explicitly distinguished.
- [ ] The proposed canonical source and fallback candidates are presented without silent selection.
- [ ] No upstream source bytes are downloaded, cloned, mirrored, executed, or redistributed.

## Required reporting

Deliver a source-lineage comparison report, update `UPSTREAM.md`, add immutable Evidence Register entries, record exact API/page URLs and observation date, state the reproducible metadata-comparison method, and identify all incomplete comparisons.

## Human approval and revocation

- **Approver:** Nikolay Iankovich (self-identified Human Project Owner; GitHub login `NYankovich` supplied by the owner; account-to-person linkage not independently verified).
- **Approval reference:** KRE-004 request and owner self-identification in the project conversation dated `2026-12-13`.
- **Revocation method:** The Human Project Owner may revoke this authorization by an explicit instruction in the project conversation; all in-scope activity must then stop and this record must be marked `REVOKED`.
