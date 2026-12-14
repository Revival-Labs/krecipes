# Governance Gate Status

This page is a status snapshot, not an authorization mechanism. The linked records are the source of truth.

| Gate | State | Record / reason |
|---|---|---|
| G0 — Intake | `AUTHORIZED — DOCUMENTATION ONLY` | [Intake record](intake.md), `INTAKE-KRE-0001` |
| G1 — As-Is baseline | `ACCEPTED WITH LIMITATIONS` | [KRE-017 G1 decision](g1-baseline-review-KRE-017.md): Option B accepted on 2026-12-13 for the exact static KDE Invent commit/tree; runtime, tests, rights, and broader provenance remain unverified/open. |
| G2 — Architecture decisions | `ADR-SPECIFIC DECISION RECORDED; AGGREGATE G2 PENDING` | [ADR-0003](../adr/ADR-0003-functional-parity-and-interchange-compatibility.md) was explicitly accepted by the Human Project Owner on 2026-12-14. The KRE-034 cross-ADR review and aggregate G2 decision remain pending; ADR-0001, ADR-0002 and ADR-0004 remain proposed. |
| G3 — Implementation | `NOT GRANTED` | No source-code or build-system work is authorized. |
| G4 — Merge / release | `NOT GRANTED` | No software merge or release is authorized. |

## Narrow task-specific authorization

[AUTH-KRE-0002](task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md) records the Human Project Owner's one-time approval of a private KDE Invent source-preservation capture (Option A). The owner-executed capture is complete; its bundle digest, refs, verification results, storage waiver, and omissions are recorded in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). The one-time authorization is consumed. This preservation result does not change G1, G2, G3, or G4 and does not authorize source import or redistribution.

Update this table only when the corresponding human decision has been recorded. An agent must never change a gate to an approved state based on its own assessment.

## Effect of the G1 and ADR-0003 decisions

The accepted G1 baseline is suitable for requirements traceability and target-architecture planning only. It is not a verified build/runtime baseline, not a complete behavioral oracle, and not a license grant. ADR-0003 has an individual owner-approved G2 decision; the aggregate architecture G2 review remains pending KRE-034 and the decisions for ADR-0001, ADR-0002 and ADR-0004. This partial decision does not close KRE-027 or change any other gate. G3 implementation authorization remains task-specific and absent. G4 merge/release approval remains absent.
