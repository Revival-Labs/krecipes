# EVIDENCE-0014 — KDE Invent KRecipes file-level license and third-party inventory

- **Evidence ID:** `EVIDENCE-0014`
- **Type:** `SOURCE_CODE / LICENSING / PROVENANCE`
- **Inspection date:** `2026-12-13`
- **Canonical repository:** <https://invent.kde.org/unmaintained/krecipes>
- **Canonical immutable commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Canonical root tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Capture:** `20261213T123713Z`; [private-capture evidence](EVIDENCE-0013-kde-invent-preservation-capture.md)
- **Capture artifact SHA-256:** `16061652ed3cc0c2d5046c1eb6536ff67b12a72ba437bca00827434e0409396c`
- **Secondary reference:** <https://github.com/KDE/krecipes>
- **Related record:** [KRE-004 GitHub tree comparison](EVIDENCE-0009-github-history-tree-comparison.md)
- **Methodology review pin:** `Revival-Engineering/revival-methodology@023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`

## Source and comparison basis

The owner-provided `20261213T12.7z` archive contained the KRE-006 bundle and its checksum/verification records. The bundle bytes were independently hashed during this read-only review and produced SHA-256 `16061652ed3cc0c2d5046c1eb6536ff67b12a72ba437bca00827434e0409396c`, matching the digest recorded in `SHA256SUMS` and EVIDENCE-0013. The bundle itself remains in the owner's private preservation directory and was not copied into this repository.

