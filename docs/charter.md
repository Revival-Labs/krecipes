# Project Charter — KRecipes Revival

- **Project repository:** `https://github.com/revival-engineering/krecipes` (intended location; verify after repository creation)
- **Official source locator:** <https://invent.kde.org/unmaintained/krecipes>
- **Secondary GitHub reference copy:** <https://github.com/KDE/krecipes>
- **Human Project Owner:** Nikolay Iankovich ([`NYankovich`](https://github.com/NYankovich); `n.yankovich@mail.ru`). Identity and contact were supplied directly by the owner on `2026-12-13`; account-to-person linkage has not been independently verified.
- **Project status:** `INTAKE`
- **Charter date:** `2026-12-13`
- **Methodology reference:** Revival Methodology `0.1.0` initial baseline, pinned for review at commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c` (tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e`); no release tag observed; formal adoption pending Human Project Owner approval
- **Current authorization:** documentation and read-only source inspection; the separate one-time private capture authorization `AUTH-KRE-0002` has been consumed. No source import, redistribution, implementation, build, or release is authorized.

## 1. Mission

Investigate and preserve the original KRecipes application and its important user-facing capabilities. Establish a traceable understanding of the original architecture and behavior before deciding whether recovery, modernization, or evolution is appropriate.

## 2. Historical identity

KRecipes is a KDE desktop recipe manager. The KDE application catalogue describes features including recipe collection management, shopping lists, nutrient analysis, advanced search, ratings, and import/export in multiple formats. The catalogue currently marks the application as unmaintained and no longer released by the KDE community.

The captured KDE Invent `master` tree contains a C++ codebase with a KDE 4 / Qt 4-era build configuration. Its exact commit/tree IDs match the secondary GitHub reference copy for this snapshot (EVIDENCE-0014). The static build/dependency surface is recorded in EVIDENCE-0015; these records are not a complete runtime architecture description and no build has been attempted.

## 3. Goals

- Establish trustworthy source provenance and preserve original history and notices.
- Complete a file-level license and third-party material inventory.
- Investigate the original system, workflows, data model, persistence, import/export, UI, and build model.
- Produce evidence-backed As-Is Architecture Records.
- Recover a reproducible environment only after safe execution is separately authorized.
- Assess preservation and recovery options before designing a target state.
- Make any architecture or product changes through human-approved ADRs and task-specific authorizations.

## 4. Non-goals until separately approved

- Rewriting the application or changing its architecture.
- Selecting a new language, UI toolkit, framework, or database.
- Upgrading dependencies or replacing KDE / Qt components.
- Removing old features or altering file formats.
- Changing user workflows or introducing new product functionality.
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
- Any architecture decision, migration, release, or merge approval.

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
- **G1:** not granted.
- **G2:** no accepted ADRs.
- **G3:** not granted.
- **G4:** not granted.

## 10. Success criteria

The initial intake is complete when the project owner identity and methodology commit are recorded, upstream source identity and a preserved baseline are verified, license/rights questions are mapped, risks and safety constraints are approved, and the owner explicitly authorizes archaeology. The broader revival succeeds only against later human-approved preservation, recovery, and validation objectives; a successful build alone is insufficient.
