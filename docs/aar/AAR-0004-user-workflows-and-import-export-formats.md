# AAR-0004 — User Workflows, UI Behavior, and Import/Export Formats

- **Record ID:** `AAR-0004`
- **Concern:** Product workflows, UI composition, import/export formats, mappings, and source-visible data transformations
- **Record status:** `ACCEPTED` — accepted by the Human Project Owner for the bounded, static-source As-Is baseline; limitations remain part of the accepted record.
- **Acceptance:** Accepted with limitations as a source-revision-scoped As-Is description; not runtime verification or a complete behavioral specification.
- **Project:** KRecipes Revival
- **Baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Source capture:** `20261213T123713Z`; capture details are recorded in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).
- **Primary evidence:** [EVIDENCE-0019 — User Workflows and Import/Export Formats](../evidence/EVIDENCE-0019-user-workflows-and-import-export-formats.md)
- **Related evidence:** [EVIDENCE-0017 — Source Tree and Component Boundaries](../evidence/EVIDENCE-0017-source-tree-and-component-boundaries.md), [EVIDENCE-0018 — Recipe Data Model and Persistence](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md)
- **Related AARs:** [AAR-0002 — Source Tree and Logical Component Map](AAR-0002-source-tree-and-component-map.md); [AAR-0003 — Recipe Data Model and Persistence Architecture](AAR-0003-data-model-and-persistence.md)
- **Related issue:** `KRE-012`
- **Author:** AI-assisted static source-inspection draft prepared for Human Project Owner review.
- **Created:** `2026-12-13`
- **Updated:** `2026-12-13` (KRE-017 review submission).
- **Human reviewer / approval:** Nikolay Iankovich (`NYankovich`; self-identified Human Project Owner; GitHub account-to-person linkage not independently verified); Explicit written owner approval in the project conversation dated `2026-12-13`; this repository record is the durable decision record. No external GitHub comment URL was supplied.
- **Open questions:** [KRE-017 Unresolved Question Register](../governance/unresolved-question-register.md), especially `UQ-ARCH-006` and `UQ-ARCH-007`; the Rezkonv `QUELLE` contradiction remains unresolved.

## 1. Summary

The pinned KRecipes source contains a single-application UI organised around `KrecipesView`, a central `RecipeDB*`, and a set of recipe, data-maintenance, search, shopping, diet, matcher, import and export dialogs. The user handbook documents the same broad capabilities, but the handbook is not runtime evidence. Every workflow in this record remains `RUNTIME-UNVERIFIED` because the application was not executed.

The file-import UI dispatches seven recipe-file filters to format-specific importers and provides a separate KRecipes-database import path. The file-export dialog exposes nine visible output choices or modes, including native KRecipes, text, HTML/web book, Meal-Master, RecipeML, MasterCook MX2 and Rezkonv. A CookML exporter is compiled and has a dispatcher branch, but its file-dialog filter and clipboard preference entry are commented out; no normal visible UI selection was found in the inspected paths. Printing also uses an XSLT exporter, which is treated here as a print pipeline rather than a general interchange format.

The source does not support a blanket round-trip guarantee. Some pairs have test-program source that imports a fixture, exports a constructed recipe, re-imports the output and compares selected fields. Those test programs were not run, cover only a single representative fixture each, and omit some domain fields. Other importers have importer-only test programs; several exporters and the database importer have no corresponding import/export test program in the inspected test directory. Format implementations explicitly omit, cap, flatten or otherwise transform data.

## 2. Scope, method, and interpretation rules

This record covers source-supported product workflows and documented user-facing capabilities; UI-to-domain paths; file and database import; export, clipboard and print paths; mapping behavior; format limitations; and existing import/export test-source coverage.

The inspected user documentation is the pinned upstream `doc/index.docbook` user handbook. It describes KRecipes 2.1-era usage and is treated as `DOCUMENTED` evidence only. Source code in the pinned tree is treated as `SOURCE-CONFIRMED` when the path is directly visible in the inspected implementation. Neither category proves that a particular workflow succeeds in a built or running application.

The following workflow labels are deliberately separate from claim-status labels:

- `DOCUMENTED`: a workflow or capability is described by the upstream user handbook.
- `SOURCE-CONFIRMED`: a code path, UI control, data mapping, or implementation is visible in the pinned source.
- `RUNTIME-UNVERIFIED`: the application was not launched and no interactive behavior, database effect, output artifact, or user-observed result was verified.

Claims within this AAR use the repository's fixed evidence vocabulary: `CONFIRMED`, `INFERRED`, `HYPOTHESIS`, `UNKNOWN`, and `CONTRADICTED`.

The source was inspected through the readable `KDE/krecipes` GitHub reference copy at the immutable commit above. [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md) records that its `master` tree matches the captured KDE Invent tree at this revision. KDE Invent remains the canonical source locator; equivalence of every historical ref, hidden object or future state is not asserted.

No application code, script, generator, installer, binary, build configuration, test, database client or database was executed. No dependencies were installed. No real recipe database or personal data was opened. This is a static, read-only investigation under the current documentation-only authorization.

## 3. Application navigation and UI composition

### 3.1 Main navigation

`KrecipesView` constructs a two-panel interface with the left navigation and a stacked right-side panel. The visible navigation includes:

- Find/Edit Recipes;
- Shopping List;
- Diet Helper;
- Ingredient Matcher;
- a Data submenu for Ingredients, Properties, Units, Preparation Methods, Categories and Authors;
- a recipe-edit entry that is enabled and shown when a recipe is being edited.

The view constructs the corresponding dialogs/panels with the same `RecipeDB*` and switches the visible panel through `slotSetPanel()`. Selecting the search, shopping, diet, matcher, ingredient, unit or preparation-method panel invokes its reload path. The constructor connects `DietWizardDialog::dietReady()` to `KrecipesView::createShoppingListFromDiet()`.

**Status:** Navigation and construction are `SOURCE-CONFIRMED`; the handbook documents the principal components; all actual visibility, responsiveness and transition behavior remains `RUNTIME-UNVERIFIED`.

### 3.2 Menu actions

The UI resource declares File actions for file import, database import, export, backup and restore; Edit actions for editing and clipboard copy; View actions for reload and showing a recipe; Tools actions for conversion and merging categories/ingredients; and Settings actions for page and print setup. Preferences are implemented through the Configure dialog rather than a separate runtime service.

### 3.3 UI-to-domain path overview

```mermaid
flowchart TD
  View[ KrecipesView ] --> UI[Dialogs and widgets]
  UI --> DB[RecipeDB API]
  DB --> Model[Recipe / Ingredient / Category / Rating value objects]
  FileImport[File import action] --> Importer[Format-specific BaseImporter]
  Importer --> DB
  DB --> Exporter[BaseExporter and format exporters]
  Exporter --> FileOutput[File / stream output]
  Search[AdvancedSearchDialog] --> SearchAPI[RecipeDB::search]
  SearchAPI --> Results[RecipeList results]
  Results --> ClientFilter[Additional UI-side filtering]
```

This is a simplified source-reference map, not a complete call graph or a claim that every possible interaction is represented. `RecipeDB` remains the principal UI-facing domain/persistence API; see [AAR-0002](AAR-0002-source-tree-and-component-map.md) and [AAR-0003](AAR-0003-data-model-and-persistence.md) for the broader component and persistence context.

## 4. Workflow catalog

