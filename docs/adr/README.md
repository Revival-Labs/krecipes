# Architecture Decision Records

## Proposed and accepted target-state decisions

ADR-0003 has an individual owner-approved G2 decision. ADR-0001, ADR-0002 and ADR-0004 remain proposed. The cross-ADR review tracked by KRE-034 is not complete; no individual ADR acceptance grants implementation permission. Project-wide G2 remains pending until the Human Project Owner records the aggregate decision and cross-ADR resolution.

| ADR | Decision area | Status | Summary |
|---|---|---|---|
| [ADR-0001](ADR-0001-modern-desktop-stack-and-application-architecture.md) | Modern desktop technology stack and application architecture | `PROPOSED — OWNER-SELECTED STACK AND IMMUTABLE VERSION BASELINE; AGGREGATE G2 PENDING` | Owner-selected Rust domain/application core, Qt 6 Widgets presentation and narrow CXX-Qt bridge; immutable baseline proposal: Rust 1.100.1, Qt 6.12.1, CXX-Qt 0.10.0, CXX 1.0.176, CMake 3.31.12, Ninja 1.13.2 and C++17 for native UI/bridge only. Actual KRecipes integration remains unverified; see EVIDENCE-0025. |
| [ADR-0002](ADR-0002-local-first-storage-and-data-migration.md) | Local-first storage, schema and migration safety | `PROPOSED — OWNER-SELECTED STORAGE AND DATA-SAFETY BASELINE; AGGREGATE G2 PENDING` | SQLite-only operational storage via Rust/`rusqlite`; read-only legacy SQL migration inputs; no D-Bus/local IPC in 0.x; FK enforcement, WAL + FULL, Online Backup API, staged restore, user-managed retention, encryption deferred. |
| [ADR-0003](ADR-0003-functional-parity-and-interchange-compatibility.md) | Historical capability parity and interchange compatibility | `ACCEPTED — ADR-SPECIFIC G2 APPROVAL (2026-12-14)` | Option A — Evidence-bounded Functional Parity. Native fidelity is a release blocker; supported external formats have explicit field/loss declarations; output-only, deferred and unsupported paths are not misadvertised. The aggregate KRE-034 review remains pending. |
| [ADR-0004](ADR-0004-versioning-branches-and-release-channels.md) | Branch, semantic versioning and dual GitHub Release channels | `PROPOSED — AGGREGATE G2 PENDING` | Separate `main` modern and rights-gated `legacy` lines; modern `v0.x.x` then `v1.x.x`, legacy `legacy-v<verified-upstream-version>`. |

## Decision order

1. Approve the functional and non-functional product boundary (KRE-027/KRE-028); owner dispositions for FR-018/FR-019 are recorded, while the broader KRE-027 baseline status remains tracked separately.
2. Review the target stack and storage model proposals (ADR-0001/0002); owner selection does not itself grant G2.
3. ADR-0003 is accepted at the ADR-specific G2 level; its matrix and golden-fixture policy are recorded in `docs/formats/`. The KRE-034 cross-ADR review remains pending.
4. Review branch/release separation (ADR-0004) as part of the aggregate KRE-034 decision.
5. Record the aggregate G2 outcome and resolve cross-ADR conflicts before any implementation task receives G3 authorization.

See [target architecture](../architecture/target-architecture.md), [functional reconstruction baseline](../product/functional-parity-spec.md), [format compatibility matrix](../formats/compatibility-matrix.md), [golden-fixture strategy](../formats/golden-fixture-strategy.md), and [branch/version/release strategy](../releases/versioning-branch-release-strategy.md).

## Governance

An `ACCEPTED` ADR records a human decision; it is not permission to implement. Each implementation issue must have a separate task-specific G3 authorization. G4 remains required for merge and every public release.
