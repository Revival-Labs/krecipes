# KRecipes Modern — Format Compatibility Matrix

- **Status:** `OWNER-APPROVED TARGET POLICY — ADR-0003 ACCEPTED 2026-12-14; IMPLEMENTATION NOT AUTHORIZED`
- **Policy:** Option A — Evidence-bounded Functional Parity
- **As-Is baseline:** KDE Invent `master`, commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Primary evidence:** [EVIDENCE-0019](../evidence/EVIDENCE-0019-user-workflows-and-import-export-formats.md), [AAR-0004](../aar/AAR-0004-user-workflows-and-import-export-formats.md)
- **Decision:** [ADR-0003](../adr/ADR-0003-functional-parity-and-interchange-compatibility.md)

## 1. How to read this matrix

This is the approved Modern target policy and a bounded summary of historical static-source observations. It is not a statement that Modern format adapters exist, that any importer/exporter was executed, or that historical binaries passed tests.

Field declarations use these meanings:

- `MAPPED — CONFIRMED`: the inspected historical source explicitly maps or emits/reads the field.
- `OMITTED — CONFIRMED`: the inspected source explicitly excludes or ignores the field.
- `LIMITED — CONFIRMED`: the field exists but the source records a bound, normalization or restricted representation.
- `UNKNOWN`: the evidence does not establish the field mapping or loss behavior. This must not be treated as support.
- `NOT APPLICABLE`: the path is output-only or has no importer/exporter direction in the approved policy.

Historical evidence is pinned to the As-Is baseline above. `CONFIRMED` means a source declaration or code path was observed, not that it succeeded at runtime. All Modern directions below are `TARGET APPROVED`; actual implementation and verification require separate G3 work.

## 2. Format support summary

| Format / path | Historical visibility and source status | Modern 0.x direction | Import | Export | Compatibility classification |
|---|---|---|---|---|---|
| Native `.kreml` | Importer/exporter declared; historical test source covers XML export/re-import | Required native format; maximum semantic fidelity | Yes | Yes | Release blocker; no byte-identical promise |
| Native `.kre` | Compressed archive import/export code exists; historical test constructs `.kreml`, not `.kre` | Required compressed native package | Yes | Yes | Archive/package verification required separately |
| MasterCook MX2 | Visible importer/exporter; historical test source for both directions | Supported external interchange | Yes | Yes | External, field-bounded |
| Meal-Master | Visible importer/exporter; historical test source for both directions | Supported external interchange | Yes | Yes | External, field/length-bounded |
| RecipeML | Visible importer/exporter; historical test source for both directions | Supported external interchange | Yes | Yes | External, schema-field omissions documented |
| Rezkonv | Visible importer/exporter; historical test source for both directions | Supported external interchange | Yes | Yes | External, length/media/rating limitations |
| MasterCook MXP | Importer-only path; ordinary MXP accepted; Generic/Mac signatures rejected | Ordinary supported variant only | Yes | No | Import-only; Generic/Mac unsupported |
| Now You're Cooking Generic | Visible importer-only path; `@@@@@` signature required | Supported external import | Yes | No | Import-only; nutrition annotations omitted in inspected source |
| CookML | Exporter class exists; ordinary file/clipboard selection paths are commented out | Deferred; unsupported in Modern 0.x | No | No | Not advertised as legacy-visible feature |
| Plain text | Visible output path | Human-readable output only | No | Yes | Not a structured interchange format |
| Standalone HTML | Visible output path; photo sibling directory is created by historical exporter | Human-readable output only; guarded media sidecars | No | Yes | Not an importer or round-trip format |
| HTML web book | Documented historical output path | Category-oriented output only | No | Yes | Output-only |
| Clipboard | Historical format preference selects an exporter; unknown/empty filter falls back to Plain Text | Copy via explicitly selected supported output representation | No | Yes (copy) | Inherits selected exporter limitations |
| Print / page layout | Separate XSLT print path; shopping-list print also renders HTML | Print/layout output only | No | Yes (print) | Presentation path, not interchange |

`Yes` describes the approved target direction only. It does not mean that the direction is implemented or available in a released Modern build.

## 3. Native field policy

Native `.kreml` and `.kre` must preserve the complete logical content represented by the agreed Modern recipe model. The required semantic field set is:

| Field group | Required Modern native behavior | Loss policy |
|---|---|---|
| Recipe identity/content | Title, instructions, description/notes where modeled, stable recipe relationships | Preserve logical meaning; do not require database IDs to remain identical |
| Ingredient lines | Ordered lines, ingredient name/reference, quantity, range, unit, group, preparation method, substitute relationship | Preserve all supported line attributes and ordering |
| Catalogues/relationships | Categories and hierarchy, authors/contributors, ingredients, units/aliases, preparation methods and groups | Preserve references and relationships; reject or report dangling references |
| Yield and timing | Yield amount/range/type and preparation time | Preserve exact supported values and units |
| Ratings | Rater, criterion, score and comment | Preserve all supported rating fields |
| Media | Recipe photos and media references | Preserve payload or report missing/unsupported media; no silent drop |
| Properties/nutrition | Ingredient and recipe properties, values, units and completeness metadata where modeled | Preserve supported values and completeness state |
| Metadata | Supported created/modified/accessed and provenance metadata | Preserve supported metadata; unknown metadata must be retained or reported |
| Extensions | Unknown XML elements/attributes and archive entries | Retain in an opaque extension store when designed and safe; otherwise report before destructive conversion |

Native acceptance compares semantic content, not byte-for-byte serialization. The `.kre` archive wrapper and embedded `.kreml` payload are separate test subjects. Historical source evidence does not prove that the historical `.kre` packaging path passed a round-trip test.

## 4. External recipe interchange — supported and lost fields

The rows below distinguish confirmed source mappings from open field coverage. A field marked `UNKNOWN` must be included in the future compatibility report and cannot be advertised as preserved until tested.

| Format | `MAPPED — CONFIRMED` in inspected historical source | `OMITTED / LIMITED — CONFIRMED` | Still `UNKNOWN` / required future audit |
|---|---|---|---|
| MasterCook MX2 | Exporter maps recipe/author data, ingredient entries, directions, yield and ratings. Import/export test-source pair exists. | Exporter explicitly excludes photos. | Exact handling of timestamps, ingredient properties/nutrition, substitute links, ingredient groups, unknown extension fields and all dialect variants. |
| Meal-Master | Importer detects several header variants; exporter handles recipe title, categories, yield, ingredient/direction content. Import/export test-source pair exists. | Exporter declares supported-item exclusions and explicit title/category/yield limits. | Exact per-field limits, ratings, authors, photos, properties, group/substitute preservation, encoding/version coverage and all non-fixture dialects. |
| RecipeML | Exporter maps selected recipe header, ingredients, categories, authors, yield/range, preparation and single-step directions. Importer reads selected head and ingredient fields. Import/export test-source pair exists. | Exporter excludes photos and ratings. Importer ignores description, equipment, nutrition, diet exchanges and selected nested notes/descriptions/version fields. | Exact support for every optional schema element, multiple directions/steps, timestamps, identifiers, ingredient groups/substitutes and variant/version coverage. |
| Rezkonv | Importer detects recipe boundaries; exporter writes recipe content and author data. Import/export test-source pair exists. | Exporter excludes photos and ratings and applies title/category limits. A header comment claims authors are lost, but implementation emits them; that comment is `CONTRADICTED`. | Exact field-level import/export coverage, encoding/unit normalization across locales, properties/nutrition, groups/substitutions, timestamps and variant coverage. |
| Ordinary MasterCook MXP | Importer recognizes ordinary MXP signature. Importer-only test source exists. | Generic and Mac signatures are explicitly rejected by the inspected importer. There is no exporter path in the reviewed scope. | Detailed mapping and omissions for each supported ordinary MXP version, encoding, media, ratings, properties and malformed-input behavior. |
| Now You're Cooking Generic | Importer maps title, categories, ingredients, instructions and optional contributor, preparation time and yield. Importer-only test source exists. | NYC nutrition annotation lines are skipped in the inspected importer. There is no exporter path in the reviewed scope. | Exact optional-field variants, amounts/units edge cases, ratings, photos, ingredient groups/substitutions, encoding and unknown directives. |

### External format warning requirements

Before export, Modern must list the actual fields/values that will be omitted or transformed for the selected recipe and format. The warning must be generated from the selected output adapter's declared field coverage, not from assumptions about a format family. Unknown coverage produces `LOSS_UNKNOWN` and cannot be presented as `LOSS_NONE`.

The initial Modern implementation may deliver formats incrementally. A format is not user-visible as supported until its importer/exporter direction, accepted version/variant range, field mapping, warnings and synthetic tests are implemented and reviewed.

## 5. Human-readable output paths

