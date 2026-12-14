# Unresolved Question Register — KRE-017 G1 Baseline Review

- **Review package:** `KRE-017`
- **Baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Status:** G1 is accepted with limitations. All technical, runtime, data, build and rights questions remain open unless a linked source register explicitly records another status. This register consolidates questions; it does not authorize investigation beyond `AGENTS.md` or task-specific approvals.
- **Related:** [Baseline Index](../aar/baseline-index.md), [Evidence Coverage Matrix](../evidence/coverage-matrix.md), [G1 review](g1-baseline-review-KRE-017.md), [Risk Register](risk-register.md).

## 1. Build, compatibility, and supply-chain questions

The detailed, source-specific list is maintained in [Unresolved Build-System, Compatibility and Supply-Chain Questions](../provenance/unresolved-build-questions.md). The existing identifiers are retained and are not duplicated or closed by KRE-017.

| Existing IDs | Area | Status | G1 significance |
|---|---|---|---|
| `BQ-001`–`BQ-003` | Compiler family/version, C++ standard, compatible CMake versions | `UNKNOWN` | Build reproducibility cannot be claimed. |
| `BQ-004`–`BQ-009` | KDE4/Qt4 packages, SQL plugins, WebKit/KHTML, XML/XSLT and MIME helper versions | `UNKNOWN` | Exact development/runtime package closure is not established. |
| `BQ-010`–`BQ-011` | External SQL client/server versions and database test environment | `UNKNOWN` | Backup/restore/test compatibility is not established. |
| `BQ-012`–`BQ-013` | Optional NukeDB default and generated-source tool versions | `UNKNOWN` | Build-option and generated-output behavior are not fully reproducible. |
| `BQ-014`–`BQ-016` | Package format, dependency SBOM, supported platforms | `UNKNOWN` | No verified packaging/platform support matrix. |
| `BQ-017` | Immutable release-tool revision, inputs, output checksums/signatures | `UNKNOWN` | Historical release procedure is reference-only. |
| `BQ-018` | Historical CI execution and `KDE4_BUILD_TESTS` macro semantics across test groups | `UNKNOWN` | Source registrations exist; historical or present test execution is not proven. |

## 2. Architecture, data, and runtime questions

