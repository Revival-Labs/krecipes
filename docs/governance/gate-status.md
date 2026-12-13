# Governance Gate Status

This page is a status snapshot, not an authorization mechanism. The linked records are the source of truth.

| Gate | State | Record / reason |
|---|---|---|
| G0 — Intake | `AUTHORIZED — DOCUMENTATION ONLY` | [Intake record](intake.md), `INTAKE-KRE-0001` |
| G1 — As-Is baseline | `NOT GRANTED` | No AAR baseline has been reviewed or accepted. |
| G2 — Architecture decisions | `NOT GRANTED` | No ADR is accepted. |
| G3 — Implementation | `NOT GRANTED` | No source-code or build-system work is authorized. |
| G4 — Merge / release | `NOT GRANTED` | No software merge or release is authorized. |

Update this table only when the corresponding human decision has been recorded. An agent must never change a gate to an approved state based on its own assessment.
