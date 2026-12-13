# Preliminary License Inventory

**Status:** `INCOMPLETE — NO SOURCE REDISTRIBUTION AUTHORIZED`

## Observed license signals

| Material / source | Observed statement | What is established | What remains unresolved |
|---|---|---|---|
| KDE application catalogue | `GPL-2.0+` | KDE's application page displays this project-level license label. | Whether every source file and bundled asset in the official KDE Invent repository is covered by this label. |
| GitHub reference copy metadata / license detection | `GPL-2.0` and `LGPL-2.1` detected | GitHub identifies both license families in the secondary GitHub copy. | Whether the same files and notices exist in the official KDE Invent repository; exact file-level scope and exceptions. |
| GitHub reference copy `COPYING` | GNU General Public License, Version 2, June 1991 | The reference copy contains the GPL version 2 license text. | Whether this file and its scope match the official KDE Invent copy; which files explicitly adopt GPL-2.0-only or GPL-2.0-or-later terms. |
| GitHub reference copy `COPYING.LIB` | GNU Lesser General Public License, Version 2.1, February 1999 | The reference copy contains LGPL 2.1 license text. | Whether this file and its scope match the official KDE Invent copy; which files and bundled components are covered by it. |
| Images, icons, translations, documentation, data, and third-party code | Not yet audited | The GitHub reference copy contains directories for assets, documentation, and data; their individual contents and provenance have not been inventoried. | Individual copyright owners, licenses, attribution, exceptions, and redistribution terms in both source repositories. |

## Required audit

1. Inspect file headers and per-directory notices across the full source tree.
2. Map each source file to its copyright and license statement where possible.
3. Identify third-party libraries, generated code, icons, images, fonts, translations, sample data, and documentation.
4. Inspect the origin and license of each bundled or generated artifact.
5. Preserve exceptions, additional permissions, and notices verbatim.
6. Record ambiguous files as `UNKNOWN`; do not infer a license from neighboring files.
7. Obtain appropriate legal review or permission where redistribution rights remain unclear.

## Current decision

No KRecipes upstream source or release artifact is included in this project bootstrap. No repository-wide software license is declared. Do not add a root `LICENSE` for upstream code until the audit supports a defensible licensing decision.

Original Revival Engineering documentation in this repository is licensed under CC BY 4.0 as scoped in [LICENSES.md](../../LICENSES.md) and [LICENSE-DOCS](../../LICENSE-DOCS). That license does not apply to KRecipes or third-party material.