| ID | Question / unresolved claim | Current evidence status | Related records / risks | G1 significance |
|---|---|---|---|---|
| `UQ-ARCH-001` | Does the application start and interact with KDE/Qt, databases, filesystem, printing and D-Bus as the static source paths suggest on any preserved target environment? | Source paths `CONFIRMED`; successful runtime behavior `UNKNOWN` | AAR-0001, AAR-0004, AAR-0006; EVIDENCE-0021/0023; RISK-0006 | This baseline is source-level only; do not treat as runtime verified. |
| `UQ-ARCH-002` | Which backend and Qt SQL plugin were selected by any historical installation, and what were its actual database path/server, version, host and configuration? | `UNKNOWN` | AAR-0001/AAR-0003/AAR-0006; EVIDENCE-0015/0018/0021/0022 | Actual deployment topology is not part of the confirmed baseline. |
| `UQ-ARCH-003` | What historical data existed in each database before and after the selected `0.95` migration path, and were `ingredient_weights` rows present? | Migration code drop/recreate sequence `CONFIRMED`; real row presence/loss `UNKNOWN`; loss conditional on rows `INFERRED` | AAR-0003; EVIDENCE-0018; RISK-0009 | This is a material data-preservation risk; no database was accessed. |
| `UQ-ARCH-004` | What historical recovery behavior occurred when migration or restore commands failed, when transactions were incomplete, or when restore was cancelled? | Source ordering/cleanup paths `CONFIRMED`; actual historical outcomes `UNKNOWN` | AAR-0003; EVIDENCE-0018/0022; RISK-0010/0012/0017 | Do not infer operational recovery guarantees from source flow alone. |
| `UQ-ARCH-005` | Who, if anyone, invoked the registered session D-Bus methods; what well-known service name, caller identity, access policy and runtime reachability applied? | XML interface/object registration `CONFIRMED`; client/service/policy/reachability `UNKNOWN` | AAR-0006; EVIDENCE-0021; RISK-0015 | `emptyData()` is a destructive interface in source, but no exploitable path or vulnerability is asserted. |
| `UQ-ARCH-006` | Do the handbook workflows and source UI paths match actual behavior, including shopping-list persistence and calendar/date behavior? | Documentation/source paths `CONFIRMED`; runtime parity `UNKNOWN`; selected documentation/source inconsistencies remain recorded | AAR-0004; EVIDENCE-0019; RISK-0006 | Workflow descriptions must retain `RUNTIME-UNVERIFIED`. |
| `UQ-ARCH-007` | Do importer/exporter dialects preserve all intended fields, native `.kre` archive behavior, photos/sidecars, category limits and database-import fields? | Source mappings/omissions `CONFIRMED`; complete interoperability and round-trip outcome `UNKNOWN` | AAR-0004; EVIDENCE-0019/0020; RISK-0004 | No full-fidelity backup or round-trip guarantee may be inferred. |
| `UQ-ARCH-008` | What test environment, working directory and database targets were historically used, and were fixtures synthetic or personal? | Test sources and destructive setup `CONFIRMED`; configuration values, fixture provenance and historical targets `UNKNOWN` | AAR-0005; EVIDENCE-0020; RISK-0005/0013/0014 | All 19 tests remain `NOT RUN`; do not open fixture/config payloads under current scope. |
| `UQ-ARCH-009` | What are the exact object lifetimes, database/thread interactions, full call/include graph and any other cycles outside the selected source paths? | Selected relationships `CONFIRMED`; complete graph/lifetime/cycle closure `UNKNOWN` | AAR-0002/AAR-0006; EVIDENCE-0017/0021; RISK-0008 | The logical component map is preliminary, not a complete architecture proof. |
| `UQ-ARCH-010` | What user roles and operational roles were formally defined, if any? | “Home cook/recipe keeper” `INFERRED`; formal roles `UNKNOWN` | AAR-0006; EVIDENCE-0001/0021 | Do not convert an inferred persona into a requirements statement. |
| `UQ-ARCH-011` | Which historical TODO/BUGS items remain valid, and what were the final states of external bug tracker tickets? | Captured historical notes `CONFIRMED`; current validity/final states `UNKNOWN` | AAR-0005; EVIDENCE-0020 | Historical notes are not current confirmed defects. |
| `UQ-ARCH-012` | Was a final `2.2.0` release published and was `RELEASE-PROCEDURE` authoritative for the final development snapshot? | Changelog/source version/release instructions `CONFIRMED`; publication and authority `UNKNOWN` | AAR-0001/AAR-0005; EVIDENCE-0011/0020/0023; RISK-0018 | Do not equate source version markers or changelog headings with a published release. |

## 3. Source provenance and baseline boundaries

| ID | Question / limitation | Status | Evidence / record | Consequence |
|---|---|---|---|---|
| `UQ-PROV-001` | Are there KDE Invent refs or objects that were not advertised/reachable during capture, server reflogs, or unreachable objects outside the bundle? | `UNKNOWN` by capture design | EVIDENCE-0012/0013; source manifest | The preserved bundle claim is limited to the 43 advertised refs and reachable objects captured then. |
| `UQ-PROV-002` | Are separate Git LFS payloads or external submodule repository contents required by any captured ref? | `UNKNOWN` outside the inspected `master` tree; no master gitlink/LFS pointer found | EVIDENCE-0013/0014; license inventory | The master tree scan does not prove external payload absence across all refs. |
| `UQ-PROV-003` | Did canonical KDE Invent `master` move after capture `20261213T123713Z`, and what current refs/history exist now? | `UNKNOWN` after capture; no fresh canonical ref comparison in KRE-017 | EVIDENCE-0013/0014; UPSTREAM.md | AARs remain pinned to the captured revision, not a claim about a later moving head. |
| `UQ-PROV-004` | Do SourceForge/Debian archives or any other historical release artifacts match a KDE Invent tag/tree or contain distinct source/assets? | `UNKNOWN` | EVIDENCE-0009/0011/0020; AAR-0005 | Release archive metadata is not artifact identity or provenance equivalence. |
| `UQ-PROV-005` | Is the exact historical `git://anongit.kde.org/krecipes` URL redirected to the recorded canonical path? | `UNKNOWN` | EVIDENCE-0003/0010; UPSTREAM.md | Do not assert the KRecipes-specific redirect target. |

## 4. File-level rights and attribution questions

