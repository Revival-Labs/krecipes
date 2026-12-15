# KRecipes Revival

An independent, evidence-driven investigation and revival project for **KRecipes**, the legacy KDE recipe manager.

> **Project status:** `G1 ACCEPTED WITH LIMITATIONS`; aggregate `G2 ACCEPTED WITH CONDITIONS`; `G3` is granted only for the one-time KRE-036 bootstrap scope under AUTH-KRE-0017; `G4 NOT GRANTED`.

KRecipes is a highly configurable desktop recipe manager. The KDE application catalogue currently marks it as unmaintained and states that it is no longer released by the KDE community. This repository preserves the original lineage separately and plans a clean-room modern desktop reconstruction of the documented KRecipes capabilities. The modern product targets a complete `0.x.x` reconstruction series, a stable `1.0.0`, and new functionality in `1.x.x`.

This is an independent project. It is not affiliated with, endorsed by, or an official continuation of KDE or the original KRecipes maintainers. The KRecipes name is used solely to identify the software being investigated.

## Project principles

1. Preserve original source identity, history, copyright notices, and licenses.
2. Describe the discovered system before designing a replacement.
3. Link material claims to immutable evidence.
4. Keep historical facts, inferences, hypotheses, and unknowns distinct.
5. Require a human decision for architecture, implementation, merge, and release gates.
6. Keep the legacy application isolated from the independently authored modern implementation.
7. Preserve user-facing capability and data semantics, not legacy defects or unsafe data-loss behavior.
8. Treat G2, G3 and G4 as separate human approval gates.

## Current scope

The recent one-time authorizations `AUTH-KRE-0008` (G1 decision and roadmap), `AUTH-KRE-0009` (KRE-026 methodology adoption and architecture documentation), and `AUTH-KRE-0010` (KRE-028 NFR/platform documentation) are documentation-only and consumed. The NFR/platform baseline is owner-approved, but KRE-027 remains an open dependency; the approved requirements do not grant G2 or G3. No application implementation, dependency installation, build/test/runtime execution, database access, legacy source import/redistribution, branch creation, merge, or release is authorized. The target stack and ADRs remain proposed pending G2; future implementation requires a new task-specific G3 authorization.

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
- [Functional reconstruction baseline](docs/product/functional-parity-spec.md)
- [Non-functional requirements](docs/product/non-functional-requirements.md)
- [Supported platforms](docs/product/supported-platforms.md)
- [NFR acceptance matrix](docs/validation/nfr-acceptance-matrix.md)
- [Architecture Decision Records](docs/adr/README.md)
- [Proposed target architecture](docs/architecture/target-architecture.md)
- [Branch/version/release strategy](docs/releases/versioning-branch-release-strategy.md)
- [Project roadmap](docs/roadmap.md)
- [GitHub milestones and issues](docs/project-management/github-plan.md)

## Revival Methodology baseline

The Human Project Owner formally adopted the Revival Methodology initial baseline `0.1.0` on `2026-12-14` under an explicitly approved KRecipes-only commit-only deviation. The pin is immutable commit [`023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`](https://github.com/Revival-Engineering/revival-methodology/commit/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c), tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e`. No release tag or GitHub Release was observed in the `2026-12-13` checks; no tag is invented, no moving ref is used, and the upstream methodology repository is unchanged. See the [methodology adoption record](docs/governance/methodology-adoption.md) for the owner decision, exact revision, deviation scope, and gate boundaries.

## Upstream references

- [KDE application page](https://apps.kde.org/krecipes/)
- [KDE Invent source repository](https://invent.kde.org/unmaintained/krecipes)
- [GitHub reference copy](https://github.com/KDE/krecipes)
- [Historical SourceForge files](https://sourceforge.net/projects/krecipes/files/)

The canonical KDE Invent `master` HEAD is pinned to `d67998d70c2544d4d869b636558d9283215757ad`. A private Git bundle containing all 43 refs advertised at capture time has been captured and verified; it remains outside this repository. See [UPSTREAM.md](UPSTREAM.md), the [source manifest](docs/provenance/source-manifest.md), and [EVIDENCE-0013](docs/evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

## Repository contents

The repository contains governance and evidence records plus an independently authored Modern Rust/Qt 6 Widgets bootstrap. The historical KRecipes source tree, artwork, generated files, tests, sample recipes and private preservation bundle remain absent. Legacy source import or redistribution is prohibited unless path-level rights are cleared and a separate source-import authorization is recorded.

## Modern application bootstrap

The initial Rust + Qt 6 Widgets shell and its Ubuntu 24.04 build instructions are documented in [Building KRecipes Modern](docs/development/building.md). The bootstrap is not yet a verified build: the pinned Cargo lock candidate, CXX-Qt integration, CI run and protected-branch precondition remain pending validation.

## Project tracking

GitHub milestones and issues are defined in [`docs/project-management/github-plan.md`](docs/project-management/github-plan.md). The machine-readable plan is stored in [`.github/project-plan/plan.json`](.github/project-plan/plan.json) and can be applied idempotently with [`scripts/sync-github-plan.py`](scripts/sync-github-plan.py). The importer runs in dry-run mode by default and requires an explicit `--apply` flag for remote changes.

## Status reporting

A successful build, if achieved in a later authorized phase, will not by itself establish correctness, security, completeness, or readiness for release. Each phase has its own evidence and human approval requirements.

## License boundaries

See [LICENSES.md](LICENSES.md). The documentation license applies only to original Revival Engineering documentation created for this repository. It does not apply to KRecipes upstream material or third-party assets and dependencies.