| Output | Confirmed historical source observation | Required Modern declaration | Known loss / constraints |
|---|---|---|---|
| Plain text | Exporter class states it is not intended for programmatic import; photos are excluded; ingredient properties are a TODO. | Output-only UTF text; encoding and line-ending policy documented. | Photos omitted; ingredient properties not emitted in the historical source; remaining field mapping must be measured and published. |
| Standalone HTML | HTML exporter declares recipe items and creates a sibling photo directory. | Output-only HTML; escape recipe content; guard filenames/paths; copy and verify sidecars. | Exact completeness of every recipe field and sidecar-failure behavior remain unknown until tested. |
| HTML web book | Historical handbook documents web/page/book output and category export examples. | Output-only category-organized HTML book. | Exact category hierarchy, navigation, media and metadata mapping remain unknown until tested. |
| Clipboard | Export handler selects a clipboard exporter using the configured format; unknown/empty selection falls back to Plain Text. | Output-only copy; the chosen formatter's support/loss report applies. | Not a separately guaranteed data model; CookML is not offered as a selectable Modern 0.x option. |
| Print / page layout | Export handler has a separate XSLT print path; shopping-list view also renders HTML and invokes printing. | Output-only, accessible print presentation with explicit layout and page-break tests. | Print pagination/layout may transform content; no structured data round-trip is implied. |

## 6. Deferred and unsupported scope

| Item | Status | Reason / user-facing rule |
|---|---|---|
| MXP Generic variant | `UNSUPPORTED` | Historical importer explicitly rejects it. Explain that this variant is not supported; do not imply successful import. |
| MXP Mac variant | `UNSUPPORTED` | Historical importer explicitly rejects it. Explain that this variant is not supported; do not imply successful import. |
| CookML | `DEFERRED — UNSUPPORTED IN MODERN 0.x` | Implementation class exists in the historical source, but normal UI selection is commented out. Do not list it among historically visible user features or Modern 0.x supported formats. Reconsider only through a separately approved product-scope decision. |
| External importers/exports before implementation and tests | `NOT YET SUPPORTED` | A target-approved direction is not a shipped capability. Keep release notes and UI claims aligned with actually implemented and verified variants. |
| Historical full round-trip guarantee | `NOT CLAIMED` | No historical importer/exporter test was run; source tests are not evidence of runtime success or exhaustive dialect fidelity. |
| KRecipes SQL database import | Separate migration path | It is not recipe-file interchange. Historical source excludes recipe properties and has a disabled unit-ratio transfer block; Modern migration scope is separately defined by FR-015/ADR-0002. |
| Full database backup/restore | Separate safety path | A backup is not a recipe export. Keep it separate from this matrix and subject to ADR-0002. |

## 7. Warning taxonomy

| Code | Meaning | Required behavior |
|---|---|---|
| `LOSS_NONE` | Every selected field is represented for the tested version/variant. | Show only when field-level tests establish complete coverage for the selected recipe. |
| `LOSS_PARTIAL` | Some content values or structures cannot be represented. | Name each affected field and describe the transformation/omission. |
| `LOSS_METADATA` | Timestamps, IDs, provenance or other metadata will be omitted/transformed. | List the affected metadata classes. |
| `LOSS_MEDIA` | Photos or sidecar assets will be omitted, transformed or detached. | List each missing/unsupported asset and whether a sidecar is generated. |
| `LOSS_STRUCTURE` | Groups, ranges, steps, hierarchy, substitutions or relationships will be flattened/changed. | Describe the structural transformation and affected entries. |
| `LOSS_UNKNOWN` | Field coverage or version behavior has not been established. | Never describe the operation as loss-free; show a clear warning or block where safe reporting is impossible. |

A single export may produce more than one warning category. Warnings must be based on the actual recipe content and selected adapter version, not only on a generic format label.

## 8. Evidence limits and status discipline

- **`CONFIRMED`:** source declarations and selected mappings/omissions listed in EVIDENCE-0019 at the pinned commit.
- **`INFERRED`:** likely user impact of a documented omission or format limit; it is not an observed data-loss incident.
- **`HYPOTHESIS`:** compatibility expectations awaiting a fixture or versioned specification.
- **`UNKNOWN`:** live behavior, uninspected optional fields, untested variants, complete interoperability and round-trip outcomes.
- **`CONTRADICTED`:** the historical Rezkonv header comment that authors are dropped is contradicted by the implementation that emits authors.

No application, importer, exporter, formatter, clipboard, print or test execution was performed for this policy. This matrix is a decision and documentation artifact, not experimental evidence. Implementation and verification require separate G3 authorization.
