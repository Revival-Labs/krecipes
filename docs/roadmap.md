# Project Roadmap — KRecipes Legacy and KRecipes Modern

## Strategic decision

The Human Project Owner accepted the six-record As-Is baseline with limitations on `2026-12-13` (G1). The selected product direction is a **clean-room modern desktop reconstruction** of the documented KRecipes capability set. The goal is to deliver a working, independently authored application through the modern `0.x.x` line, reach a verified 1.0.0 functional-reconstruction release, and reserve genuinely new product capabilities for `1.x.x`.

This is a product strategy and planning decision. The target stack and architecture ADRs remain `PROPOSED` until G2. No application implementation is authorized until a task-specific G3 record is approved.

## Product lines

| Line | Branch | Purpose | GitHub Releases |
|---|---|---|---|
| Legacy | `legacy` (rights-gated, immutable) | Preserve the historical application and verified upstream release history. Never merge into modern. | `legacy-v<exact-upstream-version>` only when source identity, rights, provenance and G4 are satisfied. |
| Modern | `main` (default) | Clean-room Rust + Qt 6 Widgets + CXX-Qt desktop reconstruction and future maintenance. | `v0.x.x` reconstruction releases, then `v1.x.x` stable/evolution releases. |

Until rights are cleared, the private preservation bundle and canonical KDE Invent repository remain the legacy source of truth. No copied source/assets/binaries may be placed in a public `legacy` branch or release.

## Modern 0.x target

The 0.x scope reconstructs recipes, ingredients/substitutions/groups, catalogues, categories, authors, units/conversions, advanced search, ratings, nutrition/property calculations, shopping lists, diet/menu suggestions, ingredient matching, import/export formats, print/HTML output, preferences, backup/restore and safe legacy collection migration. The first usable `0.1.0` is a deliberately smaller vertical slice (recipe CRUD, core catalogues, local persistence, basic browsing, backup/restore and the first approved desktop package); later `0.x` releases add parity capabilities incrementally. See [Functional Reconstruction Baseline](product/functional-parity-spec.md) and KRE-075.

The Human Project Owner selected a Rust domain/application core with a Qt 6 Widgets desktop UI connected through CXX-Qt on `2026-12-14`. The direction is recorded in ADR-0001 as an owner-selected proposal; G2 remains pending after KRE-027/KRE-028. SQLite remains the proposed local-first store under ADR-0002. See [Target Architecture](architecture/target-architecture.md) and ADR-0001..0004.

## Milestones

| Milestone | Objective | State / exit |
|---|---|---|
| M0–M2 | Intake, preservation and source archaeology | Historical work complete; rights/unknowns retained |
| M3 | Accepted As-Is baseline | `G1 ACCEPTED WITH LIMITATIONS` on 2026-12-13 |
| M4 | Product scope and functional reconstruction | Owner-approved FR/NFR/platform/branch/version baseline |
| M5 | Modern architecture decisions | Explicit G2 decisions for ADR-0001..0004 |
| M6 | Modern repository and delivery foundation | Clean modern application skeleton and CI under G3 |
| M7 | Domain model, persistence and core privacy | Validated schema, repositories, migrations, private local-data boundary, backup/restore |
| M8 | Recipe library and catalogues | Core CRUD, catalogue maintenance, ratings |
| M9 | Browsing, search and organization | Deterministic basic/advanced search |
| M10 | Cooking, shopping and nutrition tools | Shopping, menu suggestion, matcher and nutrition |
| M11 | Import, export and legacy migration | Native and external formats with fidelity reports |
| M12 | UX, security and reliability | Accessible, private, robust desktop workflows |
| M13 | 0.x packaging and release train | First usable `0.1.0` vertical slice, then incremental `0.2`–`0.9` releases after per-release G4 |
| M14 | Functional parity and 1.0.0 readiness | Owner accepts parity, migration, safety and support dossier; G4 |
| M15 | 1.x product evolution | New capabilities only after 1.0.0, each separately approved |
| M16 | Legacy preservation branch and release | Conditional old-software branch and GitHub Release; strictly rights/provenance/G4 gated |

## Gate sequence

1. **G1 is complete** for the static As-Is baseline, with limitations.
2. **G2 is not granted.** ADR-0001..0004 are proposals. KRE-034 obtains owner decisions.
3. **G3 is not granted.** Each code/build/schema/test task has its own authorization.
4. **G4 is not granted.** Each merge and each public release requires separate owner review and authorization.

Completing a GitHub milestone does not change a gate.

## Current blockers and accepted limitations

- Formal Revival Methodology adoption is complete under the KRecipes-only commit-only deviation approved on `2026-12-14`; the immutable revision and scope are recorded in the adoption record.
- Legacy file-level rights, third-party materials, artwork, sample data and documentation-license scope remain unresolved. This blocks copied legacy branch/release artifacts, not independent modern development.
- Legacy runtime/build/test behavior remains unverified; the 19 old test groups remain `NOT RUN`.
- Founder interviews/direct intent records were not present in the evidence reviewed. Functional requirements are derived from the historical handbook and source, then require owner acceptance.
- The owner-selected Rust + Qt 6 Widgets + CXX-Qt stack direction remains a proposal until G2; schema, compatibility, build/toolchain and distribution decisions also remain subject to their respective ADRs and requirements.
- The Human Project Owner approved the KRE-028 NFR and platform baseline on `2026-12-14`: Ubuntu 24.04 LTS x86_64 is officially supported for 1.0; Debian 12, Windows 11, and macOS 14.4+ are build-tested only. The NFR acceptance matrix defines future checks; no application/platform tests have run. KRE-027 is still `PLANNED`, so KRE-028's declared dependency remains open and KRE-028 must not yet be reported as fully closed.

## GitHub tracking

The full machine-readable plan is [`.github/project-plan/plan.json`](../.github/project-plan/plan.json); the human summary and safe sync instructions are [GitHub Milestones and Issues](project-management/github-plan.md).


## Conditional legacy release lane

The historical application has its own `legacy` branch and `legacy-v<verified-upstream-version>` GitHub Release namespace. KRE-073 adds a fail-closed workflow and KRE-074 handles the first exact-version release. These tasks do not relax the current block: the branch cannot be populated and no source, artwork, sample data or binaries can be published until path-level rights, provenance and separate owner import/distribution authorization are complete, followed by G4 approval for that specific release. Modern `main` development does not wait for this legacy-only work.