| Workflow | Handbook state | Source state | UI-to-domain path and observed behavior | Claim status / gaps |
|---|---|---|---|---|
| Recipe creation and editing | `DOCUMENTED` | `SOURCE-CONFIRMED` | `KrecipesView` creates `RecipeInputDialog`. The editor has Recipe, Ingredients, Instructions and Ratings tabs. Loading calls `RecipeDB::loadRecipe`; saving updates general information, instructions and ingredient entries, then calls `RecipeDB::saveRecipe`. | `CONFIRMED` source path. `RUNTIME-UNVERIFIED`; edit/save validation, error feedback and persistence outcomes were not exercised. |
| Recipe viewing and selection | `DOCUMENTED` | `SOURCE-CONFIRMED` | `SelectRecipeDialog` and recipe-list widgets provide selection and action handling; `RecipeViewDialog` displays a selected recipe. The handbook describes context actions such as edit and add-to-shopping-list. | `CONFIRMED` source components. Exact visible list contents, sorting, shortcuts and view rendering are `RUNTIME-UNVERIFIED`. |
| Basic and advanced recipe search | `DOCUMENTED` | `SOURCE-CONFIRMED` | `SelectRecipeDialog` hosts the recipe list and advanced-search UI. `AdvancedSearchDialog::search()` builds `RecipeSearchParameters`, calls `RecipeDB::search()`, then performs additional in-memory filtering for all/without authors, categories and ingredients and for ratings. | `CONFIRMED` that the source implements these stages. Exact backend query semantics and result ordering require runtime/database characterization. |
| Shopping list | `DOCUMENTED` | `SOURCE-CONFIRMED` | `ShoppingListDialog` collects recipe IDs. `calculateShopping()` loads each recipe's ingredients and sums by ingredient ID, attempting unit conversion. `RefineShoppingListDialog` accepts manual additions/removals/amount or unit edits; `ShoppingListViewDialog` displays and prints the resulting list. | `CONFIRMED` source path. Range values are changed to the upper endpoint before refinement. `INFERRED` as a transient UI workflow: no persistent shopping-list save path was identified in the inspected dialog/calculator; reopen/session behavior remains `UNKNOWN`. |
| Diet Helper / menu generation | `DOCUMENTED` | `SOURCE-CONFIRMED` | `DietWizardDialog` accepts day and meal counts, per-dish category filters and ingredient-property bounds. `createDiet()` loads recipe candidates, randomly selects candidates satisfying the requested category/property constraints, builds a `RecipeList` and displays it. Accepting the diet emits `dietReady`, connected to shopping-list creation. | `CONFIRMED` source algorithm. `RUNTIME-UNVERIFIED`; random candidate selection, incomplete-plan handling and actual nutrient accuracy were not exercised. Recipe choices are not a guaranteed optimized or unique menu across different days. |
| Ingredient Matcher | `DOCUMENTED` | `SOURCE-CONFIRMED` | `IngredientMatcherDialog` lets the user choose available ingredients, enter amount/unit information and set the number of missing ingredients allowed. It loads recipe ingredient data and uses ingredient-list subset/containment checks to show complete and partial matches. | `CONFIRMED` source path. Exact quantity conversion and match ranking are `RUNTIME-UNVERIFIED`; source-level use of amount/unit fields does not establish practical accuracy. |
| Nutrition / ingredient properties | `DOCUMENTED` | `SOURCE-CONFIRMED` | `calculateProperties()` loads ingredient properties from `RecipeDB`, divides ingredient property values by the recipe yield and accumulates totals using unit conversion. `NutrientInfoStatusWidget` has Complete, approximated/intermediate, Incomplete and Unknown states. | `CONFIRMED` source calculation/status path. `INFERRED` that values depend on completeness and correctness of catalogue property/weight/unit data. Actual numerical correctness is `UNKNOWN` without synthetic-data characterization. |
| Ratings | `DOCUMENTED` | `SOURCE-CONFIRMED` | `RatingListEditor` supports adding/editing/removing ratings; `EditRatingDialog` captures a rater, named criteria, star values and a comment. New criterion names are looked up or created through `RecipeDB`. Search supports average-rating and criterion-based filtering. | `CONFIRMED` source path. `RUNTIME-UNVERIFIED`; rating scale interpretation and aggregation behavior were not interactively checked. |
| Categories and catalogue maintenance | `DOCUMENTED` | `SOURCE-CONFIRMED` | Data submenu exposes Ingredients, Properties, Units, Preparation Methods, Categories and Authors. `CategoriesEditorDialog` is part of the view; category tree and recipe/category relationships are loaded through `RecipeDB`. | `CONFIRMED` components and API linkage. Detailed CRUD validation and category-merge behavior were not exercised. |
| Preferences and database setup | `DOCUMENTED` | `SOURCE-CONFIRMED` | `KrecipesPreferences` creates Database System, Formatting, Import/Export, Performance and Spell Checking pages. Import settings include title collision overwrite and direct-import/recipe-selection behavior; performance settings include search-as-you-type and list limits. | `CONFIRMED` settings-page and config-write paths. Effective behavior of settings after restart is `RUNTIME-UNVERIFIED`. |
| Backup and restore | `DOCUMENTED` | `SOURCE-CONFIRMED` | File menu actions call database backup/restore operations through `RecipeDB`; backend-specific mechanisms and format handling are documented separately in [AAR-0003](AAR-0003-data-model-and-persistence.md). | `CONFIRMED` action/API path. This is database backup/restore, not a recipe interchange exporter. No backup or restore was executed. |