A temporary local mirror was created from the supplied bundle for read-only inspection. The captured `refs/heads/master` resolves to commit `d67998d70c2544d4d869b636558d9283215757ad` and tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`. The previously recorded GitHub `KDE/krecipes` `master` commit and tree in EVIDENCE-0009 are the same IDs. The matching root Git tree object ID establishes the same 615 file paths, modes, and blob object IDs for this exact `master` tree; the recursive listing contains 650 entries when directory tree entries are included. This is an exact tree-snapshot comparison, not a proof of equality for every ref, historical state, hidden object, LFS payload, or external submodule repository.

## Direct file observations

| Observation | Result |
|---|---|
| Files in captured `master` tree | 615 |
| Top-level groups | 11 root files; `data/` 10; `database_design/` 1; `doc/` 61; `icons/` 38; `layouts/` 21; `mimetypes/` 3; `pics/` 16; `scripts/` 5; `src/` 449 |
| C++ headers/sources under `src/` | 410 total: 402 with GPL v2-or-later headers; 4 with GNU Library GPL v2-or-later headers; 4 without file-level license/copyright headers |
| Other direct file notice | `scripts/add_unit_test.pl` — Martin Engelmann; GPL v2-or-later |
| Root license texts | `COPYING` = GNU GPL v2; `COPYING.LIB` = GNU LGPL v2.1 |
| User manual | `doc/index.docbook` contains FDL macros and separately references the application GPL macro; exact FDL expansion/version is unavailable in this tree |
| Attribution file | `AUTHORS` names seven contributors; it is not a per-file ownership map |
| Data | Ten files installed from `data/`; USDA importer loads `abbrev.txt` and named USDA lookup datasets; origin/license of historical data remains unresolved |
| Generated UI output | `src/dialogs/createunitconversiondialog.cpp/.h` identifies Qt UI Compiler generation; source `.ui` file is absent; no file-level license notice |
| Other unlicensed/unclear paths | Icons, images, layouts, sample recipes, helper shell scripts, documentation, configuration and resource files remain individually listed as `UNKNOWN` where no reliable notice was found |
| Translation catalogues | No `.po` or `.pot` files found in this `master` tree |
| Font files | No `.ttf`, `.otf`, `.woff`, `.woff2`, or `.eot` files found in this `master` tree |
| Git submodules | No gitlink entries (`160000`) found in this `master` tree |
| Git LFS pointers | No Git LFS pointer files found in this `master` tree; this is not an LFS payload audit for every ref |
| Vendored third-party source | No separate vendor/third-party source directory or SQLite amalgamation found; the SQLite backend files are KRecipes wrappers with GPL headers |
| External dependencies | Root and `src` CMake files refer to KDE4/Qt4, LibXml2, LibXslt, Qt SQL/WebKit/KDE WebKit and SQL backends/drivers; dependency versions and licenses are outside this file inventory |

### License and attribution hashes

| Path | SHA-256 |
|---|---|
| `COPYING` | `e85cb9e9448fc9f3ee830d32ee85ee525298be07802e3b842c9683c83575a7e3` |
| `COPYING.LIB` | `a9bdde5616ecdd1e980b44f360600ee8783b1f99b8cc83a2beb163a0a390e861` |
| `AUTHORS` | `294eb880804614e5b8c700e4c3c649033ae29a58767aba391e3d5438120e5f84` |
| `doc/index.docbook` | `ee423c8e5cb276ac6d8bbf79c13d1db2f20dc81eac8f0f8ad1268ef6ed19c248` |
| `data/abbrev.txt` | `fb1ca3201164dd8395c7c84c359a954ca83bce2026608d00b149655668ab39f0` |
| `data/weight.txt` | `d9755a0153113c37acbf1db3d860a348f79c5bb4cb92f9351c6f70e34943713b` |

## Evidence classification

- `CONFIRMED` — file-level GPL v2-or-later notices on 402 application source/header files; GNU Library GPL v2-or-later notices on four date-widget files; the helper script GPL notice; the two root license texts; FDL marker in the DocBook manual; data/USDA importer paths; exact canonical/secondary `master` tree match; file/path counts and absence of detected `.po`/`.pot`, font, gitlink and LFS-pointer entries at this tree.
- `INFERRED` — `data/abbrev.txt` and `data/weight.txt` appear USDA/NDB-derived from identifiers, record shape and their use by the USDA import code. Their exact upstream dataset/release and license are not established.
- `UNKNOWN` — rights for the four no-header C++ files, image/artwork and icon paths, sample recipes, most data files, most manual assets, remaining helper/config/resource files, exact FDL version/scope, exact `COPYING.LIB` mapping to the GNU Library GPL headers, and third-party dependency versions/licenses.
- `CONTRADICTED` — no license statement is treated as contradicted; conflicting/unequal scope signals remain listed as unresolved rather than resolved by assumption.

## Method and tools

Read-only operations were performed on the owner-supplied bundle and its extracted Git objects. The tree was enumerated with Git object-listing commands and inspected as text/metadata; the current review environment reported `git version 2.47.3`. File-level code headers were inspected without compiling or executing any KRecipes source. PNG `tEXt` metadata was parsed without rendering or interpreting image content. Checksums were computed for the bundle and the listed selected files.

No live upstream network operation, source import, source modification, dependency installation, script execution, build, test, database migration, public copy, merge, or release was performed. Earlier KRE-006 owner-recorded Git 2.55.0 verification remains described in EVIDENCE-0013; it is not represented as a new verification run in this review.

## Limitations and unresolved questions

- This inventory covers only the captured `master` tree at `d67998d70c2544d4d869b636558d9283215757ad` / `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`, not every one of the 43 captured refs or external LFS/submodule objects.
- The 615-row path inventory records observed notices and indicators; a missing notice is not proof that a file is unowned or unlicensed.
- The KDE application catalogue's project-level `GPL-2.0+` label and GitHub's automatic license detection do not establish coverage for all assets or datasets.
- The actual `kdex.dtd`/DocBook entity definitions needed to expand the manual's FDL notice are absent.
- USDA data source/release, sample recipe authorship, icon/artwork rights, and external dependency licenses remain unresolved.
- `AGENTS.md` §8 contains pre-capture language that the GitHub/KDE Invent relationship had not yet been verified. This evidence supersedes that factual status for the exact `master` tree only; `AGENTS.md` is not changed by this task because it is an operational instruction file. A human owner may authorize a separate wording reconciliation.

## Related records

- [File-level license inventory](../provenance/license-inventory.md)
- [Path-by-path inventory](../provenance/license-path-inventory.tsv)
- [Third-party material register](../provenance/third-party-material-register.md)
- [Unresolved rights](../provenance/unresolved-rights.md)
- [Source preservation manifest](../provenance/source-manifest.md)
- [UPSTREAM.md](../../UPSTREAM.md)
