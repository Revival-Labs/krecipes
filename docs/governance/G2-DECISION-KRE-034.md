# KRE-034 — Aggregate G2 Architecture Decision Record

- **Decision date:** `2026-12-14`
- **Decision authority:** Human Project Owner
- **Aggregate outcome:** `A — ACCEPT WITH CONDITIONS`
- **Repository baseline:** `main` at `f27c47a98266fd06d46959575064f3121039e748a760c7398959332d71c99adf`
- **Methodology:** Revival Methodology `0.1.0`, formally adopted under the KRecipes-only commit-only deviation recorded in [the methodology adoption record](methodology-adoption.md)

This is the durable aggregate G2 decision capturing the Human Project Owner's explicit KRE-034 outcomes supplied on `2026-12-14`. It accepts the target architecture and documented requirements subject to the conditions below. It does not authorize implementation, dependency installation, build/test execution, data migration, source import, merge, or release.

## 1. Decision summary

| ADR | Owner outcome | G2 status | Conditions / boundaries |
|---|---|---|---|
| [ADR-0001 — Modern Desktop Stack and Application Architecture](../adr/ADR-0001-modern-desktop-stack-and-application-architecture.md) | `ACCEPT WITH CONDITIONS` | `ACCEPTED WITH CONDITIONS` | Rust + Qt 6 Widgets + CXX-Qt and immutable toolchain proposal accepted. Exact mixed-language integration/platform compatibility remains unverified and requires separately authorized G3 validation. Qt module route and complete dependency/SBOM obligations must be verified before distribution. |
| [ADR-0002 — Local-First Storage and Data Migration](../adr/ADR-0002-local-first-storage-and-data-migration.md) | `ACCEPT WITH CONDITIONS` | `ACCEPTED WITH CONDITIONS` | SQLite-only operational storage, `rusqlite` direction, read-only legacy SQL migration inputs, no D-Bus/local IPC in 0.x, and stated data-safety controls accepted. Exact crate/SQLite versions, delivery mode, physical schema and migration integration remain subject to G3 and dependency review. |
| [ADR-0003 — Functional Parity and Interchange Compatibility](../adr/ADR-0003-functional-parity-and-interchange-compatibility.md) | `ACCEPT` | `ACCEPTED` | Previously recorded Option A — Evidence-bounded Functional Parity reaffirmed at aggregate G2. Native semantic fidelity remains a release blocker; historical runtime/round-trip behavior is not presumed. |
| [ADR-0004 — Versioning, Legacy/Modern Branches and Release Channels](../adr/ADR-0004-versioning-branches-and-release-channels.md) | `ACCEPT WITH CONDITIONS` | `ACCEPTED WITH CONDITIONS` | `main` / conditional `legacy` separation, SemVer and dual tag/release namespaces accepted. GitHub ruleset configuration, branch/tag operations and all releases remain separately gated; the legacy lane remains blocked by rights and import authorization. |

## 2. Cross-ADR resolution

1. **Language and UI:** Rust owns domain/application behavior; Qt 6 Widgets is the desktop presentation layer; CXX-Qt is the narrow bridge. C++17 applies only to native Qt Widgets and bridge code. Accepted proposed pins: Rust `1.100.1`, Qt `6.12.1`, CXX-Qt `0.10.0`, CXX `1.0.176`, CMake `3.31.12`, Ninja `1.13.2`.
2. **Architecture shape:** local-first native desktop modular monolith; no microservices, hosted backend, required KDE Frameworks dependency, or webview replacement in 0.x.
3. **Storage:** SQLite is the only required operational store for Modern 0.x. MySQL/PostgreSQL are eligible only as read-only migration inputs under FR-015. D-Bus and replacement local IPC/API are excluded from 0.x. Application-level database and backup encryption remain deferred; the application must not claim encryption.
4. **Functional compatibility:** ADR-0003 Option A accepted. Native `.kreml` / `.kre` semantic fidelity is a release blocker; external formats retain explicit direction, field-loss and unknown declarations; tests use original synthetic fixtures only. No historical runtime or round-trip success is implied.
5. **Requirements/platform boundary:** owner-approved functional and NFR/platform baselines accepted as requirements inputs. Ubuntu 24.04 LTS x86_64 is the only official 1.0 support target; Debian 12, Windows 11 and macOS 14.4+ remain build-tested only. This is policy, not evidence that any platform build or test passed.
6. **Licensing:** KRE-033 selected `GPL-3.0-or-later` for newly authored Modern application code. For initial Qt Core/Gui/Widgets, use a verified LGPLv3-compatible route; do not assume a GPL-2.0-only route is compatible. Review every direct, transitive, build-time, platform-specific and Qt-bundled component, module/plugin set, Qt SBOM, notices and any LTS entitlement before distribution.
7. **Brand/legacy rights:** the owner selected public use of KRecipes while accepting unresolved trademark risk; no KDE logo/branding or implication of KDE affiliation/endorsement. Legacy source/artwork/data remain blocked under KRE-033 Option A. Clean-room is an engineering control, not a legal safe harbor.
8. **Release model:** modern releases originate from `main` and use `v0.x.x` then `v1.x.x`; any future rights-cleared legacy line would use `legacy-v<verified-upstream-version>` and must never merge into `main`.

