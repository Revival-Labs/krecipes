# KRecipes Modern — Golden Fixture Strategy

- **Status:** `APPROVED TEST DESIGN — ADR-0003 ACCEPTED 2026-12-14; TEST EXECUTION NOT AUTHORIZED`
- **Policy:** Option A — Evidence-bounded Functional Parity
- **Related:** [ADR-0003](../adr/ADR-0003-functional-parity-and-interchange-compatibility.md), [Format Compatibility Matrix](compatibility-matrix.md), EVIDENCE-0019

## 1. Purpose and non-claims

Golden fixtures define deterministic, reviewable compatibility contracts for explicitly supported Modern format versions and variants. They do not prove historical runtime behavior, reconstruct undocumented upstream intent, or establish compatibility with every file bearing a familiar extension.

All fixtures must be synthetic and independently authored. Do not use real user recipe collections, personal data, copied legacy fixture payloads, unlicensed third-party photos, or redistributed upstream assets. A future implementation task must separately authorize fixture creation and testing within its G3 scope.

## 2. Canonical synthetic recipe corpus

Maintain a canonical, format-neutral recipe fixture set with a human-readable expected semantic representation. It must include:

1. A minimal recipe with title, one ingredient, one instruction and a basic yield.
2. A full-featured recipe with multiple ordered ingredients, amount ranges, fractional quantities, units, ingredient groups, preparation methods, substitutions, multiple instruction steps, categories, author/contributor, preparation time, yield type/range and ratings/comments/criteria.
3. A recipe with Unicode text, combining marks, punctuation, non-Latin scripts, emoji where valid, multiline text, markup-looking text and characters requiring escaping.
4. Boundary values: empty optional fields, long title/instruction, zero and fractional amounts where valid, large but permitted values, missing units, multiple categories, duplicate names and ambiguous references.
5. Media cases using original synthetic images: no photo, one photo, multiple photos, missing sidecar, duplicate filename and a deliberately invalid/path-like media name.
6. Properties/nutrition cases with complete, approximate, incomplete and unknown values; these must preserve their completeness status rather than invent values.
7. Unsupported/extension cases: unknown native XML element/attribute, unknown archive entry, unknown external directive, unsupported version marker and invalid encoding.

Each fixture has a stable ID, fixture schema version, source format/version/variant, declared encoding and line-ending convention, expected import outcome, expected warnings/loss codes and a cryptographic digest. Fixture metadata must not contain secrets or personal data.

## 3. Fixture layers

| Layer | Contents | Purpose |
|---|---|---|
| Canonical semantic fixtures | Format-neutral synthetic recipes and expected semantic values | Establish the expected Modern model meaning independent of serialization |
| Import golden files | Synthetic files for each explicitly supported input version/variant | Check parser mapping, validation, warnings and safe failure |
| Export golden files | Expected deterministic output for selected canonical recipes | Check formatting, ordering, encoding and loss-report accuracy |
| Malformed/security fixtures | Truncated, oversized, deeply nested, invalid-encoding, duplicate, traversal-like and contradictory inputs | Ensure fail-closed parsing and safe filesystem behavior |
| Sidecar fixtures | Synthetic photo payloads and expected manifest/digests | Validate asset association, completeness and path safety |
| Regression fixtures | Minimal reproductions of previously fixed defects, with provenance and expected result | Prevent regressions without storing production data |

Never create a fixture by copying a historical sample merely because its license or provenance is uncertain. Recreate only the necessary format pattern from independently authored synthetic values and document its dialect reference.

## 4. Import verification

For each declared input version/variant:

- Assert format detection and exact variant classification.
- Compare every mapped field to the canonical semantic fixture.
- Assert every omitted or unsupported field creates the documented loss/unsupported report.
- Verify unknown fields are retained in a safe extension representation or produce an explicit warning; never silently discard them.
- Verify units, quantities, ranges, ordering, groups, substitutions, categories, author, yield, timing, ratings, media and metadata according to the matrix.
- Verify encoding detection/conversion and Unicode preservation. Invalid or unsupported encodings must fail clearly; replacement characters must not be introduced silently.
- Verify duplicate detection, relationship resolution and preview/commit behavior.
- Verify malformed files, oversized inputs, archive traversal, decompression limits, excessive nesting and parser errors leave no partial writes unless a separately designed staged-import contract is explicitly confirmed by the user.

Import tests must not access the network, launch external services or open real user databases.

## 5. Export verification and loss reports

For each output adapter and supported version:

- Generate output from canonical semantic fixtures.
- Compare normalized semantic output where a parser is available; compare deterministic bytes only where the serialization contract itself requires stable formatting.
- Assert the output includes every field marked mapped for that adapter and omits only fields explicitly marked lost/unsupported.
- Assert the generated loss report names the actual fields and media affected by the selected recipe.
- Assert `LOSS_NONE` is impossible while any selected field has `UNKNOWN` coverage.
- Verify output encoding, escaping, line endings, deterministic ordering and safe filename generation.
- For HTML and web-book exports, verify HTML escaping, link/path safety, photo sidecar completeness and manifest/digest consistency.
- For clipboard and print, test the selected formatter/layout path separately; do not assert that clipboard or print is a structured import format.

## 6. Round-trip and fidelity rules

Round-trip means a **Modern semantic comparison** of the documented supported field set for one named format version/variant. It does not mean byte equality, proof of historical behavior, or universal compatibility across vendor dialects.

| Format class | Required verification |
|---|---|
| Native `.kreml` | Import → export → import semantic equality for every required supported Modern model field; unknown-field retention/report behavior; version checks |
| Native `.kre` | The same semantic checks plus archive structure, compression, entry validation, size limits and embedded `.kreml` checks |
| External import/export formats | Independent import and export coverage reports; semantic cycle comparison only for fields declared mapped in both directions; all known losses asserted |
| Import-only formats | Import mapping and omission/error assertions; no export or round-trip test is implied |
| Human-readable output | Snapshot/readability, escaping, encoding, sidecar and print-layout checks; no import or round-trip claim |

Native fidelity is a release blocker. External format results are reported separately and by exact tested version/variant. One passing fixture does not establish coverage for all files using the same extension.

## 7. Required test and report outputs

Each future G3 implementation task must produce:

- A fixture manifest with stable IDs, source version/variant, encoding, digest and synthetic provenance.
- A per-format field-coverage report linked to the matrix.
- A deterministic test report with toolchain/test versions and exact commands.
- A loss-warning report containing the affected fields for each exported fixture.
- A malformed-input/security test summary.
- A list of untested versions, variants and unknown fields.

Test results must distinguish `PASS`, `FAIL`, `NOT RUN`, `NOT APPLICABLE` and `UNKNOWN`. Never convert `NOT RUN` into a pass or treat test-source presence as test execution.

## 8. Data safety and governance

- Fixtures must be synthetic and independently authored.
- Do not copy upstream fixture files, source code, assets or images into this repository.
- Do not use personal recipe collections or private configuration.
- Do not run legacy binaries or scripts.
- Test only in disposable isolated test environments with no production data.
- Creating fixtures, implementing adapters and running tests require separate G3 authorization naming exact files, tools, commands, tests and exclusions.
- Merge and public release require separate G4 review and approval.
