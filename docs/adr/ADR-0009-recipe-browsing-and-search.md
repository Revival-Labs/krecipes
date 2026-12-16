# ADR-0009 — Recipe Browsing, Search and Pagination

- **Status:** `ACCEPTED — G2 (2026-12-16)`
- **Owner selection:** 1B FTS5 trigram; 2B multi-value filters; 3B expanded sorting and cursor pagination; 4A C++ Qt model with asynchronous Rust query service.
- **Date:** `2026-12-16`
- **Decision owner:** Human Project Owner
- **Related:** KRE-046 (#38), KRE-047 (#39), KRE-048 (#40), ADR-0001, ADR-0002, ADR-0005, ADR-0007, ADR-0008.

## Context

KRE-046 needs predictable browsing over the owner-approved synthetic workload of 10,000 recipes and 100,000 ingredient records. Existing `RecipeQuery` only supported title matching, one category, one ingredient, two sort keys and offset paging. The Library page was a placeholder. Search must remain inside the Rust application/persistence boundary and must not block Qt's GUI event loop.

## Decision

### Text matching

- Search is a literal contiguous-substring query over both recipe title and the ordered concatenation of instruction steps. It is not token/term search and does not apply relevance ranking.
- Schema version 6 maintains an external-content FTS5 table using the `trigram` tokenizer. Queries of at least three Unicode code points are passed as a quoted FTS phrase; embedded quotes are escaped. User text is always bound data, never SQL or FTS syntax.
- Queries shorter than three Unicode code points use a deterministic scalar-lowered literal-substring fallback because FTS5 trigram MATCH has a three-code-point minimum.
- Empty or whitespace-only text disables the text predicate. The stored text is not rewritten or normalized by search.
- The trigram tokenizer is case-insensitive and keeps diacritics significant. The short-query fallback applies Rust Unicode lowercase mapping on both operands; it uses the same literal-substring rule.

### Filters

- Multiple category IDs, author IDs and ingredient catalogue IDs may be selected.
- Values within each filter group are combined with `OR`; active filter groups are combined with `AND`.
- Selecting a category includes that category and all descendants in its current hierarchy. Category expansion is recursive and duplicate-free.
- Author matching uses recipe-credit associations. Ingredient matching uses recipe ingredient entries linked to the selected catalogue identity; free-text-only entries without a catalogue link do not satisfy an ingredient-ID filter.
- An empty group is inactive. Clearing filters removes text and all selected IDs and resets pagination.
- This does not add the advanced `all` / `any` / `without` predicate language, range comparisons or saved presets owned by KRE-047.

### Sorting and paging

- Supported sort keys are title, last modification, creation time and preparation minutes. Recently accessed sorting is deferred to KRE-048.
- Direction is explicit. `RecipeId ASC` is always the final tie-breaker, including for descending primary sort order.
- Title uses case-insensitive SQLite ordering. ISO UTC timestamps are ordered lexicographically. Missing preparation minutes use `-1`, so they precede populated values in ascending order and follow them in descending order.
- The default is title ascending. The desktop page requests 50 rows; the repository clamps requested page sizes to `1..=200`.
- Cursor pagination uses the last row's sort key plus recipe ID. Cursors are bound to their sort key and direction; a mismatch is rejected. Filter or sort edits discard the prior cursor and restart from the first page.
- The existing offset API remains as a compatibility surface for older internal callers. The Library UI uses cursor pagination.
- A cursor provides deterministic continuation for an unchanged result set; it is not a multi-page database snapshot. Concurrent edits that change a row's sort key may move that row between page requests. The ID tie-breaker prevents ambiguity for equal keys.

### Qt and Rust boundary

- Qt owns a `QAbstractTableModel` and the Library page controls. Rust owns query parsing, typed filter IDs, use cases, cursor validation and SQLite execution.
- The Rust query handle is created against the managed local profile via the existing SQLite backup/profile adapter. It does not open a legacy store or bypass the active-generation pointer.
- Search and filter-option loading run on `QThreadPool`; results return to the GUI thread through queued invocation. A monotonically increasing request generation discards stale results.
- Selection is keyed by `RecipeId`, not row index. When a refreshed page still contains the selected ID, selection is restored; otherwise it is cleared. Appending a page does not disturb an existing selection.
- The page exposes search, multi-select category/author/ingredient filters, sort direction, clear/reset and load-more. Recipe detail/edit workflows remain separate.

## Alternatives considered

| Area | Selected | Not selected | Reason |
|---|---|---|---|
| Text search | FTS5 trigram | Full collection scan; token-only FTS | Literal substring semantics with an index for representative queries. |
| Filters | Multi-value groups with OR within group and AND across groups | Single-value filters; advanced all/any/without language | Useful multi-select behavior without duplicating KRE-047's predicate model. |
| Paging | Composite keyset cursor | Offset-only paging | Stable continuation and predictable ordering for the desktop list. |
| UI boundary | C++ Qt model + Rust query service | Rust-owned Qt model | Keeps Qt presentation in the native layer and query/domain behavior in Rust. |

## Validation and scope

The acceptance workload remains 10,000 recipes and 100,000 ingredient records. Recipe search p95 target is 500 ms; initial library page p95 target is 2 seconds; GUI synchronous stall target is at most 250 ms. Measurements require at least 30 runs and report p50, p95 and maximum. These are acceptance targets, not claims of measured performance until tests run on the reference environment.

This ADR is a domain-specific G2 decision. It does not amend aggregate KRE-034, authorize KRE-047/KRE-048, grant standing G3 or grant G4. Implementation is limited to AUTH-KRE-0030.
