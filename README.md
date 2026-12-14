# KRecipes Revival

An independent, evidence-driven investigation and revival project for **KRecipes**, the legacy KDE recipe manager.

> **Project status:** `INTAKE` — documentation-only bootstrap. No upstream source has been imported, no legacy code has been executed, and no modernization decision has been made.

KRecipes is a highly configurable desktop recipe manager. The KDE application catalogue currently marks it as unmaintained and states that it is no longer released by the KDE community. This repository aims to understand and preserve the original software before proposing any recovery or evolution work.

This is an independent project. It is not affiliated with, endorsed by, or an official continuation of KDE or the original KRecipes maintainers. The KRecipes name is used solely to identify the software being investigated.

## Project principles

1. Preserve original source identity, history, copyright notices, and licenses.
2. Describe the discovered system before designing a replacement.
3. Link material claims to immutable evidence.
4. Keep historical facts, inferences, hypotheses, and unknowns distinct.
5. Require a human decision for architecture, implementation, merge, and release gates.
6. Do not treat modernization as the default outcome. Preservation or limited recovery may be the correct result.

## Current scope

The currently authorized scope is limited to repository documentation, project intake records, and read-only inspection of publicly available upstream information. It does **not** authorize importing or redistributing the upstream source tree, executing legacy code, installing dependencies, attempting a build, modifying application code, or selecting a target technology stack.

## Start here

- [Agent instructions](AGENTS.md)
- [Project charter](docs/charter.md)
- [Upstream identity](UPSTREAM.md)
- [Source manifest](docs/provenance/source-manifest.md)
- [License inventory](docs/provenance/license-inventory.md)
- [Intake record](docs/governance/intake.md)
- [Task authorization register](docs/governance/task-authorizations/README.md)
- [Methodology adoption](docs/governance/methodology-adoption.md)
- [Initial candidate screening](docs/assessments/initial-candidate-screening.md)
- [Evidence Register](docs/evidence/README.md)
- [KRE-004 source-lineage investigation](docs/investigations/INVESTIGATION-KRE-004-source-lineage.md)
- [Project roadmap](docs/roadmap.md)
- [GitHub milestones and issues](docs/project-management/github-plan.md)

## Revival Methodology baseline

The project has pinned the Revival Methodology initial baseline `0.1.0` for review at immutable commit [`023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`](https://github.com/Revival-Engineering/revival-methodology/commit/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c). No release tag or GitHub Release was observed on `2026-12-13`, and the Human Project Owner is now identified in the project governance records, but formal adoption remains pending the owner's explicit approval of the pinned methodology revision. See the [methodology adoption record](docs/governance/methodology-adoption.md) for the comparison, limitations, and approval status.

## Upstream references

- [KDE application page](https://apps.kde.org/krecipes/)
- [KDE Invent source repository](https://invent.kde.org/unmaintained/krecipes)
- [GitHub reference copy](https://github.com/KDE/krecipes)
- [Historical SourceForge files](https://sourceforge.net/projects/krecipes/files/)

The canonical KDE Invent `master` HEAD is pinned to `d67998d70c2544d4d869b636558d9283215757ad`. A private Git bundle containing all 43 refs advertised at capture time has been captured and verified; it remains outside this repository. See [UPSTREAM.md](UPSTREAM.md), the [source manifest](docs/provenance/source-manifest.md), and [EVIDENCE-0013](docs/evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

## Repository contents

This bootstrap contains project records and governance documents only. The original source tree is deliberately absent. A source import or separate preserved archive may be added only after the owner approves the preservation method and the license inventory is sufficiently resolved.

## Project tracking

GitHub milestones and issues are defined in [`docs/project-management/github-plan.md`](docs/project-management/github-plan.md). The machine-readable plan is stored in [`.github/project-plan/plan.json`](.github/project-plan/plan.json) and can be applied idempotently with [`scripts/sync-github-plan.py`](scripts/sync-github-plan.py). The importer runs in dry-run mode by default and requires an explicit `--apply` flag for remote changes.

## Status reporting

A successful build, if achieved in a later authorized phase, will not by itself establish correctness, security, completeness, or readiness for release. Each phase has its own evidence and human approval requirements.

## License boundaries

See [LICENSES.md](LICENSES.md). The documentation license applies only to original Revival Engineering documentation created for this repository. It does not apply to KRecipes upstream material or third-party assets and dependencies.