The authoritative, path-specific open list remains [Unresolved Rights and Attribution Questions](../provenance/unresolved-rights.md). All IDs below remain open as recorded there. This consolidation does not resolve them.

| Existing ID | Material | Status | Baseline-review consequence |
|---|---|---|---|
| `R-001` | Scope of KDE catalogue `GPL-2.0+` label across all paths | `UNKNOWN` beyond explicit file notices | No blanket project-wide license conclusion. |
| `R-002` | Four `libkdepim` files: GNU Library GPL v2-or-later header versus bundled LGPL 2.1 text | Header wording `CONFIRMED`; exact mapping `UNKNOWN` | Preserve both notices; legal/rights review still needed before redistribution. |
| `R-003` | Two API-v2 design headers without file-level license/copyright | `UNKNOWN` | File-level disposition needed before import/re-host. |
| `R-004` | Two generated Qt UI files without notices and missing `.ui` origin | `UNKNOWN` | Do not inherit a neighbouring file license by assumption. |
| `R-005` | Manual FDL notice expansion/version/scope and image relationship | Marker `CONFIRMED`; scope `UNKNOWN` | Recover authoritative entity/notice definitions and review embedded artwork. |
| `R-006` | Authorship/rightsholder provenance for 127 icons/images | Upstream rights `UNKNOWN`; project working treatment recorded | Owner-directed `GPL-2.0-or-later` treatment is not an upstream grant or redistribution approval. |
| `R-007` | Historical USDA-style dataset origin/release and license | Some origin `INFERRED`; exact origin/license `UNKNOWN` | Do not apply current FoodData Central terms without proving dataset identity. |
| `R-008` | Sample recipe authorship and reuse terms | `UNKNOWN` | Keep sample data out of public re-hosting absent resolution. |
| `R-009` | Root docs, design, layouts, MIME, shell helpers and other resources' origins/terms | `UNKNOWN` where no path notice exists | Require path-specific review or approved exclusion. |
| `R-010` | Importer attribution/contact inconsistencies and missing tags | Gap/inconsistency observed; correct attribution `UNKNOWN` | Preserve original notices; do not silently correct. |
| `R-011` | External dependency versions, transitive licenses/notices | `UNKNOWN` | Requires a resolved dependency/SBOM review for a concrete profile. |
| `R-012` | License material across other refs, LFS and external submodules | `UNKNOWN` outside captured `master` | Current file-level review is not an all-refs rights audit. |

## 5. Governance and evidence-quality questions

| ID | Question / contradiction | Status | Evidence / record | Required treatment |
|---|---|---|---|---|
| `UQ-GOV-001` | Will the Human Project Owner formally adopt Revival Methodology `0.1.0` at the pinned commit, and how should the missing release-tag requirement in `VERSIONING.md` be reconciled with `README.md` allowing a tag or commit? | `UNKNOWN` / pending decision | EVIDENCE-0008; methodology-adoption.md | Continue to describe the methodology as a review pin only; do not mark formally adopted. |
| `UQ-GOV-002` | `AGENTS.md` §8 still says the KDE Invent/GitHub relationship is unverified, while EVIDENCE-0014 confirms exact `master` commit/tree equality for the captured snapshot. | `CONTRADICTED` for the exact snapshot relationship statement; broader refs remain `UNKNOWN` | AGENTS.md; EVIDENCE-0013/0014; UPSTREAM.md | Do not edit `AGENTS.md` under KRE-017; its change requires separate explicit owner approval under §12. Reconcile narrowly under KRE-072. |
| `UQ-GOV-003` | `AGENTS.md` §2 says methodology use depends on formal adoption while §4 says to follow the “adopted” lifecycle; the adoption record says adoption remains pending. | `CONTRADICTED` / policy wording ambiguity | AGENTS.md; methodology-adoption.md; EVIDENCE-0008 | Use AGENTS.md and the immutable method review pin without claiming formal adoption; owner clarification or separate edit is needed. |
| `UQ-GOV-004` | Do earlier evidence entries fully identify the capture person/tool and precise immutable locations required by the pinned Evidence Register standard? | `UNKNOWN` for missing retrospective attribution | EVIDENCE-0001–0007, EVIDENCE-0010/0011; methodology-adoption.md; coverage matrix | Do not invent historical attribution; keep gaps explicit or add separately supported addenda. |
| `UQ-GOV-005` | Is the supplied GitHub login independently linked to the recorded self-identified Human Project Owner? | `UNKNOWN` externally; owner self-identification `CONFIRMED` as recorded | EVIDENCE-0016; intake.md | Do not infer identity from account metadata; the owner decision must be explicitly recorded. |
| `UQ-GOV-006` | Which explicit G1 outcome and limitations did the Human Project Owner select? | `RESOLVED — ACCEPT WITH LIMITATIONS` | KRE-017 G1 review record; gate-status.md | Option B recorded 2026-12-13. This resolves the decision question only; all underlying technical/rights unknowns remain open. |
| `UQ-GOV-007` | `AGENTS.md` §3 still says the project is in INTAKE and that G1 is not granted, while the recorded owner decision now accepts G1 with limitations. | `CONTRADICTED` pending authorized instruction update | `AGENTS.md`; KRE-017 G1 decision; `gate-status.md` | The explicit owner decision governs G1 status, but `AGENTS.md` must remain unchanged until its own explicit edit authorization; reconcile narrowly under KRE-072. |

