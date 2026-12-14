# KRecipes As-Is Baseline Index

- **Review package:** `KRE-017`
- **Review state:** `IN_REVIEW — HUMAN PROJECT OWNER DECISION PENDING`
- **Project:** KRecipes Revival
- **Canonical source:** <https://invent.kde.org/unmaintained/krecipes>
- **As-Is source revision:** `refs/heads/master` as captured on `2026-12-13`
- **Commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Capture:** `20261213T123713Z`; [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md)
- **Tree/license inspection:** [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md)
- **G1 decision record:** [KRE-017 G1 As-Is Baseline Review](../governance/g1-baseline-review-KRE-017.md)
- **Evidence coverage:** [Evidence Coverage Matrix](../evidence/coverage-matrix.md)
- **Unresolved questions:** [Unresolved Question Register](../governance/unresolved-question-register.md)

## 1. Baseline identity and scope

The single canonical source baseline used by all six AARs is the captured KDE Invent `master` commit and root tree listed above. The capture record reports 43 advertised refs at capture (12 branches, 27 tags, and 4 backup refs) and records a private bundle SHA-256 of `16061652ed3cc0c2d5046c1eb6536ff67b12a72ba437bca00827434e0409396c`. The AARs describe the `master` tree only; they do not claim that every captured ref, unadvertised server-side ref, unreachable object, release archive, Git LFS payload, or external submodule repository has been exhaustively reviewed.

The `KDE/krecipes` GitHub reference copy has the same `master` commit and root tree object IDs for this exact snapshot. This establishes identical path/mode/blob entries for that snapshot only. KDE Invent remains the canonical locator; the GitHub repository is a read-only transport/reference, not a replacement source of truth. No all-refs, full-history, release-archive, or external-payload equivalence is asserted.

The current Revival Methodology review pin is `0.1.0` at commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c` / tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e`. The pinned AAR and Evidence Register standards were checked for this review. Formal methodology adoption remains `PENDING`; the commit pin is a review reference, not an adopted methodology release.

## 2. AAR set

All records below use the same canonical commit/tree. Their status is `IN_REVIEW` solely to request the Human Project Owner's review. None is `ACCEPTED`; G1 remains `NOT GRANTED` until the owner records a decision.

| Record | Concern | Primary evidence | Scope represented | Material limits retained |
|---|---|---|---|---|
| [AAR-0001](AAR-0001-build-system-and-dependencies.md) | Build, integration, packaging, verification | [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md), [EVIDENCE-0023](../evidence/EVIDENCE-0023-build-integration-packaging-verification.md) | CMake organization, targets, dependencies, runtime integrations, install rules, declared tests, historical release procedure | No configure/build/test/package/release run; toolchain, package lock, CI and release-tool provenance remain unknown. |
| [AAR-0002](AAR-0002-source-tree-and-component-map.md) | Source-tree and logical component map | [EVIDENCE-0017](../evidence/EVIDENCE-0017-source-tree-and-component-boundaries.md) | Tree inventory, build grouping, in-process logical components, source relationships, legacy markers and selected coupling | Preliminary component map, not a complete call/include graph; no runtime verification; all six records are submitted for owner review with stable IDs and review-pending metadata. |
| [AAR-0003](AAR-0003-data-model-and-persistence.md) | Data model and persistence | [EVIDENCE-0018](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md), [EVIDENCE-0022](../evidence/EVIDENCE-0022-data-ownership-and-persistence-lifecycle.md) | Domain model, 21-table schema, three SQL adapters, schema migration, data ownership, backup/restore and conversion paths | No database/configuration/credential/personal data accessed; migration effects on any actual collection and host-specific exposure remain unknown. |
| [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md) | User workflows, UI behavior and formats | [EVIDENCE-0019](../evidence/EVIDENCE-0019-user-workflows-and-import-export-formats.md) | Handbook/source workflow map, import/export dispatch and field mapping, omissions, UI paths and test-source scope | All workflows runtime-unverified; no round-trip or format-conformance guarantee; contradictory Rezkonv `QUELLE` documentation remains open. |
| [AAR-0005](AAR-0005-test-and-historical-project-inventory.md) | Tests, fixtures, known issues and history | [EVIDENCE-0020](../evidence/EVIDENCE-0020-test-fixtures-known-issues-history.md) | 19 declared test groups, fixture metadata, database-test side effects, historical TODO/BUGS/ChangeLog and release/archive information | All 19 groups `NOT RUN`; fixture payloads and embedded DB configuration values not inspected; issue/ticket and historical CI outcomes unknown. |
| [AAR-0006](AAR-0006-system-context-and-component-architecture.md) | System context and component architecture | [EVIDENCE-0021](../evidence/EVIDENCE-0021-system-context-and-runtime-entrypoints.md) | Application boundary, actors, bootstrap path, logical components, SQL/D-Bus interfaces and source-supported relationships | Static source only; runtime clients, bus ownership/policy, backend selection, current platform behavior and some actors remain unknown/inferred. |

## 3. Cross-cutting registers

| Concern | Authoritative project record | G1 treatment |
|---|---|---|
| Source provenance and preservation | [UPSTREAM.md](../../UPSTREAM.md), [source manifest](../provenance/source-manifest.md), EVIDENCE-0013/0014 | Exact canonical `master` snapshot is pinned; broader ref/payload/release equivalence remains bounded. |
| File-level licensing and third-party material | [License inventory](../provenance/license-inventory.md), [path inventory](../provenance/license-path-inventory.tsv), [third-party register](../provenance/third-party-material-register.md), [unresolved rights](../provenance/unresolved-rights.md) | Findings are not a legal opinion or redistribution approval; unresolved rights remain visible. |
| Build and supply-chain unknowns | [Unresolved build questions](../provenance/unresolved-build-questions.md) | `BQ-001` through `BQ-018` remain open/unknown as recorded. |
| Risk | [Risk register](../governance/risk-register.md) | Existing owner-decision states remain unchanged; no risk is closed by this review. |
| Governance | [Gate status](../governance/gate-status.md), [methodology adoption](../governance/methodology-adoption.md), [task authorizations](../governance/task-authorizations/README.md) | G1–G4 unchanged; methodology adoption pending; current KRE-017 authorization is documentation-only. |

## 4. What this baseline does and does not assert

**It does assert:** the source-visible structure and interfaces described in the six AARs are traced to the captured KDE Invent `master` tree and the linked source/evidence records; the six records share one commit/tree identity; and known contradictions, risks, and unknowns are called out.

**It does not assert:** successful compilation, installation, test execution, current platform compatibility, runtime behavior, active user deployments, successful migration/backup/restore, complete historical release provenance, legal clearance, source import/redistribution rights, or suitability of any target architecture.

The baseline is descriptive. Any design choice belongs in a separately reviewed ADR. Any execution, source modification, data access, import, redistribution, merge, or release requires the separate authorization and gate specified by `AGENTS.md`.
