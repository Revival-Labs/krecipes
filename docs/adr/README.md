# Architecture Decision Records

## Proposed target-state decisions

All four records below are proposals for the KRecipes Modern reconstruction. They are **not accepted** and confer no implementation permission. G2 remains `NOT GRANTED` until the Human Project Owner explicitly accepts or rejects each material decision.

| ADR | Decision area | Status | Summary |
|---|---|---|---|
| [ADR-0001](ADR-0001-modern-desktop-stack-and-application-architecture.md) | Modern desktop technology stack and application architecture | `PROPOSED — OWNER-SELECTED; G2 NOT GRANTED` | Rust domain/application core, Qt 6 Widgets presentation, CXX-Qt bridge; SQLite and build/toolchain details remain subject to ADR-0002 and G2 review. |
| [ADR-0002](ADR-0002-local-first-storage-and-data-migration.md) | Local-first storage, schema and migration safety | `PROPOSED` | SQLite local-first persistence, explicit schema migrations, transactions, integrity constraints and verifiable backup/restore. |
| [ADR-0003](ADR-0003-functional-parity-and-interchange-compatibility.md) | Historical capability parity and interchange compatibility | `PROPOSED` | Reconstruct the evidence-backed user-facing capability set; define format fidelity and transparent loss reporting without copying legacy implementation. |
| [ADR-0004](ADR-0004-versioning-branches-and-release-channels.md) | Branch, semantic versioning and dual GitHub Release channels | `PROPOSED` | Separate `main` modern and rights-gated `legacy` lines; modern `v0.x.x` then `v1.x.x`, legacy `legacy-v<verified-upstream-version>`. |

## Decision order

1. Approve the functional and non-functional product boundary (KRE-027/KRE-028).
2. Decide the target stack and storage model (ADR-0001/0002).
3. Decide functional fidelity and migration/interchange policy (ADR-0003).
4. Approve dual branch/release separation (ADR-0004).
5. Record an explicit G2 outcome before any implementation task receives G3 authorization.

See [target architecture](../architecture/target-architecture.md), [functional reconstruction baseline](../product/functional-parity-spec.md), and [branch/version/release strategy](../releases/versioning-branch-release-strategy.md).

## Governance

An `ACCEPTED` ADR records a human decision; it is not permission to implement. Each implementation issue must have a separate task-specific G3 authorization. G4 remains required for merge and every public release.
