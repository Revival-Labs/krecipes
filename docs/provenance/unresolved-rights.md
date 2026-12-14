# Unresolved Rights and Attribution Questions

**Baseline:** KDE Invent `master` `d67998d70c2544d4d869b636558d9283215757ad` / tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.

The following questions remain open after the file-level inventory. `UNKNOWN` is intentional and must not be converted into a license assumption based on directory location, adjacent headers, repository badges, or a broad project-level label.

| ID | Files / material | Unresolved question | Current status | Release/re-hosting consequence |
|---|---|---|---|---|
| R-001 | All 615 paths; especially non-source files | What exact scope does the KDE catalogue's `GPL-2.0+` label represent? Does it cover any files whose own headers, external origin, or embedded content indicate different terms? | `UNKNOWN` beyond the explicit per-file notices | No single project-wide license conclusion. |
| R-002 | `COPYING`, `COPYING.LIB`, four `src/widgets/*date*` files | The four code headers say GNU Library GPL v2 or later and refer to `COPYING.LIB`, whose bundled text is GNU LGPL v2.1. Confirm the intended license text/version relationship and any applicable notices from original `libkdepim` sources. | `CONFIRMED` wording; interpretation `UNKNOWN` | Preserve both original texts and headers; obtain human/legal review before redistributing those files. |
| R-003 | `src/api_v2_design/kreelements.h`, `src/api_v2_design/kremodels.h` | No file-level copyright/license notice was identified. Who authored these design files and what terms apply? | `UNKNOWN` | Do not import/re-host until resolved or excluded by an approved file-level decision. |
| R-004 | `src/dialogs/createunitconversiondialog.cpp`, `src/dialogs/createunitconversiondialog.h` | Generated files have no license header; their named `.ui` input is absent. What was the source license and generator template context? | `UNKNOWN` | Do not infer from surrounding GPL headers. |
| R-005 | `doc/index.docbook`, all `doc/` artwork | What exact FDL version/text is expanded by `&FDLNotice;`/`&underFDL;`? Does the manual notice extend to every separately included image or screenshot? The referenced KDE DocBook DTD/entity definition is absent. The owner has separately directed a `GPL-2.0-or-later` working treatment for all image files; this does not resolve the manual text notice or possible embedded third-party content. | FDL marker `CONFIRMED`; version/scope `UNKNOWN`; image working treatment recorded in `EVIDENCE-0016` | Preserve both the manual marker and owner-directed image treatment as separate facts. Recover authoritative notice/entity definitions before public redistribution. |
| R-006 | `icons/`, `pics/`, `layouts/`, `src/hi*-app-krecipes.png`, `src/mockups/yummy.png`, `doc/*.png`, `src/tests/import-export/test_photo.jpg` | Who created or supplied each asset, and what original rights-holder authority supports the owner-directed project treatment? Fifteen PNGs say `Author=Unknown`; software metadata such as Inkscape/Sodipodi is not an authorship grant. | Upstream authorship/rightsholder evidence `UNKNOWN`; owner-directed working treatment `GPL-2.0-or-later` for all 127 images (`EVIDENCE-0016`) | Apply the working treatment in project planning, preserve original files/metadata, and do not treat this owner direction alone as a source grant or redistribution approval. Revisit only if conflicting asset-specific evidence appears. |
| R-007 | `data/abbrev.txt`, `data/weight.txt`, other `data/*` lookup files | Which exact USDA/National Nutrient Database release or other source produced the files? Are the contents modified/compiled, and what attribution/license applies to this historical snapshot? | `INFERRED` USDA/NDB-like origin for `abbrev.txt` and `weight.txt`; exact origin/license `UNKNOWN` | Do not assume present-day FoodData Central/USDA terms cover the historical data. |
| R-008 | `data/samples-en_US.kreml`, `data/samples-cs_CZ.kreml` | Who authored the sample recipes/categories and what reuse terms apply? | `UNKNOWN` | Exclude from public re-hosting until rights are documented. |
| R-009 | Root documentation, `database_design/`, `layouts/`, `mimetypes/`, `scripts/*.sh`, other UI/config/resource files | Which paths are KRecipes-original, KDE-origin, or copied from other sources, and what notices/terms apply? | `UNKNOWN` where no explicit path-level notice is recorded in the TSV | Require a path-specific decision or rights-holder confirmation before redistributing those paths. |
| R-010 | `src/importers/mx2importer.h/.cpp`, `src/importers/recipemlimporter.h/.cpp`; `src/main.cpp`; `AUTHORS` | The historical `KRAZY` report records missing email-address tags for four importer files; `AUTHORS` is not a per-file map. `src/main.cpp` contains a contact address that differs from the address recorded for José Manuel Santamaría Lema elsewhere. Confirm attribution/contact details; do not silently correct them. | Attribution gap/inconsistency observed; correct contact `UNKNOWN` | Preserve notices as captured; resolve attribution before publishing modified copies or contributor notices. |
| R-011 | External KDE/Qt, XML/XSLT and database dependencies | Which exact historical dependency versions and transitive packages are selected, and what are their applicable notices/licenses? | Dependency references `CONFIRMED`; resolved versions/licenses `UNKNOWN` | Requires separate dependency inventory/SBOM before any package or binary re-hosting. |
| R-012 | All refs other than captured `master` HEAD; LFS/submodule external material | The file-level license audit covers only the exact captured `master` tree. Do other refs contain additional files/notices, and are external LFS payloads/submodule repositories present? | `UNKNOWN` outside captured `master` | Do not generalize this inventory to every ref in the bundle or to external payloads. |

## Required resolution before a public re-host/import decision

1. Obtain authoritative provenance or a human-approved exclusion for each unresolved asset/data/documentation path group above.
2. Confirm the `libkdepim` license text/version mapping and the four no-header source files.
3. Identify the exact USDA data source/release and the sample recipe authors/terms.
4. Recover the FDL notice definition and assess manual-image scope.
5. Produce a dependency/SBOM record for the exact target packaging profile.
6. Have the Human Project Owner review the complete file-level decision and record a separate authorization for any source import or public re-hosting.

No item in this document is a legal opinion or a redistribution approval.

## Modern reconstruction boundary after G1

The Human Project Owner's G1 acceptance does not resolve `R-001`–`R-012` and is not a license grant. The 0.x modern implementation is therefore planned as an independently authored, source-isolated work product based on the accepted functional requirements and publicly documented interchange specifications. In this repository `clean-room` describes an engineering control set, not a legal safe-harbor conclusion or an independent legal opinion; KRE-033 must document the actual rights/branding review and approved contributor protocol.

- Do not copy upstream source files, generated code, icons, artwork, screenshots, sample recipes, historical lookup tables or bundled assets into `main`.
- Use original UI assets or assets with a separately verified license and attribution.
- Keep a clean contribution record and dependency/license inventory for every modern release.
- The `legacy` branch and any copied historical source or assets remain blocked until each included path has an approved rights disposition and a separate explicit source-import/distribution authorization.
- If the owner cannot establish distribution rights, preserve the original private bundle and canonical KDE Invent locator; do not publish a copied legacy branch or binary.
- The new application's own license is a target-state decision, not inferred from the upstream tree. KRE-033 must document the selected license and Qt/dependency compatibility before distribution.

A clean-room implementation does not erase the obligations associated with any source material or format specification actually copied into the new repository. Every imported artifact must have its own provenance and rights record.
