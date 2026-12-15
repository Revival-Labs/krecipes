# Governance Gate Status

This page is a status snapshot, not an authorization mechanism. The linked records are the source of truth.

| Gate | State | Record / reason |
|---|---|---|
| G0 — Intake | `AUTHORIZED — DOCUMENTATION ONLY` | [Intake record](intake.md), `INTAKE-KRE-0001` |
| G1 — As-Is baseline | `ACCEPTED WITH LIMITATIONS` | [KRE-017 G1 decision](g1-baseline-review-KRE-017.md): Option B accepted on 2026-12-13 for the exact static KDE Invent commit/tree; runtime, tests, rights, and broader provenance remain unverified/open. |
| G2 — Architecture decisions | `ACCEPTED WITH CONDITIONS` | [KRE-034 aggregate G2 decision](G2-DECISION-KRE-034.md), recorded by the Human Project Owner on 2026-12-14: ADR-0001/0002/0004 accepted with conditions; ADR-0003 accepted. See the decision record for conditions and open items. Separately, the Human Project Owner accepted ADR-0005 (with the `SubstituteLink` endpoint scope still open) and ADR-0006 at G2 on 2026-12-15 for KRE-039 domain semantics; these do not amend the aggregate KRE-034 record or grant G3. G3/G4 remain separately gated. |
| G3 — Implementation | `TASK-SCOPED ONLY` | [AUTH-KRE-0017](task-authorizations/AUTH-KRE-0017-KRE-036-modern-rust-qt-bootstrap.md) and [AUTH-KRE-0018](task-authorizations/AUTH-KRE-0018-KRE-037-ci-baseline.md) grant separate one-time G3 authority for the listed KRE-036 bootstrap and KRE-037 CI paths only. Both are consumed by patch delivery; Rust/Cargo, native build, CI rerun and branch-protection acceptance checks remain pending. No standing G3 exists. |
| G4 — Merge / release | `NOT GRANTED` | No software merge or release is authorized. |

## Domain-specific G2 decisions

On `2026-12-15`, the Human Project Owner accepted [ADR-0005 — Recipe and Catalogue Domain Model](../adr/ADR-0005-recipe-and-catalogue-domain-model.md) (with substitute-link endpoint semantics still `PROPOSED`) and [ADR-0006 — Quantity and Measurement Semantics](../adr/ADR-0006-quantity-and-measurement-semantics.md) as separate domain-specific G2 decisions for KRE-039. They define target-state domain semantics only. They do not change the aggregate KRE-034 outcome, authorize implementation, create standing G3 permission, or alter G4. The open substitution decision must be resolved before implementing that association; all KRE-039 implementation remains blocked until its own exact G3 authorization is recorded.

## Narrow task-specific authorization

[AUTH-KRE-0002](task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md) records the Human Project Owner's one-time approval of a private KDE Invent source-preservation capture (Option A). The owner-executed capture is complete; its bundle digest, refs, verification results, storage waiver, and omissions are recorded in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). The one-time authorization is consumed. This preservation result does not change G1, G2, G3, or G4 and does not authorize source import or redistribution.

Update this table only when the corresponding human decision has been recorded. An agent must never change a gate to an approved state based on its own assessment.

## Effect of the G1 and aggregate G2 decisions

The accepted G1 baseline is suitable for requirements traceability and target-architecture planning only. It is not a verified build/runtime baseline, not a complete behavioral oracle, and not a license grant. Aggregate G2 is accepted with conditions under KRE-034. The recorded conditions do not establish that the selected stack has built, that historical runtime behavior is verified, or that legacy material is cleared. No standing G3 implementation authority exists; the only current G3 scopes are the one-time, consumed AUTH-KRE-0017 and AUTH-KRE-0018 records. G4 merge/release approval remains absent.