### 4.1 Search criteria and implementation split

`RecipeSearchParameters` includes title and instructions keywords and their require-all flags; any-of lists for ingredients, categories and authors; preparation time and yield comparison selectors; and created, modified and accessed date ranges. The advanced-search dialog additionally exposes all-of and without fields for ingredients, categories and authors, plus average-rating or criterion-rating filters.

The source explicitly notes that some refinements would ideally occur in SQL but are applied after `RecipeDB::search()`. The UI filters all/without author/category/ingredient names using case-insensitive wildcard matching and computes average or criterion-based rating filters on the loaded list. Therefore the search path is not a single call to a fully populated SQL predicate. `RecipeSearchParameters` has rating members commented out; rating post-filtering is performed in the dialog code.

**Document/source distinction:** the handbook describes an advanced search `Calendar` section. The inspected advanced-search implementation has created, modified and last-accessed date ranges under metadata, but no distinct calendar control was identified in that dialog. This is recorded as a documentation/source wording or version question, not resolved by assumption.

### 4.2 Shopping-list calculation details

`calculateShopping()` loads only each selected recipe's ingredient data. `sum()` first matches catalogue ingredient IDs, then calls the shared conversion helper to combine quantities if a conversion is available; otherwise it appends another line. The source comments state that ingredient amount ranges are adjusted before calculation and that the shopping list uses the upper value. `RefineShoppingListDialog::loadData()` performs that amount-plus-offset adjustment and clears the offset. The final view sorts the in-memory list and provides a Print action.

No write to `RecipeDB` or a shopping-list persistence table was identified in the inspected shopping UI and calculation path. This supports only an `INFERRED` transient-workflow description; it does not prove that no other code path or external persistence mechanism exists.

### 4.3 Diet and properties calculation details

The diet generator creates a candidate list from stored recipes and filters by selected categories and enabled property ranges. Property totals are computed from ingredient property values through database unit conversion and normalized by yield. If the required property record is absent or conversion cannot be made, the calculation may not contribute that property; the status widget separately distinguishes complete, approximated and incomplete states. The generator selects a random candidate from those that satisfy the current dish's conditions and removes that candidate from the temporary list for the current day. The code does not establish an optimized meal plan, medical suitability, or cross-day uniqueness.

### 4.4 Import workflow behavior

The file import action accepts multiple selected files under one selected filter. It dispatches by the selected filter string, not by an independently verified file type. Depending on the `Import/DirectImport` setting, files are parsed first and a `RecipeImportDialog` lets the user select parsed recipes, or parsing/import proceeds in direct mode. After import, warnings are displayed with a recommendation to verify affected recipes; the warning dialog is explicitly marked in source as unable to cancel the import.

`BaseImporter` normalizes imported recipe/rating IDs, maps ingredients, substitutes, ingredient groups, units, preparation methods, authors, categories, yield types and rating criteria by name, creating missing catalogue entries as needed. `OverwriteExisting` defaults to false; when false, `getUniqueRecipeTitle()` is used to avoid an existing title, while true looks up a same-title recipe for overwrite. The write path wraps a batch in a transaction and disables nested transactions. When a non-direct import is cancelled mid-batch, the code commits the recipes imported up to that point rather than rolling them back. This is a source-confirmed partial-import behavior, not a claim about a specific backend failure mode.

