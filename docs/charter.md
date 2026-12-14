# Project Charter — KRecipes Revival

- **Project repository:** `https://github.com/revival-engineering/krecipes` (intended location; verify after repository creation)
- **Official source locator:** <https://invent.kde.org/unmaintained/krecipes>
- **Secondary GitHub reference copy:** <https://github.com/KDE/krecipes>
- **Human Project Owner:** Nikolay Iankovich ([`NYankovich`](https://github.com/NYankovich); `n.yankovich@mail.ru`). Identity and contact were supplied directly by the owner on `2026-12-13`; account-to-person linkage has not been independently verified.
- **Project status:** `G1 ACCEPTED WITH LIMITATIONS — TARGET DESIGN PROPOSED; G2/G3/G4 NOT GRANTED`
- **Charter date:** `2026-12-13`
- **Methodology reference:** Revival Methodology `0.1.0`, formally adopted on `2026-12-14` at immutable commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c` (tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e`) under the Human Project Owner's KRecipes-only commit-only deviation (Option B); no tag is invented and the upstream repository is unchanged
- **Current authorization:** the one-time documentation-only authorization `AUTH-KRE-0009` for KRE-026 and the owner-selected architecture documentation is consumed. It grants no G2, G3, or G4 authority; source import, redistribution, application implementation, build/test/runtime execution, database migration, merge, and release remain separately gated.

## 1. Mission

Preserve the historical KRecipes baseline and reconstruct its evidence-backed user-facing capabilities as an independently authored modern desktop application. Keep the historical software on a separately gated legacy line. The first product objective is a useful, safe 0.x.x reconstruction; stable 1.0.0 follows only after parity and release-readiness evidence, while new product capabilities are planned for 1.x.x.

## 2. Historical identity

KRecipes is a KDE desktop recipe manager. The KDE application catalogue describes features including recipe collection management, shopping lists, nutrient analysis, advanced search, ratings, and import/export in multiple formats. The catalogue currently marks the application as unmaintained and no longer released by the KDE community.

The captured KDE Invent `master` tree contains a C++ codebase with a KDE 4 / Qt 4-era build configuration. Its exact commit/tree IDs match the secondary GitHub reference copy for this snapshot (EVIDENCE-0014). The static build/dependency surface is recorded in EVIDENCE-0015; these records are not a complete runtime architecture description and no build has been attempted.

## 3. Goals

- Establish trustworthy source provenance and preserve original history and notices.
- Complete a file-level license and third-party material inventory.
- Investigate the original system, workflows, data model, persistence, import/export, UI, and build model.
- Produce evidence-backed As-Is Architecture Records.
- Use the accepted static As-Is baseline to define an evidence-backed functional reconstruction scope.
- Design a clean-room modern desktop architecture through proposed ADRs and obtain G2.
- Implement the modern product only through task-specific G3 authorization; validate it before any G4 release.
- Keep the original application on a separate, immutable legacy branch/release line only after rights and import authorization.

## 4. Non-goals for the 0.x reconstruction line

- Copying or mechanically porting upstream implementation code, assets, sample data or generated files.
- Reproducing known defects, unsafe behavior or accidental data loss.
- Cloud accounts/synchronization, collaboration, hosted multi-user operation, mobile clients, AI-generated recipes or social publishing.
- Shipping an unverified external-format compatibility claim or medical/nutrition guarantee.
- Introducing microservices or a hosted backend without an accepted ADR and demonstrated product need.
- Importing a source tree or release artifact into this repository.
- Publishing binaries or claiming official KDE succession.

## 5. Current authorized scope

### In scope

- Documentation and governance bootstrap for this independent revival repository.
- Read-only inspection of publicly accessible upstream metadata, source files, and official project pages.
- Recording initial evidence, candidate screening, and project risks.

### Out of scope

- Any additional source capture or mirroring beyond the completed one-time `AUTH-KRE-0002` operation.
- Code execution, build or test attempts, dependency installation, and external service access.
- Source-code, build-system, schema, data, API, or interface changes.
- Handling real user recipe databases or private data.
- Any accepted target architecture, implementation task, data migration against user data, release, or merge approval.

## 6. Source and rights summary

The KDE Applications page links its source browser to `https://invent.kde.org/unmaintained/krecipes`. The owner captured KDE Invent `master` at `d67998d70c2544d4d869b636558d9283215757ad` in a private all-advertised-refs bundle. The same commit and tree IDs are recorded for the GitHub `KDE/krecipes` reference copy, proving identical path/mode/blob entries for this snapshot only—not every ref or historical state. The file-level inventory for this captured tree is recorded in EVIDENCE-0014. The owner-directed working treatment for all 127 image files is separately recorded in EVIDENCE-0016 and is not an independent upstream rights grant. Unresolved data, manual, generated-file, attribution and dependency rights remain open; no source import or redistribution is authorized. See [UPSTREAM.md](../UPSTREAM.md), [source manifest](provenance/source-manifest.md), [EVIDENCE-0013](evidence/EVIDENCE-0013-kde-invent-preservation-capture.md), [license inventory](provenance/license-inventory.md), and [dependency inventory](provenance/dependency-inventory.md).

## 7. Constraints

- Keep upstream and Revival Engineering contributions distinguishable.
- Retain all original copyright and license notices.
- Treat old build instructions and scripts as untrusted until reviewed.
- Use isolated environments for any future execution approved by the owner.
- Use synthetic data for future tests by default.
- Do not assume the historical README is a complete or current build guide.

## 8. Initial risks and stop conditions

See [risk register](governance/risk-register.md). Stop source import or distribution if license coverage is unclear. Stop execution if build scripts, installer hooks, dependency sources, or data requirements have not been reviewed and authorized. Stop architecture or implementation work when the required gate is missing.

## 9. Governance

- **Owner:** Nikolay Iankovich (`NYankovich`; `n.yankovich@mail.ru`), self-identified in the project conversation dated `2026-12-13`.
- **AI capability:** L0–L2 within the current authorization; L3 disabled unless explicitly granted for a scoped task.
- **G0:** authorized for documentation-only intake by the user's request dated 2026-12-13.
- **G1:** `ACCEPTED WITH LIMITATIONS` on 2026-12-13 (Option B; static source baseline only).
- **G2:** no accepted ADRs; ADR-0001 through ADR-0004 are `PROPOSED`.
- **G3:** not granted.
- **G4:** not granted.

## 10. Success criteria

The As-Is review is complete at G1 with limitations, and Revival Methodology is formally adopted under the documented KRecipes-only commit-only deviation. Legacy material rights clearance, target ADR acceptance, task-specific G3 implementation permissions, and G4 release approvals remain separately gated. The modern product succeeds only when the documented historical capability set is independently reconstructed, data migration and recovery are verified, and 0.x/1.0 release quality is demonstrated; a successful build alone is insufficient.


## 11. Modern product and release direction

The approved strategic direction is recorded in [the Functional Reconstruction Baseline](product/functional-parity-spec.md), [Target Architecture](architecture/target-architecture.md), and [Branch/Version/Release Strategy](releases/versioning-branch-release-strategy.md). The Human Project Owner selected Rust + Qt 6 Widgets + CXX-Qt on `2026-12-14`; this owner-selected direction is recorded in ADR-0001 as a proposal and remains subject to G2. SQLite remains the proposed local-first store under ADR-0002. The Human Project Owner approved the [Non-Functional Requirements](product/non-functional-requirements.md) and [Supported Platform Policy](product/supported-platforms.md) on `2026-12-14`: Ubuntu 24.04 LTS x86_64 is the official 1.0 target; Debian 12, Windows 11, and macOS 14.4+ are build-tested only. KRE-027 remains an open dependency, and this requirements approval does not grant G2 or G3.

The repository uses `main` for the modern line and a rights-gated immutable `legacy` branch for the original application. Modern GitHub Releases use `v0.x.x` and later `v1.x.x`; legacy Releases use `legacy-v<verified-upstream-version>`. The legacy line must not be merged into the modern product.
