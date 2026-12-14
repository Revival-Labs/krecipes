# EVIDENCE-0019 — User Workflows and Import/Export Formats

- **Evidence ID:** `EVIDENCE-0019`
- **Evidence type:** `SOURCE_CODE / DOCUMENTATION / TEST_SOURCE / UI_WORKFLOW / FORMAT_MAPPING`
- **Project:** KRecipes
- **Canonical upstream:** <https://invent.kde.org/unmaintained/krecipes>
- **Readable source reference:** <https://github.com/KDE/krecipes>
- **Source commit:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Source tree:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Source capture:** `20261213T123713Z`; preserved-capture metadata and SHA-256 are in [EVIDENCE-0013](EVIDENCE-0013-kde-invent-preservation-capture.md).
- **Related evidence:** [EVIDENCE-0017](EVIDENCE-0017-source-tree-and-component-boundaries.md), [EVIDENCE-0018](EVIDENCE-0018-recipe-data-model-and-persistence.md)
- **Related AAR:** [AAR-0004 — User Workflows, UI Behavior, and Import/Export Formats](../aar/AAR-0004-user-workflows-and-import-export-formats.md)
- **Related issue:** `KRE-012`
- **Capture date:** `2026-12-13`
- **Capture method / responsible tool:** Read-only GitHub source/reference viewer via the connected GitHub integration; no source files were executed or modified.
- **Integrity / identity:** All source links below pin the commit SHA. [EVIDENCE-0014](EVIDENCE-0014-kde-invent-file-level-license-inventory.md) records exact `master` tree identity between the captured KDE Invent snapshot and the readable GitHub reference copy at this revision.
- **Limitations:** Static inspection only. The handbook is documentation evidence; source is implementation evidence; test programs are test-source evidence only. No application, test, database, importer, exporter, backup or restore operation was run.

## 1. Source identity and locator rule

The primary project source is KDE Invent. The code was read through the separate GitHub reference copy at the immutable commit above because it provides a readable file view. The captured source tree equality at this `master` snapshot is recorded in EVIDENCE-0014. This does not claim complete equivalence of all refs/history or any later source state.

The following locators use the immutable source commit:

- GitHub reference view: `https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/<path>#Lx-Ly`
- Canonical KDE Invent view: `https://invent.kde.org/unmaintained/krecipes/-/blob/d67998d70c2544d4d869b636558d9283215757ad/<path>#Lx-Ly`

The links in the sections below use the readable GitHub view and fixed commit; the KDE Invent repository remains the canonical source identity.

## 2. User handbook observations

The pinned `doc/index.docbook` contains the KRecipes user handbook. Its section map includes:

| Handbook section | Source location | Direct observation |
|---|---|---|
| Finding and Editing Recipes | [`doc/index.docbook` L177-L328](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L177-L328) | Documents the Find/Edit Recipes component, recipe selection, and advanced-search tab. |
| Advanced search categories and ratings | [`doc/index.docbook` L411-L481](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L411-L481); [`L755-L810`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L755-L810) | Describes category and average/criteria rating searches. |
| Adding recipe ratings | [`doc/index.docbook` L1516-L1602](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L1516-L1602) | Describes the Ratings tab, rater/criteria values, comments and editing/removing ratings. |
| Importing and Exporting Recipes | [`doc/index.docbook` L2038-L2058](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L2038-L2058); [`L2185-L2346`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L2185-L2346) | Documents file import, database import and export to other formats. |
| Exporting Recipes to Other Formats | [`doc/index.docbook` L2346-L2530](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L2346-L2530) | Documents native, text, web/page/book and external interchange outputs and category export examples. |
| Backup and Restore | [`doc/index.docbook` L2538-L2675](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L2538-L2675) | Documents database backup and restore as separate operational actions. |
| Shopping List | [`doc/index.docbook` L2681-L2760](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L2681-L2760) | Documents collection and refinement of recipes/ingredients into a shopping list. |
| Diet Helper | [`doc/index.docbook` L2765-L2968](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L2765-L2968) | Documents diet-conscious recipe/menu planning. |
| Ingredient Matcher | [`doc/index.docbook` L2970-L3100](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L2970-L3100) | Documents finding recipes based on available ingredients. |
| Categories and Preferences | [`doc/index.docbook` L4127-L4180](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L4127-L4180); [`L4259-L4650`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/doc/index.docbook#L4259-L4650) | Documents category management and server, formatting, import/export and performance preferences. |

**Evidence interpretation:** These sections establish that the handbook documents the named workflows. They do not prove that the UI in a running binary matches the handbook or that a described operation succeeds.

## 3. Main UI and navigation source observations

1. [`src/krecipesview.cpp` L55-L103](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L55-L103) shows `KrecipesView` registering its D-Bus object, initializing the DB and constructing the left/right panel layout.
2. [`src/krecipesview.cpp` L109-L157](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L109-L157) creates Find/Edit, Shopping List, Diet Helper, Ingredient Matcher, and the Data submenu for Ingredients, Properties, Units, Preparation Methods, Categories and Authors.
3. [`src/krecipesview.cpp` L176-L257](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L176-L257) constructs recipe input/view/selection, catalogue, shopping, diet, category, author, preparation-method and ingredient-matcher panels.
4. [`src/krecipesview.cpp` L286-L322](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L286-L322) connects user navigation, recipe selection, recipe editor events, and the diet-ready to shopping-list handoff.
5. [`src/krecipesview.cpp` L448-L520](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesview.cpp#L448-L520) switches panels and invokes their reload methods.
6. [`src/krecipesui.rc` L2-L35](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipesui.rc#L2-L35) declares menu actions for file import/database import/export/backup/restore, clipboard, view, tools and page/print setup.

## 4. Recipe editor, search and data API observations

1. [`src/dialogs/recipeinput/recipeinputdialog.cpp` L32-L89](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/recipeinput/recipeinputdialog.cpp#L32-L89) constructs the Recipe, Ingredients, Instructions and Ratings tabs.
2. [`src/dialogs/recipeinput/recipeinputdialog.cpp` L177-L219](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/recipeinput/recipeinputdialog.cpp#L177-L219) loads recipe fields from `RecipeDB` and repopulates editor controls.
3. [`src/dialogs/recipeinput/recipeinputdialog.cpp` L244-L267](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/recipeinput/recipeinputdialog.cpp#L244-L267) updates editor state and calls `database->saveRecipe()`.
4. [`src/backends/searchparameters.h` L17-L62](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/searchparameters.h#L17-L62) declares title/instruction keywords, all-word flags, any-of ingredient/category/author lists, prep-time/yield comparisons and created/modified/accessed time ranges. Rating search fields remain commented out.
5. [`src/backends/recipedb.h` L261-L266](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.h#L261-L266) declares recipe load/search APIs; [`L331-L334`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/backends/recipedb.h#L331-L334) shows recipe save and search signatures.
6. [`src/dialogs/advancedsearchdialog.cpp` L752-L805](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/advancedsearchdialog.cpp#L752-L805) gathers search controls, fills `RecipeSearchParameters` and calls `RecipeDB::search()`.
7. [`src/dialogs/advancedsearchdialog.cpp` L807-L868](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/advancedsearchdialog.cpp#L807-L868) documents additional in-memory filtering for all/without authors, categories and ingredients using case-insensitive wildcard matches. [`L871-L905`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/advancedsearchdialog.cpp#L871-L905) filters by average rating; criterion filtering continues below that range.
8. [`src/dialogs/recipeinput/ratinglisteditor.cpp` L100-L160](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/recipeinput/ratinglisteditor.cpp#L100-L160) loads/creates criteria, adds ratings and emits recipe-changed notifications. `src/dialogs/recipeinput/editratingdialog.cpp` declares rater, criteria, star and comment controls.

## 5. Shopping, diet, matcher and property calculations

1. [`src/dialogs/shoppinglistdialog.cpp` L32-L86](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/shoppinglistdialog.cpp#L32-L86) builds source/destination recipe lists and add/remove/show/clear actions; [`L91-L157`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/shoppinglistdialog.cpp#L91-L157) constructs and refines the in-memory selected-recipe list.
2. [`src/shoppingcalculator.cpp` L24-L81](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/shoppingcalculator.cpp#L24-L81) loads ingredient entries for selected recipes, groups by ingredient ID and tries unit conversion when summing. The file's opening comments specify that the shopping-list input has already been adjusted to the upper amount of any range.
3. [`src/dialogs/refineshoppinglistdialog.cpp` L128-L153](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/refineshoppinglistdialog.cpp#L128-L153) displays the final in-memory ingredient quantities and opens the list view on accept. [`L156-L220`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/refineshoppinglistdialog.cpp#L156-L220) implements add/remove/quantity/unit editing.
4. [`src/dialogs/shoppinglistviewdialog.cpp` L27-L54](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/shoppinglistviewdialog.cpp#L27-L54) displays a sorted list and configures a Print action; [`L61-L107`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/shoppinglistviewdialog.cpp#L61-L107) renders the HTML and invokes printing.
5. [`src/dialogs/dietwizard/dietwizarddialog.cpp` L46-L120](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/dietwizard/dietwizarddialog.cpp#L46-L120) constructs the day/meal selectors and diet wizard. [`L155-L274`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/dietwizard/dietwizarddialog.cpp#L155-L274) creates candidate diets, uses random recipe candidate selection, checks constraints and opens the diet view. [`L288-L400`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/dietwizard/dietwizarddialog.cpp#L288-L400) loads only needed fields, tests category and property constraints and emits diet-ready when the user requests shopping-list creation.
6. [`src/dialogs/ingredientmatcherdialog.cpp` L46-L149](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/ingredientmatcherdialog.cpp#L46-L149) creates available/required ingredient lists and a missing-ingredient limit. [`L261-L355`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/ingredientmatcherdialog.cpp#L261-L355) loads recipe ingredients and classifies complete/partial ingredient-subset matches.
7. [`src/propertycalculator.cpp` L47-L128](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/propertycalculator.cpp#L47-L128) loads per-ingredient properties, normalizes by yield and accumulates values when a unit conversion is available.
8. [`src/dialogs/recipeinput/nutrientinfostatuswidget.cpp` L28-L58](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/recipeinput/nutrientinfostatuswidget.cpp#L28-L58) presents Complete, Intermediate/approximations, Incomplete and Unknown states.

## 6. Preferences and import/export actions

1. [`src/dialogs/preferences/krecipespreferences.cpp` L28-L107](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/preferences/krecipespreferences.cpp#L28-L107) creates Database System, Formatting, Import/Export, Performance and Spell Checking preference pages.
2. [`src/dialogs/preferences/importprefs.cpp` L27-L117](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/preferences/importprefs.cpp#L27-L117) exposes Overwrite Existing, Ask Which Recipes to Import and clipboard format options. CookML appears as a commented-out option.
3. [`src/actionshandlers/recipeactionshandler.cpp` L492-L526](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/actionshandlers/recipeactionshandler.cpp#L492-L526) selects a clipboard exporter from the stored format, loads only the export-supported recipe fields, writes a stream and places the result on the clipboard; an unrecognized or empty filter falls back to Plain Text.
4. [`src/dialogs/preferences/performanceprefs.cpp` L27-L95](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/preferences/performanceprefs.cpp#L27-L95) configures search-as-you-type and limits for displayed categories/elements.
5. [`src/krecipes.cpp` L500-L593](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes.cpp#L500-L593) declares the seven file-import filters, selects the importer based on the current filter, parses selected files, optionally displays a recipe-selection dialog and shows importer warnings after import. A source comment says the warning dialog should permit cancelling the import but currently does not.
6. [`src/krecipes.cpp` L595-L660](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/krecipes.cpp#L595-L660) is the distinct KRecipes database import action.
7. [`src/dialogs/dbimportdialog.cpp` L44-L145](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/dbimportdialog.cpp#L44-L145) constructs the SQLite, MySQL and PostgreSQL source choices; [`L149-L216`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/dialogs/dbimportdialog.cpp#L149-L216) shows the labels and file/server parameter accessors.
8. [`src/importers/baseimporter.cpp` L27-L135](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/baseimporter.cpp#L27-L135) shows direct-import configuration and parse/selection/import sequencing.
9. [`src/importers/baseimporter.cpp` L138-L199](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/baseimporter.cpp#L138-L199) maps/creates ingredient groups, ingredient names, units and preparation methods; [`L201-L315`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/baseimporter.cpp#L201-L315) maps authors/categories/yield/rating criteria, handles title collision preferences and saves recipes. Cancellation in the non-direct path commits already imported entries before returning.
10. [`src/importers/kredbimporter.cpp` L31-L66](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/kredbimporter.cpp#L31-L66) loads categories and recipes from a source KRecipes database with `RecipeDB::Properties` excluded; unit-ratio read/transfer code is within a disabled preprocessor block.
11. [`src/actionshandlers/krerecipeactionshandler.cpp` L172-L197](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/actionshandlers/krerecipeactionshandler.cpp#L172-L197) exports selected recipes or asks to export all currently visible recipes if nothing is selected.
12. [`src/actionshandlers/krerecipeactionshandler.cpp` L262-L331](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/actionshandlers/krerecipeactionshandler.cpp#L262-L331) declares nine visible output filters and dispatches to the format-specific exporters. The `*.cml` filter is commented out, but a dispatcher branch remains. [`L333-L345`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/actionshandlers/krerecipeactionshandler.cpp#L333-L345) shows the separate XSLT print path.
13. [`src/exporters/kreexporter.cpp` L27-L76](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/kreexporter.cpp#L27-L76) sets compressed output for `.kre`, declares all recipe items and writes the native XML header/category structure.
14. [`src/exporters/mmfexporter.h` L15-L29](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/mmfexporter.h#L15-L29) lists Meal-Master omissions/limits; [`src/exporters/mmfexporter.cpp` L33-L85](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/mmfexporter.cpp#L33-L85) confirms supported-item exclusions and title/category/yield limits.
15. [`src/exporters/mx2exporter.cpp` L24-L41](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/mx2exporter.cpp#L24-L41) excludes photos; [`L60-L85`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/mx2exporter.cpp#L60-L85), [`L125-L159`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/mx2exporter.cpp#L125-L159) and [`L160-L178`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/mx2exporter.cpp#L160-L178) show author, ingredient, direction, yield and rating mapping.
16. [`src/exporters/recipemlexporter.cpp` L25-L41](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/recipemlexporter.cpp#L25-L41) excludes photos/ratings; [`L44-L77`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/recipemlexporter.cpp#L44-L77), [`L79-L190`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/recipemlexporter.cpp#L79-L190) show ingredient, category, author, yield/range, preparation and single-step direction mapping.
17. [`src/exporters/rezkonvexporter.h` L15-L29](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/rezkonvexporter.h#L15-L29) claims author loss; [`src/exporters/rezkonvexporter.cpp` L99-L150](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/rezkonvexporter.cpp#L99-L150) excludes photo/rating and confirms title/category caps; [`L200-L212`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/rezkonvexporter.cpp#L200-L212) visibly writes authors, contradicting the header comment.
18. [`src/exporters/plaintextexporter.h` L18-L25](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/plaintextexporter.h#L18-L25) says output is not intended for programmatic import; [`src/exporters/plaintextexporter.cpp` L26-L29](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/plaintextexporter.cpp#L26-L29) excludes photos and [`L124-L127`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/plaintextexporter.cpp#L124-L127) leaves ingredient properties as a TODO.
19. [`src/exporters/htmlexporter.cpp` L85-L120](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/htmlexporter.cpp#L85-L120) declares all recipe items and creates a sibling photo directory for HTML output.
20. [`src/exporters/cookmlexporter.cpp`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/exporters/cookmlexporter.cpp) contains a CookML implementation; the export dialog and clipboard preference sources above show its visible selection paths commented out.

## 7. Importer-specific format observations

- [`src/importers/kreimporter.cpp` L27-L121](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/kreimporter.cpp#L27-L121) opens compressed `.kre` archives, extracts an embedded `.kreml`, verifies the XML root and parses recipe/category nodes. It contains a TODO about checking format-version changes.
- [`src/importers/recipemlimporter.cpp` L24-L93](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/recipemlimporter.cpp#L24-L93) verifies a `<recipeml>` root and reads recipes. [`L77-L88`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/recipemlimporter.cpp#L77-L88) explicitly ignores description/equipment/nutrition/diet-exchanges; [`L95-L173`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/recipemlimporter.cpp#L95-L173) maps selected head/ingredient fields and ignores several nested notes/descriptions/version fields.
- [`src/importers/mxpimporter.cpp` L26-L59](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/mxpimporter.cpp#L26-L59) recognizes ordinary MXP, Generic and Mac headers; [`L352-L362`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/mxpimporter.cpp#L352-L362) returns explicit unsupported-format errors for Generic and Mac.
- [`src/importers/nycgenericimporter.cpp` L27-L47](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/nycgenericimporter.cpp#L27-L47) requires `@@@@@`; [`L52-L110`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/nycgenericimporter.cpp#L52-L110) maps title, categories, ingredients, instructions and optional contributor/preparation-time/yield while skipping NYC nutrition annotation lines.
- [`src/importers/mmfimporter.cpp` L27-L55](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/mmfimporter.cpp#L27-L55) detects several Meal-Master header variants.
- [`src/importers/rezkonvimporter.cpp` L28-L55](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/importers/rezkonvimporter.cpp#L28-L55) searches Rezkonv recipe boundaries and parses each detected block.

## 8. Import/export test-source observations

The directory `src/tests/import-export` contains `checks.h`, `importertest.h`, `exportertest.h`, `kretest.cpp`, `mmftest.cpp`, `mx2test.cpp`, `mxptest.cpp`, `nyctest.cpp`, `recipemltest.cpp`, `rezkonvtest.cpp`, and text fixtures.

- [`src/tests/import-export/checks.h` L94-L154](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/checks.h#L94-L154) compares ingredient names, amounts, ranges, units, groups, preparation methods, substitutes and recipe title/yield/instructions/photo/preparation time/categories/authors. [`L177-L195`](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/checks.h#L177-L195) compares ratings, comments, raters, criteria names and scores. The comparer does not inspect recipe property totals, timestamps or persisted IDs.
- [`src/tests/import-export/exportertest.h` L25-L38](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/exportertest.h#L25-L38) writes a supplied recipe list through `BaseExporter::writeStream()` to a local test file.
- KRE: [`kretest.cpp` L184-L208](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/kretest.cpp#L184-L208) checks a parsed fixture and a `.kreml` export/re-import. The exporter is constructed with `.kreml`, not `.kre`.
- Meal-Master: [`mmftest.cpp` L129-L150](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/mmftest.cpp#L129-L150) checks importer and exporter/re-import; expected recipe data is normalized to the fields the format carries.
- MX2: [`mx2test.cpp` L128-L149](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/mx2test.cpp#L128-L149) checks importer and exporter/re-import.
- RecipeML: [`recipemltest.cpp` L145-L166](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/recipemltest.cpp#L145-L166) checks importer and exporter/re-import.
- Rezkonv: [`rezkonvtest.cpp` L144-L203](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/rezkonvtest.cpp#L144-L203) checks importer and exporter/re-import, and intentionally adjusts unit strings to German before the final comparison.
- MXP: [`mxptest.cpp` L38-L126](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/mxptest.cpp#L38-L126) contains importer-only fixture/comparison source.
- NYC Generic: [`nyctest.cpp` L38-L110](https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/tests/import-export/nyctest.cpp#L38-L110) contains importer-only fixture/comparison source.

**Critical limitation:** Presence of test source does not establish that it compiles or passes. No test was run for this evidence record. The test set does not include importer/exporter pairs for HTML, HTML book, Plain Text, CookML or KRecipes database import. It does not prove exhaustive format compliance or full-fidelity round trips.

## 9. Related data/persistence baseline

The `RecipeDB` API and recipe/domain persistence structure are documented in [EVIDENCE-0018](EVIDENCE-0018-recipe-data-model-and-persistence.md) and [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md). KRE-012 does not re-inventory the 21 SQL tables or database migration functions. It relies on that earlier record for recipe, ingredient, category, author, rating and property entities.

## 10. Claim register

| Claim | Status | Basis / limits |
|---|---|---|
| The UI source constructs search, recipe editor/view, shopping, diet, matcher and catalogue-maintenance panels around `KrecipesView`/`RecipeDB`. | `CONFIRMED` | Source locations in sections 3–5. Runtime display and actual results are unverified. |
| The handbook documents recipe CRUD, search, ratings, imports/exports, shopping list, diet helper and ingredient matcher. | `CONFIRMED` | Handbook section map in section 2; this is documentation evidence, not runtime verification. |
| Seven file filters are wired to file-importer subclasses, with a separate KRecipes database import action. | `CONFIRMED` | `src/krecipes.cpp` L500-L600. |
| The file-export dialog exposes nine visible filters/modes and a separate XSLT print path. | `CONFIRMED` | `krerecipeactionshandler.cpp` L262-L345. |
| CookML class exists, but its ordinary file/clipboard selection controls are commented out in inspected UI/preferences. | `CONFIRMED` | Source implementation, dialog and preferences paths; hidden external callers are `UNKNOWN`. |
| KRecipes database import reads recipes with properties excluded and has unit-ratio transfer disabled. | `CONFIRMED` | `kredbimporter.cpp` L31-L66. Actual affected records are `UNKNOWN`. |
| The tested format-pair source programs demonstrate complete general round-trip guarantees. | `CONTRADICTED` | The shared comparer omits properties/metadata IDs; fixtures are representative; tests are unexecuted; several formats have no pair tests. |
| Rezkonv exporter drops authors. | `CONTRADICTED` | Header comment says so, but implementation emits authors at `rezkonvexporter.cpp` L200-L212 and supported-item mask does not exclude them. |
| Shopping lists are always transient and cannot be persisted. | `UNKNOWN` | The inspected UI/calculator path is in-memory and no save method was found there; whole-tree persistence absence is not established by this record. |
| The app actually behaves as documented and all identified workflows succeed in a live build. | `UNKNOWN` | No application was built or executed. |

## 11. Handling and limitations

- This evidence records source and handbook observations only; it is not an acceptance decision or product guarantee.
- The source snapshot is pinned; no claims are made about other commits or released binaries.
- No importer/exporter/test was executed. No format file was converted or round-trip trial performed.
- No real database was opened, read, backed up, restored, modified or migrated.
- No dependencies were installed; no build or test was run.
- No source file, build file, schema, public interface or application data was changed.
- The generated KRE-012 change set adds only original project documentation and register entries; it does not redistribute upstream source or assets.
