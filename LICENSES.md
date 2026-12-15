# Licensing and Attribution Boundaries

## Original Revival Engineering documentation

Unless a file says otherwise, the original documentation authored specifically for this revival repository—including `README.md`, `AGENTS.md`, and original materials under `docs/` and `.github/`—is licensed under **Creative Commons Attribution 4.0 International (CC BY 4.0)**. See [`LICENSE-DOCS`](LICENSE-DOCS) and the [official legal code](https://creativecommons.org/licenses/by/4.0/legalcode).

This documentation license is not a license for KRecipes application source code, artwork, icons, fonts, translations, datasets, binaries, or third-party dependencies. It does not grant the Revival Engineering project rights that belong to upstream authors or other rights holders.

## Independently authored Modern application code

KRE-033 selected **GNU GPL version 3 or later (`GPL-3.0-or-later`)** for independently authored Modern application/source code. Covered source files carry file-level SPDX metadata, and the complete licence text is provided in [`LICENSE`](LICENSE). This choice does not relicense historical KRecipes material, third-party source, the documentation, artwork, fixtures, datasets, or other assets by implication. Each file and dependency remains subject to its own author, provenance and licence record. Distribution is blocked pending the exact dependency/module review, SBOM, notices and applicable Qt LGPL/GPL obligations described in [the new-code licensing policy](docs/provenance/new-code-licensing-policy.md).

## KRecipes upstream material

The canonical KDE Invent `master` baseline is commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`. The GitHub `KDE/krecipes` reference copy has the same commit and tree IDs for this exact snapshot; it remains a secondary reference, not the canonical source locator. See [UPSTREAM.md](UPSTREAM.md) and [EVIDENCE-0014](docs/evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md).

The captured source contains distinct evidence, not one proven tree-wide license:

- 402 C++ source/header files have explicit GNU GPL version 2-or-later notices.
- Four `libkdepim` date-widget files have GNU Library GPL version 2-or-later notices and refer to `COPYING.LIB`, whose text is GNU LGPL 2.1.
- `scripts/add_unit_test.pl` has a separate GPL version 2-or-later notice.
- `doc/index.docbook` includes KDE DocBook FDL markers; the exact FDL version and notice expansion remain unresolved.
- Four C++ files have no file-level license/copyright header. Artwork, screenshots, sample recipe data, most data/configuration/documentation paths and other assets also retain unresolved rights questions.

`COPYING` and `COPYING.LIB` are license texts, not a file-to-license map. The KDE catalogue's project-level `GPL-2.0+` label and GitHub's license detection are not proof that every image, dataset, document, or third-party component is covered by those terms. The complete file-level register is in [`docs/provenance/license-path-inventory.tsv`](docs/provenance/license-path-inventory.tsv); third-party material and unresolved rights are recorded separately.

Until the unresolved path groups and applicable terms have been reviewed by the Human Project Owner:

- do not add a root `LICENSE` that purports to license the upstream tree;
- do not remove or alter upstream copyright/license notices;
- do not relicense upstream or third-party content under CC BY 4.0;
- do not import or publicly re-host the complete upstream source/assets/data tree;
- keep the existing all-advertised-refs source bundle in its authorized private location.

This record is an evidence summary, not legal advice or a redistribution approval.

## Future source and software contributions

The Modern application-code target licence has been selected as `GPL-3.0-or-later`; this is not a blanket compatibility opinion for its dependencies or an authorization to distribute upstream material. File-level provenance and licensing are still required for documentation, artwork, fixtures, datasets and third-party material. Do not assume that one licence applies to all content in this repository.
