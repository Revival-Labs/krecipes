# As-Is Architecture Records

AARs describe KRecipes as discovered at a specific preserved source revision. They are descriptive and evidence-backed; target-state proposals belong in design documents and ADRs.

## Current review state

All six As-Is records are `IN_REVIEW` for the Human Project Owner's KRE-017 G1 review. **No AAR has been accepted and G1 remains `NOT GRANTED`.** `IN_REVIEW` is a document workflow state, not a gate approval.

Start with the [As-Is Baseline Index](baseline-index.md), then review the [Evidence Coverage Matrix](../evidence/coverage-matrix.md), [Unresolved Question Register](../governance/unresolved-question-register.md), and [KRE-017 G1 decision record](../governance/g1-baseline-review-KRE-017.md).

## AAR set

| ID | Concern | Status | Primary evidence |
|---|---|---|---|
| [AAR-0001](AAR-0001-build-system-and-dependencies.md) | Build, integration, packaging, and verification | `IN_REVIEW` | EVIDENCE-0015, EVIDENCE-0023 |
| [AAR-0002](AAR-0002-source-tree-and-component-map.md) | Source tree and logical component map | `IN_REVIEW` | EVIDENCE-0017 |
| [AAR-0003](AAR-0003-data-model-and-persistence.md) | Data model and persistence | `IN_REVIEW` | EVIDENCE-0018, EVIDENCE-0022 |
| [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md) | User workflows and import/export formats | `IN_REVIEW` | EVIDENCE-0019 |
| [AAR-0005](AAR-0005-test-and-historical-project-inventory.md) | Tests, fixtures, known issues and historical inventory | `IN_REVIEW` | EVIDENCE-0020 |
| [AAR-0006](AAR-0006-system-context-and-component-architecture.md) | System context and component architecture | `IN_REVIEW` | EVIDENCE-0021 |

## Scope and known blind spots

All six AARs use KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad` and root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`. This identifies the captured As-Is source snapshot; it does not imply full-history, all-ref, release-archive, LFS, submodule or legal-rights equivalence.

The records are based on static source and historical documentation. No configure/build/test/runtime/database/backup/restore/package/release operation was executed. All 19 test groups remain `NOT RUN`. Rights questions remain open and no source import or redistribution is authorized. See the baseline index and review pack for the exact coverage and limitations.
