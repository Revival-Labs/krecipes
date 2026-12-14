# Legacy Source Import and Publication Disposition

**Owner decision:** `Option A — Conservative Block`
**Status:** `NO LEGACY SOURCE IMPORT OR REDISTRIBUTION AUTHORIZED`
**Decision date:** `2026-12-14`
**Decision record:** [KRE-033 owner decision record](../governance/KRE-033-owner-decision-record.md)

## 1. Decision

Do not import, copy, modify for publication, mirror, republish, or redistribute the historical KRecipes source tree, assets, sample data, generated files, tests, or other legacy material in the Revival repository or in a public release. Keep the owner's private preservation bundle outside this repository and retain the upstream locator as a reference only.

This decision is fail-closed. It preserves the possibility of a later, separately reviewed rights-cleared legacy publication without asserting that such publication is presently lawful or authorized. It is not a permanent determination that publication can never occur.

## 2. Scope and evidence boundary

The current file-level inventory covers 615 paths in the captured KDE Invent `master` tree at commit `d67998d70c2544d4d869b636558d9283215757ad`, root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` ([EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md), [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md)). A comparison with the secondary GitHub copy establishes the same commit/tree for that snapshot only.

The inventory does not establish rights for all historical refs, unadvertised refs, LFS objects, submodules, build outputs, generated files without their source inputs, or every third-party dependency. It is not a complete legal chain-of-title audit.

The catalogue-level GPL-2.0-or-later label, root `COPYING` files, and explicit notices in individual source files must not be treated as a blanket licence grant for the entire tree. The owner-directed working treatment in `EVIDENCE-0016` must not be inferred to grant rights in all images or other materials.

## 3. `R-001`–`R-012` dispositions

| Risk | Paths / subject | Disposition | Required condition before reconsideration |
|---|---|---|---|
| `R-001` | Global/project-wide licence scope | `BLOCKED` | Obtain a defensible path-to-licence/rightsholder map and resolve scope conflicts between catalogue metadata, per-file notices, root licence texts, and other records. |
| `R-002` | Four `src/widgets/*date*` files with GNU Library GPL v2-or-later notices and possible `libkdepim` origin | `BLOCKED` | Verify exact source lineage, rightsholder, licence version, modifications, and complete applicable notices/obligations. |
| `R-003` | `src/api_v2_design/kreelements.h`, `kremodels.h` without per-file licence notice | `EXCLUDED` | No import. Reconsider only with authoritative author/rightsholder and licence evidence. |
| `R-004` | `src/dialogs/createunitconversiondialog.cpp/.h` generated files; original `.ui` input missing | `EXCLUDED` | No import. Reconsider only after obtaining and reviewing generator inputs, generator/version and rights evidence. |
| `R-005` | `doc/index.docbook`, DocBook entities, FDL references, manual screenshots/artwork | `BLOCKED` | Resolve exact FDL version/scope and each embedded third-party image/screenshot/text right; preserve notices and required source files. |
| `R-006` | 127 image files, including icons and PNGs with unknown author metadata | `BLOCKED` | Identify each author/rightsholder and obtain a file-specific licence/permission for the proposed use. `EVIDENCE-0016` is not sufficient. |
| `R-007` | `data/abbrev.txt`, `weight.txt`, other data files; possible USDA/NDB source | `BLOCKED` | Identify exact source dataset/release, applicable database/content terms, attribution and any restrictions; review each other data file separately. |
| `R-008` | `data/samples-en_US.kreml`, `samples-cs_CZ.kreml` | `EXCLUDED` | Do not copy, port, transform, or redistribute historical recipe samples. Use independently authored synthetic fixtures instead. |
| `R-009` | Unclassified docs, layouts, MIME data, scripts, UI/resources/configuration and other files without reliable notices | `BLOCKED` | Complete path-level provenance and rights review for every intended file; absent notices do not imply public domain. |
| `R-010` | Attribution/contact inconsistencies in importer files and `src/main.cpp`; incomplete `AUTHORS` mapping | `BLOCKED` | Correct only from authoritative evidence; establish contributor/rightsholder mapping and preserve required notices. |
| `R-011` | Historical external dependencies and bundled third-party code | `BLOCKED` | Identify exact dependency names/versions, code actually used, licence expressions, notices, source obligations, and distribution impact. |
| `R-012` | Refs outside captured set, LFS, submodules, unadvertised refs | `EXCLUDED` | Keep outside current scope. Any future inclusion requires a new capture manifest and separate file-level review. |

## 4. Explicit interpretation limits

- The 402 files carrying explicit GPL-2.0-or-later source headers are candidates for separate review, not an approved import set.
- A file's GPL/LGPL notice is evidence of a stated licence, not proof that the apparent author owned all contributions or that no other third-party material is embedded.
- `COPYING` and `COPYING.LIB` describe licence texts; without a reliable scope map they do not settle the licence for every path.
- The owner-directed image treatment in `EVIDENCE-0016` must not be expanded into a blanket grant, and it does not replace rightsholder verification.
- The private preservation bundle remains private and outside the public project tree. Its existence does not make its contents publicly redistributable.
- No legacy code, image, sample record, test, database, generated output, or archive is added by this policy.

## 5. Conditions for any future legacy publication proposal

A future proposal must, at minimum:

1. identify every path and object proposed for inclusion using immutable commit/tree/blob IDs;
2. resolve all `R-001`–`R-011` blockers for the exact proposed set and explain `R-012` exclusions;
3. identify rightsholders and retain written permissions or authoritative licence evidence where needed;
4. audit notices, attribution, source offers, dependency obligations, generated inputs, and bundled materials;
5. produce a reviewed SPDX/REUSE-style file-level licence map and complete third-party notices;
6. obtain qualified legal review for unresolved interpretation questions;
7. receive a new, explicit Human Project Owner authorization for the exact import/publication activity; and
8. receive separate applicable G4 approval before any software release or public distribution.

A narrower whitelist may be proposed in a future decision, but it is not authorized by the current conservative block. Rights clearance for one file or group does not authorize the remainder of the tree.

## 6. Current outcome

`legacy` remains a rights-gated publication lane. The only approved public reference is the upstream locator and descriptive factual context. This record does not create a repository branch, add upstream content, or change G1/G2/G3/G4.

## 7. Supporting records

- [File-level licence inventory](license-inventory.md)
- [Unresolved rights register](unresolved-rights.md)
- [Third-party material register](third-party-material-register.md)
- [Dependency inventory](dependency-inventory.md)
- [KRE-033 owner decision record](../governance/KRE-033-owner-decision-record.md)
