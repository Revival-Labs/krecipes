# Governance Gate Status

This page is a status snapshot, not an authorization mechanism. The linked records are the source of truth.

| Gate | State | Record / reason |
|---|---|---|
| G0 — Intake | `AUTHORIZED — DOCUMENTATION ONLY` | [Intake record](intake.md), `INTAKE-KRE-0001` |
| G1 — As-Is baseline | `ACCEPTED WITH LIMITATIONS` | [KRE-017 G1 decision](g1-baseline-review-KRE-017.md): Option B accepted on 2026-12-13 for the exact static KDE Invent commit/tree; runtime, tests, rights, and broader provenance remain unverified/open. |
| G2 — Architecture decisions | `ACCEPTED WITH CONDITIONS` | [KRE-034 aggregate G2 decision](G2-DECISION-KRE-034.md), recorded on 2026-12-14: ADR-0001/0002/0004 accepted with conditions; ADR-0003 accepted. The Human Project Owner separately accepted ADR-0005 and ADR-0006 at G2 on 2026-12-15; the ADR-0005 addendum closes the two distinct substitution relationship semantics. The Human Project Owner accepted [ADR-0007](../adr/ADR-0007-recipe-lifecycle-metadata-and-duplication-semantics.md) at G2 on 2026-12-15 for KRE-043 recipe lifecycle metadata, photo, duplication and deletion semantics, and [ADR-0008](../adr/ADR-0008-rating-scale-and-aggregation.md) at G2 on 2026-12-15 for the KRE-045 rating scale and aggregation contract. These domain decisions do not amend aggregate KRE-034 or grant standing G3/G4.
| G3 — Implementation | `TASK-SCOPED ONLY` | Separate one-time authorizations are recorded in [AUTH-KRE-0017](task-authorizations/AUTH-KRE-0017-KRE-036-modern-rust-qt-bootstrap.md), [AUTH-KRE-0018](task-authorizations/AUTH-KRE-0018-KRE-037-ci-baseline.md), [AUTH-KRE-0024](task-authorizations/AUTH-KRE-0024-KRE-041-repositories-uow-and-conversions.md), [AUTH-KRE-0025](task-authorizations/AUTH-KRE-0025-KRE-076-core-privacy-local-data-security.md), [AUTH-KRE-0026](task-authorizations/AUTH-KRE-0026-KRE-042-backup-restore-recovery.md), [AUTH-KRE-0028](task-authorizations/AUTH-KRE-0028-KRE-043-recipe-lifecycle.md) and [AUTH-KRE-0029](task-authorizations/AUTH-KRE-0029-KRE-045-recipe-ratings.md), alongside the other historical one-time records in the register. AUTH-KRE-0029 is limited to the exact KRE-045 paths, baseline, tools, commands, tests and exclusions. No standing G3 exists. |
| G4 — Merge / release | `NOT GRANTED` | No software merge or release is authorized. |

## Domain-specific G2 decisions

On `2026-12-15`, the Human Project Owner accepted [ADR-0007 — Recipe Lifecycle Metadata, Photos, Duplication and Deletion](../adr/ADR-0007-recipe-lifecycle-metadata-and-duplication-semantics.md) at G2 for KRE-043. The accepted choices are optional non-negative integer preparation minutes; UTC creation/modification/access timestamps with detail-open access semantics; immutable content-addressed photo references; new recipe and owned-child identities on duplicate while preserving shared references and resetting ratings/access time; and transactional safe deletion with dependency preview. This is a domain-specific decision only and does not grant G4.

On `2026-12-15`, the Human Project Owner accepted [ADR-0008 — Recipe Rating Scale and Aggregation](../adr/ADR-0008-rating-scale-and-aggregation.md) at G2 for KRE-045. The accepted target contract is integer whole stars `1..=5`, at least one score per rating, optional free-text rater label/comment, equal weight per rating, criterion averages over submitted values only, integer `HALF_UP` rounding to two decimal places, and `None` for an unrated recipe. This is a domain-specific G2 decision and does not amend aggregate KRE-034 or authorize work outside AUTH-KRE-0029.

On `2026-12-15`, the Human Project Owner accepted [ADR-0005 — Recipe and Catalogue Domain Model](../adr/ADR-0005-recipe-and-catalogue-domain-model.md), including the addendum that closes substitution endpoint scope by defining distinct `CatalogueSubstitution` and `RecipeIngredientAlternative` relationships, and [ADR-0006 — Quantity and Measurement Semantics](../adr/ADR-0006-quantity-and-measurement-semantics.md) as separate domain-specific G2 decisions for KRE-039. They define target-state domain semantics only. They do not change the aggregate KRE-034 outcome, authorize work outside their exact task authorizations, create standing G3 permission, or alter G4.

## Narrow task-specific authorization

[AUTH-KRE-0002](task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md) records the Human Project Owner's one-time approval of a private KDE Invent source-preservation capture (Option A). The owner-executed capture is complete; its bundle digest, refs, verification results, storage waiver, and omissions are recorded in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). The one-time authorization is consumed. This preservation result does not change G1, G2, G3, or G4 and does not authorize source import or redistribution.

Update this table only when the corresponding human decision has been recorded. An agent must never change a gate to an approved state based on its own assessment.

## Effect of the G1 and aggregate G2 decisions

The accepted G1 baseline is suitable for requirements traceability and target-architecture planning only. It is not a verified build/runtime baseline, not a complete behavioral oracle, and not a license grant. Aggregate G2 is accepted with conditions under KRE-034. The recorded conditions do not establish that the selected stack has built, that historical runtime behavior is verified, or that legacy material is cleared. G3 is task-scoped only: each AUTH record controls its own paths, tools, tests, consumption and exclusions; AUTH-KRE-0026 is the one-time KRE-042 grant and remains unconsumed until patch delivery. No standing G3 exists. G4 merge/release approval remains absent.
