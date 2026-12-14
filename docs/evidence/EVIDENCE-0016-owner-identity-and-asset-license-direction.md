# EVIDENCE-0016 — Human Project Owner Identity and Asset-License Direction

- **Type:** `GOVERNANCE / LICENSING DECISION`
- **Recorded on:** `2026-12-13`
- **Source:** Direct owner statements in the project conversation
- **Human Project Owner:** Nikolay Iankovich
- **GitHub login supplied by owner:** `NYankovich` — account-to-person linkage not independently verified
- **Contact supplied by owner:** `n.yankovich@mail.ru`
- **Related baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Related evidence:** [EVIDENCE-0014](EVIDENCE-0014-kde-invent-file-level-license-inventory.md)

## Direct owner directions

1. The owner identified himself as **Nikolay Iankovich**, supplied GitHub login **`NYankovich`**, and supplied contact email **`n.yankovich@mail.ru`**.
2. The owner directed that **all KRecipes icons and pictures be treated under the same license treatment as the application code** for this project's working inventory.

## Project working treatment

The principal application-source notice found on 402 C++ source/header files is GNU GPL version 2 or (at the copyright holder's option) any later version, represented as `GPL-2.0-or-later`. Accordingly, the project inventory records `GPL-2.0-or-later` as the owner-directed working treatment for all 127 image files in the captured `master` tree. The exact paths are listed in [asset-license-treatments.tsv](../provenance/asset-license-treatments.tsv). The original [license-path-inventory.tsv](../provenance/license-path-inventory.tsv) remains unchanged and continues to report upstream-observed statuses.

This is a **project-owner direction for internal classification and planning**. It is not a new upstream notice, an independent confirmation of the original asset authors' intent, a rights-holder declaration, or a legal opinion. It does not create rights the owner does not hold and does not by itself authorize source import, public hosting, redistribution, or release. The original source files and observed metadata remain unchanged.

If a later inspection finds an explicit asset-specific license, a third-party source, or a conflicting rights claim, preserve that evidence and refer the affected file for owner review rather than silently overriding it. The manual's FDL markers and exact scope remain recorded as an unresolved documentation question; this working treatment does not resolve the FDL entity definitions or ownership of third-party elements embedded in screenshots.

## Evidence classification and limitations

- `CONFIRMED` — the owner made the identity/contact statements and the image-license direction in the project conversation; the statements are transcribed here as a project decision record.
- `CONFIRMED` — 127 image files are listed in the path inventory for the captured `master` tree; the main application-code notice is explicitly present on 402 C++ source/header files as recorded in EVIDENCE-0014.
- `INFERRED` — `GPL-2.0-or-later` is the appropriate working identifier for "the same license treatment as the application code", based on the predominant explicit application-source notice. The source tree also contains four files with GNU Library GPL v2-or-later notices and four source files without file-level license headers; those exceptions are not silently reclassified.
- `UNKNOWN` — original asset authorship, upstream rights-holder authority, possible third-party contributions embedded in the images, and the precise scope of the manual's FDL markers.

No external verification of the GitHub account-to-person relationship was performed. No source file, image, icon, or upstream history was changed.