The separate KRecipes database importer connects to an indicated source database, loads its category tree and imports recipes with `RecipeDB::All ^ RecipeDB::Properties`. The code intended to read and transfer unit ratios is inside `#if 0`. Its class comment expects source and destination databases with the same KRecipes structure/version. This path therefore does not establish complete database-to-database copying of all recipe-related data.

## 5. Import/export format matrix

`Input selection` below describes the filter strings wired in the main file-import dialog, not every suffix that a format specification or importer may accept. `Output selection` describes the visible export-dialog filters. Test columns describe test-source presence only; no test was run.

| Format / path | Import entry point and input | Export entry point and output | Observed mapping and limitations | Test-source coverage |
|---|---|---|---|---|
| Native KRecipes / KreML | `KreImporter`; `*.kre`, `*.kreml` | `KreExporter`; compressed `*.kre` or XML `*.kreml` | Exporter declares `RecipeDB::All`, writes recipe and category-structure data, and supports compressed `.kre` packaging. Importer reads `<krecipes>` and KRecipes recipe/ingredient/rating/category structures. Importer contains a TODO to check format-version changes. | `kretest.cpp` has import and `.kreml` export/re-import comparison source. It does not construct the compressed `.kre` exporter path. Not executed. |
| MasterCook MX2 | `MX2Importer`; `*.mx2` | `MX2Exporter`; `*.mx2` | Exporter excludes photos, concatenates author names into one attribute, flattens instructions into one direction step, uses a single rating record when several exist, and exports yield amount/type without a yield range. Ingredient substitutions are not represented by the exporter. | `mx2test.cpp` has import and export/re-import comparison source; fixture expectation itself uses a single author and simplified ingredient structure. Not executed. |
| Meal-Master | `MMFImporter`; `*.mmf`, `*.txt` | `MMFExporter`; `*.mmf` | Exporter excludes photo, ratings and authors. Its source comment and implementation cap title at 60 characters, categories at five, and servings at 0–9999; units without a Meal-Master abbreviation may be omitted. The test's expected data explicitly has no preparation time because the format does not supply it. | `mmftest.cpp` has import and export/re-import comparison source with format-normalized expected recipe data. Not executed. |
| RecipeML | `RecipeMLImporter`; `*.xml`, `*.recipeml` | `RecipeMLExporter`; `*.xml` | Exporter excludes photos and ratings, but writes title, authors as source items, categories, yield/ranges, preparation time, ingredient groups, amounts, preparation methods and substitutes. Directions are emitted as one step. Importer explicitly ignores recipe description, equipment, nutrition, diet exchanges, version, ingredient-division descriptions and notes; unknown tags are logged rather than mapped. | `recipemltest.cpp` has import and export/re-import comparison source. The shared comparer does not check ingredient properties or timestamps/IDs. Not executed. |
| MasterCook Export / MXP | `MXPImporter`; `*.mxp`, `*.txt` | No MXP exporter found | The ordinary MasterCook Export text parser reads title, author, serving size, preparation time, categories, ingredients and instructions. The importer recognizes Generic and Mac signatures but their respective routines return explicit “currently not supported” errors. | `mxptest.cpp` has importer-only fixture/comparison source. Generic/Mac variants are not demonstrated as supported. Not executed. |
| “Now You're Cooking” Generic | `NYCGenericImporter`; `*.txt` | No NYC Generic exporter found | Importer requires a first nonblank line beginning `@@@@@`; parses title, categories, ingredient lines, instructions and optional contributor/preparation-time/yield. NYC Nutrition Analysis and Nutrilink lines are ignored by the inspected parser. | `nyctest.cpp` has importer-only fixture/comparison source. Not executed. |
| Rezkonv | `RezkonvImporter`; `*.rk`, `*.txt` | `RezkonvExporter`; `*.rk` | Exporter excludes photos and ratings; title is truncated at 60 characters and categories capped at five. The header comment claims authors are lost, but `supportedItems()` does not exclude authors and `writeHeader()` writes author names into a `QUELLE` section. The author-loss comment is therefore `CONTRADICTED` by the implementation. | `rezkonvtest.cpp` has import and export/re-import comparison source; the test explicitly normalizes unit names to German before comparing. Not executed. |
| Plain text | No corresponding file importer selected by the import dialog | `PlainTextExporter`; `*.txt` | Export is human-readable and includes title, authors, categories, yield, preparation time, ingredient lines, instructions and ratings; it excludes photos and has an explicit TODO to add ingredient properties. Its class comment says the output is not meant for KRecipes or another program to import. | No plain-text exporter/re-import test program found in `src/tests/import-export`. |
| HTML web page | No HTML importer found | `HTMLExporter`; `*.html` | Exporter declares all recipe items and writes photo files to a sibling `<basename>_photos` directory. The HTML output therefore has an external sidecar dependency for images. No matching import path was found in the file-import dispatcher. | No HTML importer/exporter round-trip test program found in `src/tests/import-export`. |
| HTML web book | No HTML-book importer found | `HTMLBookExporter`; `*` directory/web-book filter | Export path uses the category tree and HTML output machinery to create a web-book representation. No corresponding importer was found. | No test program found in the inspected import/export test directory. |
| CookML | No CookML importer found | `CookMLExporter` class and dispatcher branch for `*.cml`; UI filter line is commented out | The exporter implementation is compiled in the source grouping and the export dispatcher contains a `*.cml` branch. However, the file-dialog filter and clipboard-preference option are commented out. No ordinary visible selection path was identified. Exporter excludes ratings. | No CookML import/export test program found in the inspected test directory. |
| XSLT / print output | Not a file-import format | `XSLTExporter` is called by the print path with a configured style/template | Used to create HTML for printing, with print-layout and print-template preferences. It is not listed as a recipe export-dialog format and no importer is provided. | No XSLT interchange test program found. |
| KRecipes database import | Separate `KreDBImporter` / `DBImportDialog`; SQLite source file or MySQL/PostgreSQL source table/database parameters | No recipe-database exporter in this importer/exporter matrix; database backup is separate | Loads category structure and recipe data from another KRecipes backend, but excludes `RecipeDB::Properties`; unit-ratio transfer block is disabled. Source/destination are expected to have the same KRecipes structure/version. | No `KreDBImporter` test program found in `src/tests/import-export`. |

