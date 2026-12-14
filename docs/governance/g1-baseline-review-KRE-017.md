# KRE-017 — G1 As-Is Baseline Review

- **Record ID:** `G1-REVIEW-KRE-017`
- **Record type:** Governance review summary and proposed human decision record
- **Issue:** `KRE-017 — Consolidate the As-Is baseline and conduct the G1 human review`
- **Review state:** `ACCEPTED WITH LIMITATIONS — HUMAN PROJECT OWNER DECISION RECORDED`
- **Project:** KRecipes Revival
- **Prepared:** `2026-12-13`
- **Human reviewer / approver:** Nikolay Iankovich (`NYankovich`; self-identified Human Project Owner; GitHub account-to-person linkage not independently verified). Approval: Explicit written owner approval in the project conversation dated `2026-12-13`; this repository record is the durable decision record. No external GitHub comment URL was supplied.
- **Canonical As-Is source:** KDE Invent <https://invent.kde.org/unmaintained/krecipes>
- **Baseline commit/tree:** `d67998d70c2544d4d869b636558d9283215757ad` / `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Methodology review pin:** `0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`; formal adoption remains pending.
- **Companion records:** [Baseline Index](../aar/baseline-index.md), [Evidence Coverage Matrix](../evidence/coverage-matrix.md), [Unresolved Question Register](unresolved-question-register.md), [Gate Status](gate-status.md).

## 1. Purpose and authority boundary

This record consolidates the AAR set, maps its claims to immutable evidence, retains contradictions and unknowns, and presents an explicit G1 decision for the Human Project Owner. It is not an AI acceptance, an ADR, a legal conclusion, or an authorization to execute or modify the legacy software.

The Revival Methodology G1 review requires the owner or a delegated human reviewer to review the AAR set, evidence coverage, important unknowns, contradictions and baseline source revision. The baseline may be accepted with gaps when the gaps are explicit and their impact is understood. AI systems cannot perform or substitute for that human decision.

**Current result:** the Human Project Owner explicitly selected **Option B — ACCEPT WITH LIMITATIONS** on `2026-12-13`. G1 is `ACCEPTED WITH LIMITATIONS` for the exact static source baseline identified below. All declared unknowns, contradictions, legal questions and execution limitations remain open. G2, G3 and G4 remain `NOT GRANTED`.

## 2. Reviewed baseline identity

The six AARs use one canonical source revision:

| Field | Reviewed value | Assessment |
|---|---|---|
| Canonical project/source | KDE Invent `unmaintained/krecipes` | `CONFIRMED` as the KDE-linked official source locator. |
| Captured ref | `refs/heads/master` | `CONFIRMED` in owner capture record for capture time. |
| Commit | `d67998d70c2544d4d869b636558d9283215757ad` | `CONFIRMED` in EVIDENCE-0013. |
| Root tree | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` | `CONFIRMED` by recomputation/recorded tree evidence. |
| Capture | `20261213T123713Z` | `CONFIRMED` in EVIDENCE-0013. |
| Preserved advertised refs | 43 (12 branches, 27 tags, 4 backup refs) | `CONFIRMED` within the advertised-ref capture scope. |
| Private bundle | SHA-256 `16061652ed3cc0c2d5046c1eb6536ff67b12a72ba437bca00827434e0409396c` | `CONFIRMED` as recorded in the preservation manifest/evidence. |
| GitHub reference copy | Same `master` commit and root tree for the exact snapshot | `CONFIRMED` by EVIDENCE-0014; not an all-refs/history equivalence claim. |

The source capture is private and is not present in this Revival repository. The AARs describe the captured `master` tree, not every historical ref, hidden object, SourceForge/Debian archive, LFS payload or external submodule. The source is not imported, mirrored or relicensed by this review.

## 3. AAR completeness and evidence assessment

