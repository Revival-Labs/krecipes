# Architecture Decision Records

## Proposed and accepted target-state decisions

The Human Project Owner recorded the aggregate G2 outcome under KRE-034 on `2026-12-14`: ADR-0001, ADR-0002 and ADR-0004 are `ACCEPTED WITH CONDITIONS`; ADR-0003 is `ACCEPTED`. Conditions and residual unknowns are defined in the [durable G2 decision record](../governance/G2-DECISION-KRE-034.md). G3 implementation and G4 merge/release remain separately gated.

On `2026-12-15`, the Human Project Owner separately accepted [ADR-0005](ADR-0005-recipe-and-catalogue-domain-model.md) and [ADR-0006](ADR-0006-quantity-and-measurement-semantics.md) at G2 for recipe/catalogue domain semantics and exact quantity/measurement rules. ADR-0005's G2 addendum closes the substitution open item by defining separate catalogue-level and recipe-specific association types. These domain decisions do not alter the aggregate KRE-034 record or grant standing G3.

On `2026-12-15`, the Human Project Owner separately accepted [ADR-0008](ADR-0008-rating-scale-and-aggregation.md) at G2 for the KRE-045 account-free rating scale, aggregation, metadata and reusable editor boundary. This domain decision does not amend aggregate KRE-034 or grant standing G3/G4.

On `2026-12-16`, the Human Project Owner accepted [ADR-0009](ADR-0009-recipe-browsing-and-search.md) at G2 for KRE-046's trigram substring search, multi-value filter semantics, expanded sorting/keyset cursors and asynchronous Qt/Rust browsing boundary. This decision does not amend aggregate KRE-034 or grant standing G3/G4.

| ADR | Decision area | Status | Summary |
|---|---|---|---|
| [ADR-0001](ADR-0001-modern-desktop-stack-and-application-architecture.md) | Modern desktop technology stack and application architecture | `ACCEPTED WITH CONDITIONS — G2 (2026-12-14)` | Owner-selected Rust domain/application core, Qt 6 Widgets presentation and narrow CXX-Qt bridge; immutable baseline proposal: Rust 1.100.1, Qt 6.12.1, CXX-Qt 0.10.0, CXX 1.0.176, CMake 3.31.12, Ninja 1.13.2 and C++17 for native UI/bridge only. Actual KRecipes integration remains unverified; see EVIDENCE-0025. |
| [ADR-0002](ADR-0002-local-first-storage-and-data-migration.md) | Local-first storage, schema and migration safety | `ACCEPTED WITH CONDITIONS — G2 (2026-12-14)` | SQLite-only operational storage via Rust/`rusqlite`; read-only legacy SQL migration inputs; no D-Bus/local IPC in 0.x; FK enforcement, WAL + FULL, Online Backup API, staged restore, user-managed retention, encryption deferred. |
| [ADR-0003](ADR-0003-functional-parity-and-interchange-compatibility.md) | Historical capability parity and interchange compatibility | `ACCEPTED — AGGREGATE G2 (2026-12-14)` | Option A — Evidence-bounded Functional Parity. Native fidelity is a release blocker; supported external formats have explicit field/loss declarations; output-only, deferred and unsupported paths are not misadvertised. The aggregate G2 decision is recorded in KRE-034. |
| [ADR-0004](ADR-0004-versioning-branches-and-release-channels.md) | Branch, semantic versioning and dual GitHub Release channels | `ACCEPTED WITH CONDITIONS — G2 (2026-12-14)` | Separate `main` modern and rights-gated `legacy` lines; modern `v0.x.x` then `v1.x.x`, legacy `legacy-v<verified-upstream-version>`. |
| [ADR-0005](ADR-0005-recipe-and-catalogue-domain-model.md) | Recipe and catalogue domain model | `ACCEPTED — G2 (2026-12-15)` | Domain-first aggregate boundaries, typed identity, explicit ordering, recipe-line/catalogue separation, association validation, nullable semantics, serialization boundaries, and separate `CatalogueSubstitution` / `RecipeIngredientAlternative` relations. |
| [ADR-0006](ADR-0006-quantity-and-measurement-semantics.md) | Quantity, decimal precision and measurement semantics | `ACCEPTED — G2 (2026-12-15)` | Exact decimal coefficient/scale, explicit quantity modes and ranges, unit dimensions, rational conversions and no implicit rounding/guessed conversions. |
| [ADR-0008](ADR-0008-rating-scale-and-aggregation.md) | Recipe ratings, criteria, metadata and aggregation | `ACCEPTED — G2 (2026-12-15)` | Integer whole-star values `1..=5`, account-free rater text, equal rating weights, criterion means over submitted scores, exact `HALF_UP` hundredths and explicit no-rating state. |
| [ADR-0009](ADR-0009-recipe-browsing-and-search.md) | Recipe browsing, text search, filters, sorting and pagination | `ACCEPTED — G2 (2026-12-16)` | FTS5 trigram literal substring search, OR-within/AND-between multi-value filters, recursive category descendants, expanded sort keys, stable composite cursors and a background Qt query service. |

## Decision order

1. The functional reconstruction baseline and KRE-028 NFR/platform requirements are reviewed as the owner-approved requirements inputs; historical runtime unknowns remain visible.
2. ADR-0001 and ADR-0002 are accepted with conditions: toolchain integration, exact storage dependencies/schema, and distribution compatibility remain subject to separately authorized G3 work and pre-distribution review.
3. ADR-0003 is accepted at aggregate G2; its matrix and synthetic golden-fixture strategy remain normative.
4. ADR-0004 is accepted with conditions; actual GitHub configuration, branch creation, tags and releases remain separately authorized.
5. ADR-0005 and ADR-0006 record the owner-approved domain and measurement semantics; implementation remains separately gated.
6. ADR-0008 records the owner-approved account-free rating scale and aggregation semantics; implementation remains separately gated.
7. ADR-0009 records the owner-approved recipe browsing and basic search semantics; implementation remains separately gated.
8. Each implementation task requires its own G3 authorization; each merge/release requires G4.

See [target architecture](../architecture/target-architecture.md), [functional reconstruction baseline](../product/functional-parity-spec.md), [format compatibility matrix](../formats/compatibility-matrix.md), [golden-fixture strategy](../formats/golden-fixture-strategy.md), and [branch/version/release strategy](../releases/versioning-branch-release-strategy.md).

## Governance

An `ACCEPTED` ADR records a human decision; it is not permission to implement. Each implementation issue must have a separate task-specific G3 authorization. G4 remains required for merge and every public release.