### 5.1 Clipboard export

The Import/Export preferences page exposes Plain Text, KRecipes KreML, Meal-Master, Rezkonv, RecipeML and MasterCook MX2 as clipboard-format choices. The CookML preference item is commented out. The clipboard action chooses an exporter based on the configured format and otherwise falls back to Plain Text. This is a stream/clipboard path, not a durable file backup. The setting is stored under the `Export` configuration group.

### 5.2 Export selection semantics

The recipe action handler exports selected recipe IDs when a selection exists. If nothing is selected, it obtains the IDs of all currently visible recipes and asks whether to export those. This is not equivalent to an unconditional export of the entire database. The category/web-book path loads the category tree separately. The output path is written through `BaseExporter`; `writeStream()` is also used by the legacy test helper.

## 6. Mapping, truncation, and loss observations

### 6.1 Import mapping into the domain model

The common `BaseImporter` path resets recipe and rating IDs so imported data is not treated as an existing destination row. It resolves or creates ingredient groups, ingredients, units and preparation methods by name; maps substitutes through the same ingredient handling; resolves authors and categories by name; resolves yield types by name; and maps rating criteria by name. Imported recipes are then saved through `RecipeDB`.

This is name-based catalogue reconciliation, not a stable cross-database identity mapping. `BaseImporter::importIngredient()` truncates ingredient-group and unit names to backend-reported maximum lengths before lookup/create. This can change names relative to the source input when a destination backend has shorter limits. `OverwriteExisting` and title uniquification can also change the destination recipe identity/title behavior.

The KRecipes database importer is a distinct special case: it constructs a source backend and reads recipes with the `Properties` bit removed; the source's unit-ratio transfer block is compiled out. This is a confirmed limitation of that import code path, although the actual presence/absence of such data in a particular source database is unknown.

### 6.2 Explicit exporter omissions and transformations

