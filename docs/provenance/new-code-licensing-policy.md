# New-Code Licensing and Third-Party Obligations

**Owner selection:** `GPL-3.0-or-later`
**Scope:** Independently authored Modern application/source code
**Status:** `TARGET LICENCE SELECTED — DISTRIBUTION COMPATIBILITY REVIEW PENDING`
**Decision date:** `2026-12-14`
**Decision record:** [KRE-033 owner decision record](../governance/KRE-033-owner-decision-record.md)

## 1. Selected licence

The Human Project Owner selects **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** as the target licence for original Modern application/source code authored for this project.

This licence selection applies to newly authored application code only, unless a later explicit file-level decision states otherwise. It does not apply to historical KRecipes source, copied third-party content, external dependencies, documentation, original artwork, fixtures, datasets, screenshots, or sample data by implication. A file may be distributed only when its author/rightsholder and actual licence are known.

This is a target policy decision, not a legal opinion or a completed dependency-compatibility audit. Distribution remains blocked until the exact dependency/module graph, notices, transitive dependencies, and packaging obligations have been reviewed for the build being distributed.

## 2. Preliminary compatibility review

The owner-selected target stack is Rust + Qt 6 Widgets + CXX-Qt, with Qt 6.12.1 and CXX-Qt 0.10.0 pinned in the architecture/toolchain records. The following is a preliminary module/ecosystem review, not a lockfile-complete SBOM review.

| Component / dependency surface | Publicly documented licence facts | Policy for Modern |
|---|---|---|
| Qt 6.12 Core, Gui, Widgets | Qt 6.12 documentation identifies LGPLv3 and GPLv2 licence options for these essential modules; Qt's licensing material also documents GPLv3-only modules and third-party components. | Use only a verified licence route compatible with the project's `GPL-3.0-or-later` policy. Prefer the LGPLv3 option where available or a GPLv3-compatible option. Do not assume a `GPL-2.0-only` route is compatible with GPLv3. Record the exact selected Qt package/module licence and third-party components for each shipped build. |
| Other Qt modules and plugins | Some Qt modules are available only under GPL for open-source use; modules and plugins may contain additional third-party code with separate licences. | No module/plugin enters the build until its exact module and embedded third-party licence set is reviewed. GPLv3-only Qt components may be compatible with this project policy; verify every module rather than extrapolating from Core/Gui/Widgets. |
| `cxx-qt` 0.10.0 and related CXX-Qt crates | The `cxx-qt` 0.10.0 crate metadata declares `MIT OR Apache-2.0`; its dependency surface includes `cxx`, `cxx-qt-macro`, `static_assertions`, `thiserror`, `cxx-qt-build`, and `qt-build-utils`. | The dual-licence expression is not itself a blocker. Record the selected licence route and review the exact resolved versions and all transitive/build dependencies. Do not treat the top-level crate metadata as an audit of the full CXX-Qt workspace. |
| Rust crates and native build dependencies | The selected repository baseline has no complete resolved `Cargo.lock` dependency graph. Transitive and platform-specific dependencies can differ by feature flags and target. | Review every resolved crate, build script, proc-macro, native library, bundled source, feature, and target-specific dependency. Reject or separately decide any incompatible, unknown, or unreviewed licence. |
| Qt-bundled third-party libraries | Qt publishes module-level third-party attributions and, starting with Qt 6.8, SPDX 2.3 SBOM material for third-party components. | For each shipped Qt module, capture and retain the matching Qt SBOM/attribution set and include required notices and source obligations for components actually shipped. |

## 3. Required dependency review before distribution

The distribution candidate must have an immutable dependency snapshot and a reviewed software bill of materials (SBOM). At minimum:

- commit the exact `Cargo.lock` and record Cargo features, target triples, optional dependencies, build dependencies and native package versions;
- record Qt version, selected module/plugin set, exact licence route for each component, and the corresponding Qt third-party SBOM;
- identify linked system libraries, C/C++ runtime components, dynamically loaded plugins, platform libraries, fonts, codecs, image plugins, and any bundled executables/assets;
- record package/source origin, version, checksum, licence expression, copyright holders, required notices, source-offer requirements, modifications, and redistribution conditions;
- run a licence-policy check against the resolved graph and manually review unknown or ambiguous expressions;
- retain machine-readable SBOM data (SPDX 2.3 or a compatible format) with each release candidate and repeat the review whenever the dependency graph or packaging changes.

