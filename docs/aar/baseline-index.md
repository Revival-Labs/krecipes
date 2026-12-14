# Accepted As-Is Baseline Index

- **Review state:** `ACCEPTED WITH LIMITATIONS`
- **Human decision:** Option B — `ACCEPT WITH LIMITATIONS`, dated `2026-12-13`
- **Decision record:** [KRE-017 G1 As-Is Baseline Review](../governance/g1-baseline-review-KRE-017.md)
- **Canonical source:** KDE Invent `unmaintained/krecipes`
- **Commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Capture marker:** `20261213T123713Z`

All six AARs use the same canonical commit/tree and are accepted as static descriptions of that snapshot. The decision accepts the declared gaps as limitations; it does not resolve them, convert unknowns to facts, establish runtime behavior, or grant source redistribution rights.

| Concern | Authoritative project record | Primary evidence | Accepted limitation |
|---|---|---|---|
| Build and dependencies | [AAR-0001](AAR-0001-build-system-and-dependencies.md) | EVIDENCE-0015, EVIDENCE-0023 | No build/test/package execution; exact compiler/toolchain and historical CI remain unknown. |
| Source tree/components | [AAR-0002](AAR-0002-source-tree-and-component-map.md) | EVIDENCE-0017 | Selected source map, not a complete call/include/lifetime graph; logical groups may be inferred. |
| Data/persistence | [AAR-0003](AAR-0003-data-model-and-persistence.md) | EVIDENCE-0018, EVIDENCE-0022 | Schema/control-flow only; no historical database, credentials, config or user data examined. |
| Workflows/interchange | [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md) | EVIDENCE-0019 | Source/handbook workflows remain runtime-unverified; external dialect fidelity is unknown. |
| Tests/history | [AAR-0005](AAR-0005-test-and-historical-project-inventory.md) | EVIDENCE-0020, EVIDENCE-0023 | 19 test groups are `NOT RUN`; fixtures/config values and historical CI outcomes unknown. |
| System context | [AAR-0006](AAR-0006-system-context-and-component-architecture.md) | EVIDENCE-0021 | Runtime topology, external D-Bus clients and historical deployment are not established. |

## Baseline provenance and scope

The owner-captured private Git bundle and exact capture facts are described in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md) confirms the matching GitHub reference-copy `master` commit/tree for the exact snapshot only. This does not establish all-ref, full-history, hidden-object, LFS, submodule or release-artifact equivalence.

## Governance

The Human Project Owner accepted this baseline with limitations. G1 is recorded as `ACCEPTED WITH LIMITATIONS` in [gate status](../governance/gate-status.md). G2, G3 and G4 remain `NOT GRANTED`; the target architecture is a proposal, and source import/redistribution rights remain separately unresolved.
