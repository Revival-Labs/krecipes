# ADR-0003 — Functional Parity and Interchange Compatibility Policy

- **Status:** `ACCEPTED — AGGREGATE G2 (KRE-034, 2026-12-14)`
- **Decision date:** `2026-12-14`
- **Decision owner:** Human Project Owner
- **Selected policy:** `Option A — Evidence-bounded Functional Parity`
- **Approval reference:** Explicit owner approval in the project conversation dated `2026-12-14`; no durable GitHub issue/comment reference was supplied.
- **As-Is baseline:** KDE Invent `master`, commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Related:** AAR-0003, AAR-0004, AAR-0006, EVIDENCE-0018, EVIDENCE-0019, EVIDENCE-0021, KRE-027, KRE-033, KRE-053–058, KRE-067.

## Context

The accepted As-Is baseline is static-source and handbook evidence. It confirms historical declarations and selected field mappings for native `.kreml` / `.kre`, MasterCook MX2, Meal-Master, RecipeML, Rezkonv, MXP, Now You're Cooking Generic, CookML, HTML, plain text, clipboard and print paths. It does not establish that the historical application built, that any importer/exporter worked at runtime, or that its tests passed. Historical tests are source artifacts only; they were not run.

`EVIDENCE-0019` records known omissions and contradictory comments, including native archive-version uncertainty, excluded photos/ratings in some external exporters, ignored RecipeML fields, skipped NYC nutrition annotations, MXP Generic/Mac rejection, and the Rezkonv author-comment contradiction. It explicitly contradicts any claim that the historical test sources prove general full-fidelity round trips.

The Human Project Owner has separately recorded FR-018 and FR-019 dispositions in `AUTH-KRE-0014`: SQLite-only operational storage for Modern 0.x with legacy SQL stores as read-only migration inputs, and retirement of D-Bus/local IPC from 0.x. Those decisions remain distinct from runtime findings and do not imply that historical deployments or callers did not exist.

## Decision

The Human Project Owner approves **Option A — Evidence-bounded Functional Parity** for ADR-0003 at the ADR-specific G2 decision level.

Compatibility means preserving agreed user tasks and recipe-data meaning through an independently authored Modern implementation. It does **not** mean byte-identical files, reproducing implementation defects, guaranteeing compatibility with undocumented dialects, or claiming historical runtime/round-trip behavior.

The accepted policy is:

1. **Native formats are the highest-fidelity boundary.** Modern must import and export `.kreml` XML and compressed `.kre` archives. Every field represented by the agreed Modern recipe model must survive a semantic import/export cycle. Unknown native elements, attributes, versions and archive entries must be retained when feasible; otherwise they must be reported before data is committed or exported. Native-format fidelity is a release blocker.
2. **External interchange is directional and evidence-bounded.** MasterCook MX2, Meal-Master, RecipeML and Rezkonv are target import/export formats. Ordinary supported MasterCook MXP and Now You're Cooking Generic are target import-only formats. The exact supported fields, omitted fields, version/variant limits and unknowns are defined per format in [the compatibility matrix](../formats/compatibility-matrix.md). Unsupported content must never be silently represented as preserved.
3. **Human-readable outputs are not interchange formats.** Plain text, standalone HTML, HTML web books, clipboard output and print/layout paths are output-only. Their content, sidecars and encoding are documented separately; no import or round-trip capability is implied.
4. **CookML is deferred.** The historical exporter class exists, but its normal file and clipboard selection paths were commented out. CookML is not part of the historically visible compatibility baseline and must not be advertised as a supported Modern 0.x format. Any future inclusion requires a separately reviewed product-scope change.
5. **Unsupported MXP signatures fail explicitly.** The recognized Generic and Mac variants must receive actionable unsupported-format errors; they must not be reported as imported successfully.
6. **Loss is visible before export.** Every supported exporter must provide a field-level loss report using the warning taxonomy in the matrix. An export with unknown loss characteristics must be labelled `LOSS_UNKNOWN`; it must not be described as loss-free.
7. **No historical round-trip claims.** Modern compatibility claims may be made only for an explicitly versioned format/variant after the corresponding synthetic golden fixtures and deterministic tests pass. Passing tests establish the tested Modern contract, not the behavior of historical binaries.
8. **Recipe interchange, database migration and backup/restore remain separate.** A recipe file does not replace a full database backup. Legacy SQL migration is governed by FR-015 and ADR-0002.

