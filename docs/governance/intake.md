# Intake Record — KRecipes Revival

- **Intake ID:** `INTAKE-KRE-0001`
- **Date:** `2026-12-13`
- **Official source locator:** <https://invent.kde.org/unmaintained/krecipes>
- **Secondary reference copy:** <https://github.com/KDE/krecipes>
- **Human Project Owner:** designated Revival Engineering organization owner; identity pending recording.
- **Decision:** `AUTHORIZED` for documentation-only intake.
- **Approval reference:** user request in the project conversation dated `2026-12-13`; durable GitHub reference to be added when the organization/repository exists.

## Candidate summary

KRecipes is a legacy KDE desktop recipe manager. KDE's application catalogue marks it as unmaintained and no longer released by the KDE community. It is suitable for a controlled methodology pilot because public source and historical documentation remain available, and the visible build configuration exposes several concerns worth investigating: persistence backends, data models, importers, exporters, UI components, and tests.

## Source identity

| Item | Value | Evidence / notes |
|---|---|---|
| Official source browser linked by KDE | `https://invent.kde.org/unmaintained/krecipes` | Evidence `EVIDENCE-0001`; canonical commit not yet recorded |
| KDE application page | `https://apps.kde.org/krecipes/` | Evidence `EVIDENCE-0001` |
| Secondary GitHub reference copy | `https://github.com/KDE/krecipes` | Evidence `EVIDENCE-0002` |
| GitHub reference commit | `master` at `d67998d70c2544d4d869b636558d9283215757ad` | Immutable reference commit; not yet approved as canonical baseline |
| GitHub reference commit date | `2018-12-29T11:21:40Z` | GitHub commit metadata |
| Historical source URL in GitHub README | `git://anongit.kde.org/krecipes` | Evidence `EVIDENCE-0003`; current availability and relation to Invent not verified |
| Source type | Official KDE Invent locator plus separate GitHub copy of unverified lineage | Compare before source capture |
| Local source capture | Not captured | No full clone/archive or digest in this bootstrap |

## Initial rights review

- **Known indicators:** KDE application catalogue says GPL-2.0+; the GitHub reference copy contains `COPYING` and `COPYING.LIB`, and GitHub detects GPL-2.0 and LGPL-2.1 material. The corresponding official KDE Invent files have not yet been inspected.
- **File-level scope:** not established.
- **Third-party assets and dependencies:** not inventoried.
- **Redistribution permission:** not approved by this intake record.
- **Open questions:** exact license coverage, exceptions, attribution notices, bundled third-party material, and historical source-mirror completeness.

## Authorized scope and permissions

- Read public upstream metadata, source pages, project pages, and documentation: **yes**.
- Create original project documentation and governance records: **yes**.
- Capture a local full clone or archive: **not yet authorized**.
- Rehost or redistribute upstream source/artifacts: **no**.
- Execute code, scripts, installers, build configuration, or binaries: **no**.
- Install dependencies or attempt a build/test: **no**.
- Change source, build files, schemas, formats, APIs, or runtime behavior: **no**.
- Use network access from legacy code or build scripts: **no**.
- Use real recipe databases or personal data: **no**.
- External AI processing of non-public or sensitive material: **no** without separate explicit approval.

## Data and security constraints

KRecipes may store personal recipe collections and associated metadata. No user database or private dataset is part of this bootstrap. Future tests must use synthetic data unless a sanitized dataset and handling plan are approved. Legacy scripts and build inputs are untrusted and must not be executed outside a separately authorized isolated environment.

## Initial intake decision

The candidate is accepted into `INTAKE` for documentation-only work. This decision does not authorize full source preservation, code execution, architecture acceptance, modernization, or product changes. The next gate is a separately approved source-preservation activity followed by archaeology.

## G0 approval record

- **Approver:** Human Project Owner (GitHub identity pending recording).
- **Date:** `2026-12-13`.
- **Scope approved:** this documentation-only repository bootstrap and read-only inspection of public upstream information.
- **Expiry / review point:** before any local source capture, execution, build, test, source change, external data processing, or wider publication.
- **Approval reference:** user request in the project conversation dated `2026-12-13`; add a permanent GitHub issue/comment reference when available.