| AAR | Scope / evidence traceability | Required-status and metadata review | Outstanding limitations | Review conclusion |
|---|---|---|---|---|
| AAR-0001 | Build, dependency and verification claims link to EVIDENCE-0015/0023 and supporting source records. | Required metadata is present; status is `ACCEPTED`. | No build/test/package/release execution; compiler/package/CI/release-tool questions remain open. | Adequate as a static build/dependency description with explicit unknowns. |
| AAR-0002 | Source map and component relationships link to EVIDENCE-0017 and source-pinned supporting records. | KRE-017 adds explicit stable ID, concern, project, author, dates and reviewer-pending metadata; status is `ACCEPTED`. | Preliminary selected source map, not full call/include graph; logical component classification remains partly inferred. | Adequate as a bounded source-tree/component map, not runtime architecture proof. |
| AAR-0003 | Model, schema, migration and data lifecycle claims link to EVIDENCE-0018/0022. | Required metadata is present; status is `ACCEPTED`. | No database/config/credential/data payload inspected; source-visible loss paths do not prove any real collection was affected. | Adequate as source-level data/persistence description with high-impact unknowns explicit. |
| AAR-0004 | Workflow, dispatch, mapping and format-loss claims link to EVIDENCE-0019. | Required metadata is present; status is `ACCEPTED`. | UI and format behavior untested; no round-trip guarantee; Rezkonv `QUELLE` interpretation remains unresolved. | Adequate as source/documentation workflow map, not an accepted behavioral specification. |
| AAR-0005 | 19 test groups, fixtures, side effects and historical notes link to EVIDENCE-0020/0023. | Required metadata is present; status is `ACCEPTED`. | All tests `NOT RUN`; fixture contents/configuration values not opened; external CI and ticket outcomes unknown. | Adequate as a test-source and history inventory only. |
| AAR-0006 | System boundary, entry points and external interfaces link to EVIDENCE-0021 plus related evidence. | Required metadata is present; status is `ACCEPTED`. | Runtime reachability, active backend, D-Bus clients/policy and live interactions unknown; several claims explicitly contradicted by implementation/build declarations. | Adequate as a source-supported context and component description with caveats. |

All six records identify the same canonical commit/tree. All six are `ACCEPTED` as bounded static descriptions under Option B; their claim classifications and limitations are unchanged. Material architecture descriptions have evidence links and the records retain claim status vocabulary; inferred personas/logical groupings are not restated as facts. See the [coverage matrix](../evidence/coverage-matrix.md) for the claim-by-claim evidence map.

## 4. Evidence coverage and quality

**Coverage conclusion:** every AAR concern has at least one dedicated source-inspection evidence record: EVIDENCE-0015/0023 (build), EVIDENCE-0017 (source tree), EVIDENCE-0018/0022 (data/persistence), EVIDENCE-0019 (workflows), EVIDENCE-0020 (tests/history), and EVIDENCE-0021 (system context). The cross-cutting source-identity, capture, tree and license records are EVIDENCE-0001/0002/0006/0007/0009/0013/0014/0016.

**Evidence-quality limitations:**

- EVIDENCE-0013/0014 support exact source capture/tree identity and the `master` comparison, but do not cover hidden refs, unreachable objects, external LFS payloads, external submodule contents, or every release artifact.
- Early evidence entries EVIDENCE-0001–0007 do not consistently record the responsible capture person/tool and/or a precise immutable source locator. EVIDENCE-0010/0011 also have incomplete top-level capture attribution. Missing attribution remains `UNKNOWN`; it is not retroactively invented.
- Mutable catalogue/archive pages are recorded with their observed dates and URLs; not every web observation has an archived snapshot/checksum.
- Evidence proves source declarations and documented historical instructions, not that any build, test, runtime action, database migration, backup/restore, print path or interchange format succeeded.
- A source-level claim may be `CONFIRMED` while its live operational effect remains `UNKNOWN`; inferred consequences and risk scenarios are not recorded incidents.

## 5. Contradictions and superseded observations