- Meal-Master explicitly drops photos, ratings and authors, truncates title to 60 characters, limits categories to five and restricts servings to 0–9999. The exporter only writes Meal-Master unit abbreviations supported by its unit mapping.
- MX2 drops photos; one source author attribute receives concatenated author names; only the first rating is emitted; instructions are flattened to one step; yield ranges are not represented; ingredient substitutions are explicitly not represented.
- RecipeML drops photos and ratings; instructions are flattened to one step. Importing RecipeML also discards several elements enumerated in the matrix above.
- Rezkonv drops photos and ratings, truncates title to 60 characters and limits categories to five. Its header comment says authors are lost, but the actual implementation emits authors; retain this source contradiction rather than treating the header as authoritative.
- Plain text drops photos and does not output ingredient properties (TODO); its source comment explicitly disclaims machine round-trip use.
- HTML's photo output depends on a generated sidecar directory. Moving or distributing only the HTML file can therefore omit the recipe images. This is an `INFERRED` packaging risk from the source paths, not an observed user incident.
- The native KRecipes exporter reports support for all `RecipeDB::All` items, but `KreImporter` contains an unresolved format-version TODO. The test program uses `.kreml`, not the compressed `.kre` path. No blanket future-version or compressed-archive guarantee is claimed.
- The KRecipes database importer excludes recipe properties and does not transfer unit ratios in the inspected implementation.

### 6.3 Test-source coverage is not test execution

`src/tests/import-export` contains standalone source programs for KRE, MMF, MX2, MXP, NYC Generic, RecipeML and Rezkonv. KRE, MMF, MX2, RecipeML and Rezkonv source programs each include an exporter and re-import their generated stream; MXP and NYC Generic source programs are importer-only. The shared comparer checks recipe title, yield, instructions, photo, preparation time, ratings, categories, authors, ingredient names/amounts/ranges/units/groups/preparation methods and substitutions. It does not compare recipe property/nutrient totals, metadata timestamps or persisted IDs.

These are useful evidence that a narrow set of representative fixtures was intended to exercise import/export mappings. They are not test results: none were executed for this issue. They do not prove all valid dialects, all data fields, every supported database backend, compressed `.kre` packaging, or arbitrary third-party files round-trip. No claim is made that any test currently passes.

## 7. Data-loss and interoperability risks

| Concern | Claim status | Evidence-backed observation | Unresolved impact |
|---|---|---|---|
| Non-native export is lossy | `CONFIRMED` | Exporter supported-item masks and format-specific code/comments omit or flatten photos, ratings, authors, substitutions, ingredient properties, direction steps, categories or yield information depending on format. | Which fields are materially important in a real user collection is `UNKNOWN`; source-level losses must not be mistaken for a full backup. |
| KRecipes database import omits properties and unit ratios | `CONFIRMED` | `KreDBImporter` loads `All ^ Properties`; unit-ratio read and transfer is within `#if 0`. | Actual destination impact depends on the source database contents and use of conversion ratios. |
| MXP variants may be selected but are not all implemented | `CONFIRMED` | The parser recognizes Generic and Mac signatures; those branches return explicit unsupported-format errors. | Whether users encounter these variants is `UNKNOWN`. |
| RecipeML fields are ignored | `CONFIRMED` | Explicit empty branches exist for description/equipment/nutrition/diet-exchanges/version/notes and other elements. | External RecipeML content using these fields may be lost on import; frequency is `UNKNOWN`. |
| Import can commit a partial batch on cancellation | `CONFIRMED` | Non-direct `BaseImporter::importRecipes()` commits entries processed before cancellation; UI warns after import and labels the warning dialog as non-cancellable. | Exact transaction outcome across each backend on failures is outside this UI/format inspection; see [AAR-0003](AAR-0003-data-model-and-persistence.md). |
| HTML and text output are not symmetric inputs | `CONFIRMED` | No corresponding file importer is dispatched for HTML or Plain Text; Plain Text class comment disclaims programmatic import. | User expectations about re-importing human-readable exports are `UNKNOWN`. |
| Rezkonv exporter documentation contradicts source | `CONTRADICTED` | Header comment says authors are lost; `supportedItems()` does not exclude authors and `writeHeader()` writes the author list. | External Rezkonv consumer compatibility and interpretation of the `QUELLE` author block are `UNKNOWN`. |
| Round-trip coverage is incomplete | `CONFIRMED` | Only five format pairs have test-program source; tests cover representative fixtures and a field comparer that omits properties/metadata IDs. | Current test pass/fail state is `UNKNOWN` because tests were not run. |
| Shopping list persistence | `UNKNOWN` | Inspected shopping-list widgets/calculators manipulate in-memory lists and do not call a shopping-list save API. | No conclusion about all possible persistence paths or reopen behavior beyond inspected source files. |

