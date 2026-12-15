# KRE-033 — Owner Decision Record: Rights, Clean-Room Boundaries, Licensing and Brand

**Decision date:** `2026-12-14`
**Decision authority:** Human Project Owner
**Decision state:** `OWNER DECISIONS RECORDED — AGGREGATE G2 ACCEPTED WITH CONDITIONS`
**Related issue:** `KRE-033` — Resolve licensing, clean-room boundaries and legacy publication prerequisites
**Repository baseline reviewed:** `main` at `64b34bbdc5d0023fbaa42d34cf1384117801f97a0017dff5fa7c91604a5aab9b`

This record captures the Human Project Owner's explicit selections made on `2026-12-14`. It records target-policy decisions and risk acceptance; it is not legal advice, a rights-holder grant, a source-import authorization, an aggregate G2 decision, or implementation/release permission.

## 1. Decisions selected by the Human Project Owner

| Decision | Owner selection | Recorded outcome |
|---|---|---|
| 1 — Legacy source import and distribution | **Option A — Conservative Block** | No legacy source-tree import, republication, redistribution, or public legacy release. Retain the owner's private preservation bundle outside this repository and the upstream locator only. All `R-001`–`R-012` dispositions are recorded in [the legacy publication disposition](../provenance/legacy-publication-disposition.md). |
| 2 — New-code license | **Option A — `GPL-3.0-or-later`** | Selected as the target license for independently authored Modern application/source code. This does not license legacy material, dependencies, documentation, artwork, datasets, or fixtures by implication. Final distribution remains blocked until the exact dependency/module graph and obligations are verified. See [new-code licensing policy](../provenance/new-code-licensing-policy.md). |
| 3 — Clean-room protocol | **Accepted** | Adopt the two-contour engineering protocol, approved-input ledger, no-copy/no-port rules, original fixture/artwork rules, contributor provenance declarations, independent review, and contamination stop process in [the clean-room protocol](clean-room-development-protocol.md). |
| 4 — KRecipes name and KDE branding | **Option C — Publicly keep `KRecipes` as the product brand without clearance** | The owner accepts the unresolved name/trademark risk for public use of `KRecipes`. This is not a finding of trademark availability or legal clearance. KDE marks/logos must not be used as product branding, and the project must not imply KDE affiliation, sponsorship, endorsement, or official succession. See [brand policy](../product/brand-policy.md). |

## 2. Legacy rights review — `R-001` through `R-012`

The selected disposition is deliberately fail-closed. It distinguishes evidence of a file notice from proof that the project has authority to import or distribute that file.

| Risk | Owner-directed disposition | Reason / release condition |
|---|---|---|
| `R-001` — Repository-wide licence scope | `BLOCKED` | A project/catalogue-level GPL label and root `COPYING` files do not establish a complete path-to-rightsholder licence map. No blanket grant is inferred. |
| `R-002` — `libkdepim`-origin date widgets | `BLOCKED` | LGPL notices and bundled licence text do not resolve exact file provenance, applicable version, copyright holder, or all reuse obligations. |
| `R-003` — API design files without per-file notices | `EXCLUDED` | `src/api_v2_design/kreelements.h` and `kremodels.h` remain outside any import/distribution scope. |
| `R-004` — Generated dialog code without source `.ui` | `EXCLUDED` | Generated files are not imported; the missing generator input prevents a reliable provenance and regeneration assessment. |
| `R-005` — Manual, DocBook and screenshots | `BLOCKED` | The FDL entity/version/scope and rights in embedded screenshots or artwork are unresolved. |
| `R-006` — 127 image/icon files | `BLOCKED` | The working treatment recorded in `EVIDENCE-0016` is not a blanket rights grant and does not prove upstream authorship or authority to redistribute. |
| `R-007` — USDA/NDB-derived and other data files | `BLOCKED` | Dataset identity, exact release, database rights, licence, attribution and provenance remain unverified. |
| `R-008` — Sample recipe files | `EXCLUDED` | Historical sample recipes are not copied, imported, or redistributed. |
| `R-009` — Other files with unknown or absent notices | `BLOCKED` | Root docs, layouts, MIME data, scripts, UI/resources, configuration, and other unclassified files lack sufficient path-specific rights evidence. |
| `R-010` — Attribution/contact inconsistencies | `BLOCKED` | Author and contact corrections must be supported by authoritative provenance; `AUTHORS` is not treated as a path-to-rightsholder map. |
| `R-011` — Historical external dependencies | `BLOCKED` | Exact dependency versions, licences, source obligations, and redistribution model are not established. |
| `R-012` — Uncaptured refs, LFS and submodules | `EXCLUDED` | Refs or objects outside the recorded capture and any unaudited LFS/submodule content are outside the current evidence and publication scope. |