## Format scope approved by this ADR

| Format / path | Approved Modern 0.x direction | Visibility statement |
|---|---|---|
| Native `.kreml` | Import + export; highest fidelity; release blocker | Required native interchange |
| Native `.kre` | Import + export; compressed native package | Required native interchange |
| MasterCook MX2 | Import + export | Supported external interchange target |
| Meal-Master | Import + export | Supported external interchange target |
| RecipeML | Import + export | Supported external interchange target |
| Rezkonv | Import + export | Supported external interchange target |
| MasterCook MXP | Ordinary supported variant, import only | Generic and Mac variants explicitly unsupported |
| Now You're Cooking Generic | Import only | Supported historical importer path |
| CookML | Deferred / unsupported in 0.x | Not advertised as a legacy-visible UI feature |
| Plain text | Output only | Human-readable output, not structured interchange |
| Standalone HTML | Output only | HTML output with guarded photo sidecars where applicable |
| HTML web book | Output only | Category-oriented publication output; no importer implied |
| Clipboard | Output only | Copy via an explicitly selected supported output representation |
| Print / page layout | Output only | Presentation path, not a file-interchange guarantee |

## Field fidelity and loss reporting

The normative per-format declarations are in [the Format Support Matrix](../formats/compatibility-matrix.md). Each field is classified as mapped, omitted/lost, unsupported, or unknown. Unknown is a real status, not an implicit promise. Export previews must identify the affected recipe fields and associated media/sidecars before the user confirms an output that loses information.

The warning categories are `LOSS_NONE`, `LOSS_PARTIAL`, `LOSS_METADATA`, `LOSS_MEDIA`, `LOSS_STRUCTURE` and `LOSS_UNKNOWN`. `LOSS_NONE` is allowed only after field-level tests pass for the exact format version and selected data. Warnings must state what is lost, not merely display a generic warning.

## Golden fixtures and verification policy

Use original synthetic fixtures only. The [Golden Fixture Strategy](../formats/golden-fixture-strategy.md) defines canonical synthetic recipes, format/version metadata, deterministic parser and exporter tests, malformed-input tests, semantic comparison, sidecar checks and reporting. No real user recipe collections or unlicensed third-party images may be used.

Native-format acceptance requires coverage of every supported model field, relationships, version handling, unknown-content behavior and both `.kreml` and `.kre` packaging. Failure of any required native fidelity check blocks a release. External formats are reported independently; support for one format does not imply support for another.

## Consequences

- Historical source/handbook declarations remain `CONFIRMED`; historical runtime behavior and full interoperability remain `UNKNOWN` unless separately demonstrated.
- Known omissions and contradictions remain visible in the matrix; they are not silently upgraded to facts about every dialect version.
- No byte-for-byte round-trip promise is made. The Modern contract is semantic and field-based for explicitly tested versions.
- Output-only paths cannot be presented as import/export formats.
- CookML is not part of the 0.x compatibility promise.
- G3 implementation authorization is still required for every implementation task, including KRE-053–058. This ADR grants no source, build, dependency, data-access, merge or release authority.

## Decision and gate effect

`ACCEPTED — AGGREGATE G2 (KRE-034, 2026-12-14)`, reaffirming the previously recorded ADR-specific Option A decision. The cross-ADR review accepts the format directions, field-loss declarations, synthetic fixture strategy and native-fidelity release blocker as written. Historical runtime interoperability remains `UNKNOWN` until independently verified; no historical round-trip claim is made. G3 and G4 remain `NOT GRANTED`.