## 8. Unresolved questions

1. Does the UI behavior of KRecipes 2.1 match the handbook exactly, particularly the handbook's `Calendar` description versus the inspected created/modified/accessed date-range controls?
2. Are there additional action/plugin/script entry points for formats or workflows beyond the visible menus and dispatchers inspected here?
3. Are shopping lists intentionally transient across panel switches, application restarts or database reconnects? No save/load contract was found in the inspected classes.
4. What is the intended and externally accepted meaning of the Rezkonv `QUELLE` author section, given the contradiction in the exporter header comment?
5. Which importer/exporter dialects and sample files were used in the historical test environment, and do the test programs still pass when separately authorized and safely run?
6. Are any RecipeML or MasterCook extensions supported beyond the explicit tags and test fixtures inspected here?
7. Does the configured native `.kre` compressed archive round-trip correctly, since the visible KRE test program constructs `.kreml` output?
8. Are ingredient properties/nutrient totals meant to be transferred by KRecipes database import, or are they expected to be recomputed from imported catalogue rows? The current importer explicitly omits recipe properties and skips unit ratios.
9. Are external format consumers expected to preserve the HTML sidecar directory and all referenced images when moving or archiving a web-page export?
10. Which non-native formats are intended for editing/re-import versus publication/printing only? The source provides asymmetric import/export support.

## 9. Implications for later characterization

This record does not propose a replacement UI, data model, persistence technology or interchange format. It records that later data migration or recovery planning must treat each interchange format as its own mapping contract and must not equate exports with full-fidelity database backups.

If future characterization is separately authorized, use synthetic recipes that exercise photos, multiple authors, categories beyond five, long titles, yield ranges, ingredient substitutions, grouped ingredients, unit ratios, ingredient properties, multiple ratings, direction structure and metadata timestamps. Include the native compressed `.kre` archive, native `.kreml`, every importer dialect, all visible exporter modes, clipboard output, database import, and sidecar resource handling. Record the original and resulting field sets; do not infer success from successful file parsing alone.

## 10. Review state and limitations

- This AAR is `ACCEPTED` as a source/test/history inventory within the G1 As-Is baseline; every test group remains `NOT RUN`.
- The source revision and source-tree identity are pinned; the GitHub reference copy's captured tree matches the canonical KDE Invent capture at that snapshot, while broader ref/history equivalence remains outside this record.
- Handbook claims are identified as documentation, not runtime proof.
- Source-level UI and mapping paths are documented with immutable source locators in [EVIDENCE-0019](../evidence/EVIDENCE-0019-user-workflows-and-import-export-formats.md).
- Import/export test programs were read but not executed. No successful test, full round-trip guarantee, format conformance or live application behavior is claimed.
- No database was opened, created, modified, backed up, restored or migrated. No file conversion was run.
- No upstream source, build file, data file or application interface was changed.
- No governance gate or owner decision was changed.

The Human Project Owner accepted this record with limitations for G1. Source-backed observations, contradictions, risks and unknowns remain visible and unresolved.


## Human acceptance — G1

On `2026-12-13`, the Human Project Owner selected **ACCEPT WITH LIMITATIONS** for the six-record As-Is baseline. This AAR is accepted only as a static description of the exact source revision named in its metadata. Its claim classifications, unknowns, contradictions, provenance limitations and execution restrictions are unchanged.

Acceptance does not establish runtime behavior, successful build/test results, historical deployment facts, legal rights, or full-history equivalence. It does not authorize source import, redistribution, implementation, dependency installation, build/test execution, data access, migration, merge, or release. See [G1-REVIEW-KRE-017](../governance/g1-baseline-review-KRE-017.md).