The 402 files with explicit GPL-family source notices remain candidates for a future, separate path-level review only. Their notices do not by themselves authorize import or redistribution. The 615-path inventory is bounded to the captured `master` tree; it does not establish rights for every historical ref, LFS object, submodule, generated output, or external dependency.

## 3. Clean-room and new-code licensing effects

The accepted protocol is an engineering control, not a legal safe harbor or a guarantee against infringement. Modern implementers receive only allowlisted, rights-reviewed inputs and must produce independently authored code, tests, fixtures, and artwork. Contributor provenance and review records are mandatory.

The new-code target is `GPL-3.0-or-later`. The full dependency graph was not resolved at this decision point: there is no project `Cargo.lock` or complete SBOM in the reviewed baseline. The selection therefore establishes the intended licence policy, not a completed compatibility opinion. No dependency may be introduced or distributed until its exact version, licence expression, notices, transitive obligations, and selected Qt module licence route are reviewed.

The licence for original project documentation, artwork, and structured fixtures is not silently determined by this code-licence decision. Every such file needs a known author/rightsholder and an explicit file-level licence before external publication. Historical or user-contributed material must not be relabelled as original.

## 4. Name and KDE-brand risk

The owner has selected public use of the product name `KRecipes` despite the absence of a completed trademark clearance. The project must state that it is independent and unaffiliated with KDE or KDE e.V. It must not use the KDE logo, KDE visual identity, KDE product badges, or language suggesting endorsement or official succession. This policy does not grant rights in historical KRecipes artwork or branding assets.

## 5. Gate and authorization boundaries

These selections do **not** make an aggregate G2 decision and do not alter any gate:

- **G1:** unchanged — `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- **G2:** the KRE-033 policy selections are inputs to the KRE-034 aggregate review; they do not themselves accept the ADR set or complete KRE-034.
- **G3:** unchanged — `NOT GRANTED`; no application implementation, source import, dependency installation, build, runtime, or test execution is authorized.
- **G4:** unchanged — `NOT GRANTED`; no merge, package publication, or software release is authorized.

No legacy source tree, historical sample data, artwork, generated code, or upstream tests are imported by this decision. The decision does not close `KRE-027` or any unrelated prerequisite. `AGENTS.md` is not modified by this record; its governance-controlled status snapshot must be reconciled only under a separately scoped authorization.

## 6. Review references

- [File-level licence inventory](../provenance/license-inventory.md)
- [Unresolved rights register](../provenance/unresolved-rights.md)
- [Third-party material register](../provenance/third-party-material-register.md)
- [Dependency inventory](../provenance/dependency-inventory.md)
- [Current gate status](gate-status.md)
- [KRE-034 aggregate G2 review](https://github.com/Revival-Labs/krecipes/issues/27)

All legal interpretations and publication decisions remain subject to review by qualified counsel and/or written rights-holder evidence. This AI-assisted record is not a legal opinion.

## 7. Aggregate G2 reconciliation (2026-12-14)

The Human Project Owner subsequently recorded the aggregate KRE-034 G2 decision. The new-code `GPL-3.0-or-later` selection, clean-room protocol and legacy-rights block are accepted as architecture/governance inputs subject to the conditions in [G2-DECISION-KRE-034](G2-DECISION-KRE-034.md). This amendment reconciles the status statements above; it does not grant legacy import or distribution rights, does not complete the dependency/SBOM review, and does not authorize implementation except under a separate task-specific G3 record.
