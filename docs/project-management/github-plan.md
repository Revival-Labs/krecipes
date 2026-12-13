# GitHub Milestones and Issues

> This plan is derived from the current KRecipes repository records and `AGENTS.md`. It does not grant authorization to perform any activity beyond the current project scope.

## Milestones

| ID | Milestone | Issues | Exit condition |
|---|---|---:|---|
| `M0` | M0 — Intake & Governance Closure | 3 | Owner/methodology baseline and explicit next-stage authorization request. |
| `M1` | M1 — Source Identity & Preservation | 3 | Canonical source identity and one verified private preservation artifact, with lineage limits recorded. |
| `M2` | M2 — Source Archaeology & Evidence | 6 | Evidence-backed source, data, dependency, workflow, test, and license inventories. |
| `M3` | M3 — As-Is Architecture Baseline (G1) | 4 | Human-reviewed As-Is baseline; G1 decision recorded. |
| `M4` | M4 — Recovery Feasibility | 3 | Authorized reproducibility experiment completed or blockers documented. |
| `M5` | M5 — Assessment & Architecture Decisions (G2) | 3 | Owner-reviewed option assessment and G2 ADR decisions. |
| `M6` | M6 — Controlled Implementation (G3-gated) | 1 | Bounded task backlog with separate G3 authorizations; no blanket permission. |
| `M7` | M7 — Validation & Release Readiness (G4) | 1 | Validation package complete and explicit G4 human decision. |

## Issue index

| ID | Issue | Milestone | Dependencies | Priority |
|---|---|---|---|---|
| `KRE-001` | [KRE-001] Verify the canonical KDE Invent source identity and revision | `M0` | — | `priority:P0` |
| `KRE-002` | [KRE-002] Pin the adopted Revival Methodology revision | `M0` | — | `priority:P0` |
| `KRE-003` | [KRE-003] Confirm project ownership and prepare the source-preservation authorization | `M0` | — | `priority:P0` |
| `KRE-004` | [KRE-004] Compare official and secondary source histories | `M1` | KRE-001 | `priority:P0` |
| `KRE-005` | [KRE-005] Approve the source-preservation method and destination | `M1` | KRE-003, KRE-004 | `priority:P0` |
| `KRE-006` | [KRE-006] Capture and verify the approved KDE Invent source | `M1` | KRE-005 | `priority:P0` |
| `KRE-008` | [KRE-008] Complete the file-level license and third-party material inventory | `M2` | KRE-004, KRE-006 | `priority:P0` |
| `KRE-009` | [KRE-009] Inventory build system, toolchain, and dependencies | `M2` | KRE-006 | `priority:P1` |
| `KRE-010` | [KRE-010] Map the source tree and logical component boundaries | `M2` | KRE-006 | `priority:P1` |
| `KRE-011` | [KRE-011] Trace the recipe data model and persistence architecture | `M2` | KRE-010 | `priority:P1` |
| `KRE-012` | [KRE-012] Trace user workflows, UI behavior, and import/export formats | `M2` | KRE-010, KRE-011 | `priority:P1` |
| `KRE-013` | [KRE-013] Inventory tests, fixtures, known issues, and historical project notes | `M2` | KRE-006, KRE-009 | `priority:P1` |
| `KRE-014` | [KRE-014] Produce the system-context and component As-Is Architecture Record | `M3` | KRE-010, KRE-012 | `priority:P1` |
| `KRE-015` | [KRE-015] Produce the data and persistence As-Is Architecture Record | `M3` | KRE-011 | `priority:P1` |
| `KRE-016` | [KRE-016] Produce the build, integration, and verification As-Is Architecture Record | `M3` | KRE-009, KRE-012, KRE-013 | `priority:P1` |
| `KRE-017` | [KRE-017] Consolidate the As-Is baseline and conduct the G1 human review | `M3` | KRE-008, KRE-014, KRE-015, KRE-016 | `priority:P0` |
| `KRE-018` | [KRE-018] Design an isolated recovery and build-verification environment | `M4` | KRE-016, KRE-017 | `priority:P1` |
| `KRE-019` | [KRE-019] Request explicit authorization for a bounded recovery experiment | `M4` | KRE-018 | `priority:P0` |
| `KRE-020` | [KRE-020] Run the approved recovery experiment and record reproducibility results | `M4` | KRE-019 | `priority:P1` |
| `KRE-021` | [KRE-021] Assess preservation, recovery, modernization, and no-change options | `M5` | KRE-017, KRE-020 | `priority:P1` |
| `KRE-022` | [KRE-022] Define product-behavior and data-compatibility requirements | `M5` | KRE-012, KRE-017 | `priority:P1` |
| `KRE-023` | [KRE-023] Prepare architecture decision records and request G2 decisions | `M5` | KRE-021, KRE-022 | `priority:P0` |
| `KRE-024` | [KRE-024] Derive scoped implementation tasks from accepted ADRs and request G3 | `M6` | KRE-023 | `priority:P2` |
| `KRE-025` | [KRE-025] Define validation, release evidence, and G4 approval package | `M7` | KRE-024 | `priority:P2` |

## Dependency and gate rules

- All work must comply with `AGENTS.md`; an issue is a work description, not an authorization.
- M0 is limited to documentation and read-only public-source inspection.
- KRE-006 combines the one-time owner-authorized source capture with checksum, ref, bundle, and round-trip integrity verification. The resulting private bundle does not authorize source import or redistribution.
- M2 archaeology is based on the approved, pinned source baseline. License and third-party material review must precede any public source redistribution.
- M3 ends with a human G1 review. An agent must not change G1 status.
- M4 execution requires a separate, explicit authorization for the exact isolated environment and command allowlist.
- M5 ADRs remain proposals until the owner records G2 decisions. An accepted ADR does not grant implementation permission.
- M6 implementation tasks each require a separate G3 authorization.
- M7 merge/release requires G4 human approval.
- Milestones have no due dates or assignees until the owner sets them.
- Completing a milestone never automatically changes a governance gate.

## KRE-007 consolidation

The former standalone KRE-007 integrity/manifest task is consolidated into KRE-006. Its verification deliverables and acceptance checks are now part of KRE-006; all downstream dependencies point to KRE-006. If a standalone KRE-007 issue was already created in GitHub, close it as superseded by KRE-006. The plan importer only creates missing issues and does not close or edit existing remote issues.

## Creating the GitHub objects

The machine-readable manifest is [`.github/project-plan/plan.json`](../../.github/project-plan/plan.json). The idempotent importer is [`scripts/sync-github-plan.py`](../../scripts/sync-github-plan.py).

From the repository root, preview the plan:

```bash
python3 scripts/sync-github-plan.py --repo revival-engineering/krecipes
```

After the repository has been created and `gh auth status` succeeds, explicitly apply it:

```bash
python3 scripts/sync-github-plan.py --repo revival-engineering/krecipes --apply
```

The importer creates missing labels, milestones, and issues. It skips exact-title objects that already exist and does not modify existing issues, milestone descriptions, due dates, assignees, or states. A failed run can be safely repeated. Review the manifest before applying it.
