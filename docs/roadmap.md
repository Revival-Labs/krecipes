# Project Roadmap

This roadmap records the intended investigation sequence, not blanket authorization for each activity.

| Phase | Objective | State | Exit condition |
|---|---|---|---|
| 0. Intake | Create project records, identify upstream, record initial evidence and risks | `IN_PROGRESS` | Human confirms owner identity, methodology revision, scope, and rights questions |
| 1. Source preservation | Preserve the canonical source history without rewriting it | `CAPTURE COMPLETE — KRE-006` | Captured refs, bundle integrity, checksum, artifact custody, and explicit omissions recorded; KRE-004 lineage follow-up and M2 license review remain open |
| 2. Archaeology | Trace code, dependencies, data, interfaces, workflows, and build structure | `NOT_STARTED` | Investigation records and evidence coverage for material areas |
| 3. As-Is baseline | Produce AARs and review uncertainties | `NOT_STARTED` | Human G1 acceptance with limitations recorded |
| 4. Recovery | Evaluate reproducible build/test/runtime feasibility | `NOT_STARTED — separate execution authorization required` | Reproducible result or documented recovery blocker |
| 5. Assessment and design | Assess preservation needs and options; prepare ADRs where justified | `NOT_STARTED` | Human G2 decisions |
| 6. Modernization or evolution | Implement only accepted decisions and scoped work | `NOT_STARTED — G3 required` | Task acceptance criteria satisfied and validation evidence recorded |
| 7. Merge and release | Review compatibility, security, licensing, and release readiness | `NOT_STARTED — G4 required` | Human approval for merge/release |

## Guiding rule

A phase may conclude that no code change is appropriate. Preservation, documentation, or a clearly documented recovery limitation can be a valid outcome.

## GitHub tracking

The detailed milestone and issue breakdown is maintained in [GitHub Milestones and Issues](project-management/github-plan.md). GitHub milestone completion does not grant, imply, or automatically update any governance gate.