A top-level dependency's declared licence does not cover every file, bundled resource, optional feature, or transitive dependency. Build-time and development dependencies also need review if their code or generated output is included in distributed artifacts.

## 4. Qt LGPL/GPL distribution obligations

Where a shipped Qt module is used under LGPLv3, the project must satisfy the applicable LGPLv3 requirements for that actual distribution. Qt's own guidance describes, among other items, providing the corresponding source of Qt libraries (including modifications), preserving the user's ability to replace/relink the library, furnishing necessary installation information where required by LGPLv3, and providing licence notices and copies. The exact obligation depends on the selected component, link model, packaging and target platform; it must be confirmed for each distribution channel.

The project must not rely on an assumption that dynamic linking alone satisfies every requirement. Static linking, proprietary installation restrictions, locked-down devices, or app-store terms may raise additional issues. If the project cannot meet the applicable obligations, the affected module or distribution channel must not be shipped until the design or licensing route is changed and reviewed.

For Qt GPLv3 modules, comply with the applicable GPLv3 terms for the combined work and provide the required corresponding source and notices. A GPLv2-only component must not be incorporated into the GPLv3-or-later application on an assumed compatibility basis; stop and obtain a documented legal/licensing decision or replace the component.

## 5. Notices, provenance and file-level metadata

The project adopts the following compliance controls for new contributions:

- provide a `LICENSES/GPL-3.0-or-later.txt` licence text when GPL-3.0-or-later-covered files are introduced;
- add file-level copyright and `SPDX-License-Identifier` metadata to all covered original files, or use a reviewed REUSE-compatible annotation where per-file headers are not suitable;
- retain copyright notices and licence texts for every third-party dependency and embedded component actually redistributed;
- include a complete `THIRD_PARTY_NOTICES`/attribution output in a distribution package where required by the applicable licences;
- require contributor provenance declarations and DCO 1.1 sign-off; a DCO does not replace source review or prove ownership;
- use REUSE Specification 3.3 as the baseline for per-file rights metadata; REUSE does not audit dependency compatibility on its own.

The code licence does not settle the separate licence for documentation, artwork, fixture content or datasets. Those categories remain unselected until the Human Project Owner records an explicit rights-backed policy. Do not label an asset `CC0`, `CC-BY`, or another licence without a clear rightsholder basis.

## 6. Stop conditions

Do not distribute a build if any of the following is true:

- a direct, transitive, build-time, target-specific, Qt module, plugin, or bundled component has unknown or incompatible licensing;
- required source code, licence copies, attribution, notices, relinking or installation information cannot be supplied;
- an SBOM or dependency lock is absent, stale, or inconsistent with the packaged binary;
- the file-level copyright/licence record is incomplete;
- a dependency update, packaging change, or new optional feature has not been reviewed;
- unresolved legal interpretation or a conflict with distribution-channel terms remains.

## 7. Current implementation and gate status

KRE-036 introduces a candidate Cargo lock graph for the bootstrap and a pinned build configuration, but the lock has not yet been validated by Cargo 1.100.1 and no complete distribution SBOM or Qt module/plugin inventory has been reviewed. No dependency installation, configure, build, test, runtime, package or release is claimed in this patch. AUTH-KRE-0017 grants one-time G3 authority for KRE-036 only; no standing G3 authority exists. G4 remains `NOT GRANTED`.

## 8. References

- [GNU GPL version 3](https://www.gnu.org/licenses/gpl-3.0.html)
- [Qt 6.12 licensing](https://doc.qt.io/qt-6.12/licensing.html)
- [Qt obligations of the GPL and LGPL](https://www.qt.io/development/open-source-lgpl-obligations)
- [Qt 6.12 third-party code inventory](https://doc.qt.io/qt-6/licenses-used-in-qt.html)
- [`cxx-qt` 0.10.0 package metadata](https://docs.rs/crate/cxx-qt/0.10.0/source/Cargo.toml)
- [Developer Certificate of Origin 1.1](https://developercertificate.org/)
- [REUSE Specification 3.3](https://reuse.software/spec-3.3/)
- [KRE-033 owner decision record](../governance/KRE-033-owner-decision-record.md)