| Item | Finding | G1 handling |
|---|---|---|
| `AGENTS.md` §8 lines 105–106 | Says GitHub-reference relationship to KDE Invent is unverified. EVIDENCE-0014 later confirms identical `master` commit/tree for the captured snapshot. | `CONTRADICTED` for that exact snapshot statement. Broader refs/history remain `UNKNOWN`. The instruction file is not changed by KRE-017; separate explicit approval is required by `AGENTS.md` §12. |
| EVIDENCE-0002/0004/0005/0006/0007 | Early observations say canonical relation was not yet checked or remained unknown. | Historically accurate at original observation time; superseded by EVIDENCE-0013/0014 only for the exact `master` snapshot. Preserve the records as historical evidence. |
| AAR-0004 Rezkonv `QUELLE` | Exporter comment and source behavior/documentation are inconsistent in the current record. | Keep `CONTRADICTED`/unresolved; do not select a meaning without additional evidence. |
| AAR-0006 D-Bus `currentDatabase()` | XML declares a string result while the inspected implementation returns an empty string. | Declaration is confirmed; implementation behavior is confirmed at source level; the intended external meaning is not fulfilled/established. |
| AAR-0006 process boundary | Any claim that source directories are independently deployed services conflicts with `krecipescommon` static linking and in-process references. | Treat independent-service interpretation as `CONTRADICTED`. |
| Methodology use | `AGENTS.md` references the “adopted” lifecycle while formal adoption remains pending and the pin record preserves a README/VERSIONING wording discrepancy. | Do not claim formal adoption; retain the immutable pin as review reference pending owner decision. |

No conflict is silently reconciled by changing upstream-derived findings. The stale `AGENTS.md` wording remains a governance issue because this task excludes changes to `AGENTS.md` and `AGENTS.md` §12 requires separate explicit approval for governance-instruction changes.

## 6. Material limitations and risk exposure

1. **Runtime/build verification:** no CMake configure, generator, compiler, build, install, test executable, CTest, application startup or print workflow was run. All 19 test groups in AAR-0005 remain `NOT RUN`. No current platform compatibility is claimed.
2. **Data preservation:** source code shows destructive restore behavior and a `0.95` migration path that drops/recreates `ingredient_weights` without a visible row-copy step. Actual historical database contents and incidents remain unknown. High risks `RISK-0004`, `RISK-0009`, `RISK-0010`, `RISK-0012`, `RISK-0013`, and `RISK-0017` remain open.
3. **Privacy/security:** actual recipe databases, fixtures, embedded DB configurations, passwords, process lists and user data were not opened. MySQL command argument construction and D-Bus `emptyData()` interface remain source-confirmed concerns with host-specific exposure/reachability unknown. See `RISK-0005`, `RISK-0015`, `RISK-0016`.
4. **Rights:** explicit software notices are inventoried, but manual FDL scope, asset authorship, sample recipes, historical datasets, generated files, attribution and dependency licenses remain unresolved. The owner-directed image working treatment is not an upstream rights grant. No import or redistribution permission exists. See `RISK-0001` and `R-001`–`R-012`.
5. **Historical provenance:** capture completeness is bounded to advertised refs; history/release archives and external payloads are not exhaustively equivalent. The external release tool is not pinned and release output provenance is unknown (`RISK-0018`).
6. **Governance:** methodology formal adoption is pending. The GitHub account-to-person link is not independently verified; owner identity is recorded through direct self-identification. G2/G3/G4 remain unapproved.

The complete register is [Unresolved Question Register](unresolved-question-register.md). The G1 decision resolves only which acceptance outcome the owner selected. It does not close technical, runtime, provenance, licensing, data-safety or implementation-readiness questions; those remain in the register and the redesigned roadmap.

## 7. G1 readiness assessment

**Assessment:** `ACCEPTED WITH LIMITATIONS — STATIC SOURCE BASELINE ONLY`.

The source-level As-Is description is accepted as the reference for product-scope and architecture planning within the stated boundary. The unresolved items do not all invalidate a static source baseline, but they prevent interpreting it as runtime-verified, buildable, legally cleared, fully historically complete, or ready for implementation/redistribution. The Human Project Owner explicitly determined that these limitations are acceptable for the bounded planning purpose; they remain binding and do not become resolved facts.

### Original recommendation (retained for audit history)

Before the owner decision was recorded, the preparer recommended `ACCEPT WITH LIMITATIONS`. The Human Project Owner subsequently selected this same outcome on `2026-12-13`; the recommendation has been superseded by the explicit human decision in section 8. The rationale was (a) one pinned canonical commit/tree across all six AARs, (b) dedicated evidence for each AAR concern, and (c) explicit recording of gaps, contradictions, rights questions and execution exclusions.

Suggested acceptance limitations:

- Accept only the captured KDE Invent `master` source snapshot identified by the exact commit/tree above.
- Treat every AAR as a static source/documentation description; do not interpret it as runtime verification, a passed build/test record, or a full behavioral specification.
- Keep all 19 test groups `NOT RUN`; do not infer historical success.
- Keep all unresolved rights and third-party material questions open; no source import, public hosting, redistribution, sublicensing or release is approved.
- Do not generalize exact `master` tree equality to all refs, full history, hidden objects, release archives, LFS payloads or submodule contents.
- Preserve the unresolved/contradicted claims and the stale `AGENTS.md` statements until separately authorized reconciliation under [KRE-072](../../.github/project-plan/plan.json).
- G1 acceptance does not approve any ADR, architecture choice, source modification, dependency installation, build/test/runtime work, database access, migration, implementation, merge or release. G2/G3/G4 remain separate gates.

## 8. Proposed G1 decision record — Human Project Owner only

The following decision section records the Human Project Owner's explicit selection. The original options are retained for auditability; only Option B is selected.

### Option A — ACCEPT

Accept the six AARs as an adequate As-Is baseline at the exact KDE Invent `master` commit/tree in section 2. The recorded unknowns and evidence limitations are accepted as part of the bounded baseline. This outcome would set G1 to accepted only after the owner records the decision. It would not approve G2/G3/G4 or any execution, implementation, import or redistribution.

### Option B — ACCEPT WITH LIMITATIONS (recommended)

Accept the six AARs only as a **static, source-revision-scoped baseline**, subject to every limitation in section 7. All rights, runtime, compatibility, provenance and test questions stay open. Any later work remains subject to the applicable ADR, task authorization and gate. This outcome would set G1 to accepted-with-limitations only after the owner records the decision.

### Option C — REJECT

Do not accept the current baseline. Leave G1 `NOT GRANTED` and identify which source-identity, evidence-coverage, contradiction or scope concern must be corrected before resubmission. Existing AARs remain `IN_REVIEW` or return to `DRAFT` only through a recorded human review outcome; no automated rejection is recorded here.

### Human decision — completed

- **Decision:** `ACCEPT WITH LIMITATIONS`
- **Selected option:** `B`
- **Decision date:** `2026-12-13`
- **Human Project Owner rationale:** The six AARs form a coherent, traceable description of the preserved source revision and are adequate to define a clean-room reconstruction scope. Runtime/build/test, historical deployment, legal-rights and full-history gaps are accepted as explicit limitations rather than treated as facts.
- **Accepted limitations / required conditions:** All limitations in section 7 remain binding. The baseline does not grant source-import, redistribution, implementation, execution, migration, merge or release permission.
- **Approver:** Human Project Owner Nikolay Iankovich (`NYankovich`, self-identified; external account-to-person linkage not independently verified).
- **Approval reference:** Explicit written owner instruction in the project conversation dated `2026-12-13`; this section is the durable repository record. No external GitHub comment URL was supplied.

The decision above is based on the Human Project Owner's explicit written approval. It supersedes the earlier `NOT GRANTED` state in the original intake-era instruction snapshot for G1 only; `AGENTS.md` is not rewritten. This decision does not change G2, G3, or G4.

## 9. Review completion and next actions

The Human Project Owner has selected Option B and the AAR/gate records have been updated consistently in this change set. The G1 review is complete for the bounded static baseline. The following limitations continue to apply:

- `docs/governance/gate-status.md` records `G1 — ACCEPTED WITH LIMITATIONS`.
- All six AARs are `ACCEPTED` within the bounded static-source scope.
- No ADR is accepted (`G2 — NOT GRANTED`).
- No implementation task is authorized (`G3 — NOT GRANTED`).
- No merge or release is authorized (`G4 — NOT GRANTED`).
- The KRE-017 task authorization is documentation-only and consumed by this review preparation.

## 10. Decision implementation note

The G1 decision changes the acceptance status of the six As-Is records and `gate-status.md`; `UQ-GOV-006` records which outcome was selected. It does not resolve technical or legal entries in `unresolved-question-register.md`, `unresolved-rights.md`, or `unresolved-build-questions.md`. The stale wording in `AGENTS.md` is preserved because that file requires separate approval for governance-instruction changes. The accepted baseline is used to write an independently authored target specification; it is not permission to copy upstream implementation or assets.
