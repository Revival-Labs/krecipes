# Recipe Browsing and Search

- **Issue:** `KRE-046` (#38)
- **Status:** `IMPLEMENTATION PATCH PREPARED — RUST/Qt VALIDATION PENDING`
- **Baseline:** `main` at `1ecdeee7ecc740c3fa1fa9633b777090481d1da633e7b3110cafb9eb71209c35`
- **Decision:** [ADR-0009](../adr/ADR-0009-recipe-browsing-and-search.md), accepted at G2 on `2026-12-16`
- **Data rule:** synthetic recipes, instructions, catalogue rows and associations only.

## 1. Query contract

The application-facing API is `RecipeQuery` plus `RecipeSummaryPage`. It accepts literal text, zero or more category IDs, author IDs and ingredient catalogue IDs, a closed sort enum, direction, page size and an optional opaque `RecipeCursor`. Callers cannot supply SQL identifiers, expressions or predicate fragments.

| Input | Meaning |
|---|---|
| Text | Literal substring in title OR the ordered concatenation of instruction steps. Empty/whitespace-only disables text search. |
| Categories | Any selected category or descendant matches. Multiple selections are ORed. |
| Authors | Any selected recipe credit matches. Multiple selections are ORed. |
| Ingredients | Any selected catalogue identity linked to a recipe line matches. Multiple selections are ORed. |
| Filter groups | Active text/category/author/ingredient groups are ANDed. An empty group is inactive. |
| Sort | `Title`, `UpdatedAt`, `CreatedAt` or `PreparationTimeMinutes`; direction is explicit. |
| Page size | Defaults to 50 and is clamped to 1..=200. |
| Cursor | Last sort value plus recipe ID; must match current sort and direction. |

Primary sort keys are followed by `RecipeId ASC`. Title uses `COLLATE NOCASE`; UTC timestamps use ISO text ordering. Missing preparation time sorts as `-1`, so it is first ascending and last descending. The default query is title ascending. Recently accessed sorting remains deferred to KRE-048.

The Qt Library page uses cursor pages and never computes offsets. The legacy offset builder remains for existing internal callers. Changing filters or sort clears the cursor. Cursors give stable ordering for unchanged data, not a transaction snapshot across a sequence of page requests; a concurrent edit that changes a sort key may move that row between page requests.

## 2. FTS5 index and maintenance

Migration `0006_recipe_browsing_search` is append-only after schema version 5. It adds `recipe_search_documents`, an FTS5 external-content table keyed by its integer rowid, and the `recipe_search_fts` virtual table with the trigram tokenizer. The recipe's full-width unsigned ID remains its existing 8-byte BLOB and is not narrowed into FTS rowid.

The migration backfills title and ordered instructions for all existing synthetic/Modern recipe rows, rebuilds the FTS index, then installs triggers to keep it current on recipe insert/title update/delete and instruction-step insert/update/delete. Instruction aggregation is ordered by the step's `position`. Recipe deletion removes its search document through the existing foreign-key cascade; the document delete trigger removes the matching FTS row.

For text of at least three Unicode code points, the query is escaped as a quoted FTS phrase and bound as a value. The trigram tokenizer is case-insensitive; diacritics remain significant. Text shorter than three code points uses the registered deterministic `krecipes_lower()` SQLite scalar and `instr()` fallback. The scalar uses Rust Unicode lowercase mapping, so the short-query path follows the same literal and case-insensitive contract. It may scan the search-document table; the desktop query still runs outside the GUI thread.

`rusqlite` uses the pinned bundled-full feature set so FTS5 is available with the same bundled SQLite runtime. No external tokenizer, runtime service, database server or new crate dependency is introduced. Existing schema migrations `0001` through `0005` are unchanged.

## 3. UI execution and selection

`RecipeListModel` is a `QAbstractTableModel` with explicit ID and revision roles. The page uses a 250 ms search debounce, a global `QThreadPool` worker, and a request-generation counter. The worker calls the narrow CXX bridge query service and returns JSON; `QMetaObject::invokeMethod` queues the result to the GUI thread. If the page was destroyed, its `QPointer` guard prevents a callback into a dead widget. The shared query-service lifetime is retained by the worker.

Filter-option loading also runs in a worker. Thus opening the page does not synchronously enumerate the category, author and ingredient catalogues. Filter reset clears the text, all checked IDs and the sort selection, then starts a fresh first-page request.

Selection is based on `RecipeId`. On replacement, the current ID is restored only if it remains in the returned rows; otherwise selection and current index are cleared. Appending a cursor page does not reset current selection. The list is single-selection; multi-selection actions and category-navigation workflows remain outside KRE-046.

The query service opens the managed profile through `SqliteBackupPort` and obtains its Unit of Work. It therefore uses the active-generation pointer and migrates an older supported profile in place before querying. It does not open legacy databases or bypass backup/profile management.

## 4. Performance validation

The representative synthetic test creates 10,000 recipes, one instruction per recipe and 100,000 ingredient rows. It warms the database through the normal UOW path, executes 30 identical indexed searches, reports p50/p95/maximum and asserts the approved p95 target of 500 ms. The CI/runtime environment and SQLite cache state affect timing; a passing test in an arbitrary environment is evidence only for that environment.

The owner-approved NFR targets remain:

| Measurement | Target |
|---|---:|
| Initial library page p95 | ≤ 2 seconds |
| Recipe search p95 | ≤ 500 ms |
| Synchronous GUI stall | ≤ 250 ms |
| Search timing repetitions | At least 30 (report p50, p95 and max) |

The Qt test verifies asynchronous initial query completion and filter reset. The model test verifies stable ID roles and append/replace behavior. Rust tests verify literal title/instruction matches, short-query fallback, filter group intersection, recursive category matching, cursor continuity, cursor/sort mismatch rejection and the representative performance workload.

## 5. Boundaries

KRE-047 owns advanced `all`/`any`/`without` predicates, comparisons, date ranges, rating filters and saved criteria. KRE-048 owns multi-selection actions, category navigation and further collection organization. KRE-046 provides the basic multi-value filters, query sorting and selection-preserving list foundation only.

All fixture content is generated in temporary databases. No existing user database is read, imported or migrated by the test suite. An existing Modern profile is schema-upgraded only through the append-only application migration chain.
