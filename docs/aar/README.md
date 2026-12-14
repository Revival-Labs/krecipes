# As-Is Architecture Records

## Accepted baseline

All six records below are **`ACCEPTED` with limitations** by the Human Project Owner's G1 decision dated `2026-12-13`. They describe the exact KDE Invent `master` commit/tree identified in [the baseline index](baseline-index.md). Acceptance means the descriptions are an adequate static-source reference; it does not mean every claim is confirmed or any behavior has been runtime tested.

| AAR | Concern | Status | Primary evidence |
|---|---|---|---|
| [AAR-0001](AAR-0001-build-system-and-dependencies.md) | Build, integration, packaging and verification | `ACCEPTED` | EVIDENCE-0015, EVIDENCE-0023 |
| [AAR-0002](AAR-0002-source-tree-and-component-map.md) | Source tree and logical component map | `ACCEPTED` | EVIDENCE-0017 |
| [AAR-0003](AAR-0003-data-model-and-persistence.md) | Data model and persistence | `ACCEPTED` | EVIDENCE-0018, EVIDENCE-0022 |
| [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md) | User workflows and import/export formats | `ACCEPTED` | EVIDENCE-0019 |
| [AAR-0005](AAR-0005-test-and-historical-project-inventory.md) | Tests, fixtures, known issues and historical inventory | `ACCEPTED` | EVIDENCE-0020 |
| [AAR-0006](AAR-0006-system-context-and-component-architecture.md) | System context and component architecture | `ACCEPTED` | EVIDENCE-0021 |

## Review path

Start with the [As-Is Baseline Index](baseline-index.md), then review the [Evidence Coverage Matrix](../evidence/coverage-matrix.md), [Unresolved Question Register](../governance/unresolved-question-register.md), and [KRE-017 G1 decision record](../governance/g1-baseline-review-KRE-017.md).

## Acceptance limitations

- The accepted baseline is source-revision-scoped to KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- All 19 historical test groups remain `NOT RUN`; build, runtime, print, migration and backup/restore behavior have not been experimentally verified.
- Historical user workflows are source/documentation evidence, not an accepted runtime behavioral oracle.
- Rights, attribution, data provenance, dependency and broader history gaps remain open.
- No source import, redistribution, implementation, dependency installation, database access, migration, merge or release is authorized by G1.
- The six AARs retain `CONFIRMED`, `INFERRED`, `HYPOTHESIS`, `UNKNOWN` and `CONTRADICTED` claim distinctions. Acceptance never upgrades a claim's evidence status.

G1 does not accept a target architecture. Target-state options are recorded separately in `docs/adr/` and remain `PROPOSED` until G2.