## 3. Conditions of acceptance

| ID | Condition | Required evidence / timing | Gate effect |
|---|---|---|---|
| `G2-COND-001` | Validate exact Rust/Qt/CXX-Qt integration and platform matrix. | Separately authorized G3 prototype/build-validation task; record compiler patch versions, runner image identities and results. | No G3 is granted here. |
| `G2-COND-002` | Complete dependency/distribution compatibility review for `GPL-3.0-or-later`, Qt modules and third-party dependencies. | Exact dependency lock/feature graph, Qt module/plugin list, Qt SBOM, SPDX/CycloneDX SBOM, required notices/source/relinking materials and LTS entitlement before any package/public distribution. | Distribution blocked until evidence and applicable G4 review. |
| `G2-COND-003` | Resolve implementation-level storage pins and demonstrate data-safety invariants. | Exact `rusqlite`/SQLite versions/delivery route, schema/migration specs, and separately authorized synthetic tests for transactions, foreign keys, WAL/FULL, backup/restore and failure recovery. | No real user database access or production migration authority. |
| `G2-COND-004` | Verify repository-plan support before changing GitHub protections. | Separate task authorization naming rulesets/settings; confirm current repository plan and GitHub controls before applying. | No ruleset, branch, tag or Release operation is authorized here. |
| `G2-COND-005` | Preserve legacy rights gate. | Resolve path-level rights/provenance for exact material and obtain separate source-import/distribution authorization; then obtain G4 for each release. | No legacy branch creation/population, source import, artwork/sample-data reuse or public legacy publication now. |
| `G2-COND-006` | Preserve KRE-033 Option C brand-risk controls. | Keep independence/non-endorsement notice in primary public product information; obtain qualified trademark advice before registration, commercial branding or high-risk campaigns. | Not trademark clearance; no KDE mark permission. |

These conditions are acceptance boundaries, not permissions to execute the work. Each G3 task must state its exact scope, files, tools, commands, tests and exclusions. G4 remains required for merge and each public release.

## 4. Requirements baseline and unresolved tracking

- The functional reconstruction and NFR/platform documents are accepted requirements inputs. Source-visible claims remain distinct from runtime-unverified behavior; unknown historical behavior is not invented.
- The project plan records KRE-027 as `COMPLETED`, but no matching remote GitHub issue identifier was independently verified. Do not infer the existence or closure of a remote issue solely from the plan entry. FR-018/FR-019 dispositions remain recorded in AUTH-KRE-0014 and ADR-0002.
- The NFR/platform acceptance matrix defines future checks; no application, integration, performance, accessibility, platform or database test was run for this decision.
- Legacy rights `R-001`–`R-012` remain subject to KRE-033. `EVIDENCE-0016` is not a blanket grant.
- Trademark availability for `KRecipes` remains unknown; Option C is owner risk acceptance, not legal clearance.
- `AGENTS.md` records the correct G1 outcome (`ACCEPTED WITH LIMITATIONS`), so its G1 statement agrees with this record and `gate-status.md`. Its separate G2/methodology snapshot is stale. It was not edited because AGENTS Section 12 requires separate explicit permission to modify that governance-controlled file. A dedicated AGENTS reconciliation authorization remains a follow-up before claiming all governance snapshots are synchronized.

## 5. Gate and authorization effects

| Gate | Decision |
|---|---|
| G0 | Unchanged — documentation-only intake and separately scoped authorizations. |
| G1 | Unchanged — `ACCEPTED WITH LIMITATIONS` for the exact static KDE Invent commit/tree only. No runtime, test, rights or full-provenance claim is added. |
| G2 | `ACCEPTED WITH CONDITIONS` under this aggregate decision. |
| G3 | `NOT GRANTED`. No source/app implementation, dependency installation, build, test, runtime execution, database access or production migration is authorized. |
| G4 | `NOT GRANTED`. No commit, merge, package publication, tag, GitHub Release or software release is authorized. |

No upstream source, artwork, generated code, tests, sample recipes, historical databases or private user data was imported or accessed. No external service was operated. The issue or milestone itself is not authorization for a different task.

## 6. Approval provenance

The approval reference is the Human Project Owner's explicit selection of the four ADR outcomes and aggregate Option A — Accept with Conditions in the project conversation dated `2026-12-14`. No durable GitHub issue/comment approval reference was supplied. This record preserves the owner's selected outcomes; it is not a legal opinion or a technical validation result.
