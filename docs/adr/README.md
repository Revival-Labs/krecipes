# Architecture Decision Records

## Proposed target-state decisions

All four records below are proposals for the KRecipes Modern reconstruction. They are **not accepted** and confer no implementation permission. G2 remains `NOT GRANTED` until the Human Project Owner explicitly accepts or rejects each material decision.

| ADR | Decision area | Status | Summary |
|---|---|---|---|
| [ADR-0001](ADR-0001-modern-desktop-stack-and-application-architecture.md) | Modern desktop technology stack and application architecture | `PROPOSED — OWNER-SELECTED STACK AND IMMUTABLE VERSION BASELINE; G2 NOT GRANTED` | Owner-selected Rust domain/application core, Qt 6 Widgets presentation and narrow CXX-Qt bridge; immutable baseline proposal: Rust 1.100.1, Qt 6.12.1, CXX-Qt 0.10.0, CXX 1.0.176, CMake 3.31.12, Ninja 1.13.2 and C++17 for native UI/bridge only. G2 remains NOT GRANTED; see EVIDENCE-0025. |
| [ADR-0002](ADR-0002-local-first-storage-and-data-migration.md) | Local-first storage, schema and migration safety | `PROPOSED — OWNER-SELECTED STORAGE AND DATA-SAFETY BASELINE; G2 NOT GRANTED` | SQLite-only operational storage via Rust/`rusqlite`; read-only legacy SQL migration inputs; no D-Bus/local IPC in 0.x; FK enforcement, WAL + FULL, Online Backup API, staged restore, user-managed retention, encryption deferred. |
| [ADR-0003](ADR-0003-functional-parity-and-interchange-compatibility.md) | Historical capability parity and interchange compatibility | `PROPOSED` | Reconstruct the evidence-backed user-facing capability set; define format fidelity and transparent loss reporting without copying legacy implementation. |
| [ADR-0004](ADR-0004-versioning-branches-and-release-channels.md) | Branch, semantic versioning and dual GitHub Release channels | `PROPOSED` | Separate `main` modern and rights-gated `legacy` lines; modern `v0.x.x` then `v1.x.x`, legacy `legacy-v<verified-upstream-version>`. |

## Decision order

1. Approve the functional and non-functional product boundary (KRE-027/KRE-028); owner dispositions for FR-018/FR-019 are recorded, while the broader baseline status remains tracked separately.
2. Review the target stack and storage model proposals (ADR-0001/0002); owner selection does not itself grant G2.
3. Decide functional fidelity and migration/interchange policy (ADR-0003).
4. Approve dual branch/release separation (ADR-0004).
5. Record an explicit G2 outcome before any implementation task receives G3 authorization.

See [target architecture](../architecture/target-architecture.md), [functional reconstruction baseline](../product/functional-parity-spec.md), and [branch/version/release strategy](../releases/versioning-branch-release-strategy.md).

## Governance

An `ACCEPTED` ADR records a human decision; it is not permission to implement. Each implementation issue must have a separate task-specific G3 authorization. G4 remains required for merge and every public release.