## 6. Contradictions retained for human review

1. **Canonical-source statement in `AGENTS.md`:** the statement that the reference-copy relationship is unverified is stale for the exact captured `master` commit/tree. It remains correct that full refs/history and external payload equivalence are unverified. KRE-017 does not edit the governance instruction file.
2. **Historical evidence wording:** early GitHub/canonical records (EVIDENCE-0002/0004/0005/0006/0007) are historical snapshots of what had not yet been compared. EVIDENCE-0013/0014 later supersede those unknowns only for the exact captured `master` snapshot; earlier evidence is retained, not rewritten.
3. **Format interpretation:** AAR-0004 retains the conflicting Rezkonv `QUELLE` comment/behavior interpretation as unresolved; neither side is silently selected.
4. **D-Bus return contract:** AAR-0006 records the interface declaration for `currentDatabase()` alongside the source implementation returning an empty string. The implementation is the observed code; the declared semantic expectation is not fulfilled by that implementation.
5. **Architecture boundary:** any interpretation of the UI/database/import/export directories as independently deployed services is contradicted by the static-library build topology and in-process references.

No contradiction above is converted into a guessed resolution. The relevant claims remain `CONTRADICTED` or `UNKNOWN` in their AAR/evidence context.

## 7. Target reconstruction decisions and remaining blockers

The Human Project Owner has selected the strategic direction: reconstruct the evidence-backed KRecipes user-facing capability set as a clean-room modern desktop application, while retaining a separately gated legacy line. This closes the strategic choice between no-change/recovery/modernization for roadmap planning; it does not close individual unknowns or accept the target architecture.

| Area | Remaining condition | Planned disposition |
|---|---|---|
| Methodology formal adoption | Commit-only pin versus release-tag wording inconsistency remains unresolved. | `KRE-026`: owner chooses an observed published tag or a documented project-specific deviation; no invented tag. |
| Modern technology stack | Qt 6/C++20/Widgets/CMake/SQLite recommendation is still `PROPOSED`. | `KRE-030`–`KRE-034`: ADR review and G2 decision. |
| Functional scope/platform matrix | Handbook/source provide documented capabilities, but no founder interview or runtime characterization exists. | `KRE-027`–`KRE-028`: owner-approved requirements and measurable NFRs. KRE-027 must explicitly decide the historical MySQL/PostgreSQL operational adapters and D-Bus compatibility surface; neither is silently removed or assumed to be actively used. |
| Legacy source/assets/data rights | `R-001`–`R-012` remain open; owner-directed image treatment is not independent upstream rights evidence. | `KRE-033`, KRE-035 and KRE-073–074: clean-room rules, branch reservation and the fail-closed legacy release lane. The modern core may proceed independently after G2/G3; `legacy` branch population/publication remains blocked until separate rights and import approval. |
| Modern data schema/migration | Historical database versions and real data are unknown. | `KRE-031`, KRE-040–042, KRE-057–058: new schema, synthetic tests and read-only migration design. |
| External formats | Dialect compatibility and historical round-trip behavior were not run. | `KRE-032`, KRE-053–058: per-format mapping and golden fixtures. |
| Implementation authority | G3 remains not granted. | Each implementation issue receives a separate task-specific G3 authorization after G2. |
| Public releases | No new software release has been built or approved. | KRE-063–070 and G4; legacy distribution has an additional rights gate. |
