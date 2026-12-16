# Shared Catalogue Management

- **Status:** `KRE-044 BACKEND PATCH DELIVERED; NATIVE RUST AND UI VALIDATION PENDING`
- **Architecture:** Rust-owned application use cases, transaction-scoped repository contracts, SQLite persistence.
- **Domain decisions:** [ADR-0005](../adr/ADR-0005-recipe-and-catalogue-domain-model.md) and [ADR-0006](../adr/ADR-0006-quantity-and-measurement-semantics.md).
- **Storage:** [SQLite physical schema](../architecture/sqlite-schema.md).

## Ownership and scope

Shared catalogue records include ingredient catalogue items, units, preparation methods, hierarchical categories, recipe-credit authors, yield types and ingredient-property definitions. `IngredientGroup` is not a shared catalogue record: ADR-0005 makes it a child of one `Recipe` aggregate, so its editing remains in the recipe editor.

The application owns the `CatalogueUseCases` facade. It opens one Unit of Work transaction per operation and delegates to typed repositories. SQL, schema-specific names and SQLite errors remain inside the persistence adapter.

## Revision and validation rules

Mutable catalogue roots use positive, monotonically increasing revisions. Create operations begin at revision `1`; updates and deletes require the revision returned by the corresponding read. Stale operations return a conflict and never retry or overwrite a newer value.

Category saves validate the complete in-memory hierarchy before writing. Parents must exist, self-parenting and indirect cycles are rejected, and category links on recipes remain untouched by reparenting. A category cannot be deleted while it has child categories or recipe/category associations.

An author cannot be deleted while recipe-credit rows reference it. A preparation method cannot be deleted while ingredient preparation assignments or contextual weight conversions reference it. A yield type cannot be deleted while recipes use it; the existing database trigger continues to reject changes that would leave a unit-bearing yield without a unit. An ingredient property cannot be deleted while ingredient-property values reference it. A unit cannot be deleted while recipes, ingredient entries, generic conversions, contextual weight conversions or ingredient-property values refer to it.

Delete operations report a typed `Referenced` error with the dependent-row count. They do not cascade through shared catalogue data or silently clear associations.

## Units and aliases

A unit has a canonical name, symbol and physical dimension. Unit aliases are stored as a separate case-insensitive association table. Canonical names, symbols and aliases share one namespace: an alias cannot shadow an existing canonical name or symbol, and a unit cannot be inserted or renamed to shadow an existing alias. Alias updates are performed in the same Unit of Work transaction as the unit revision update.

No alias is treated as evidence of a conversion. Generic conversion definitions remain explicit and dimension-compatible; ingredient-specific mass/volume/count conversion remains a separate contextual relation.

## Ingredient properties

Property definitions preserve semantic kind (`nutrient`, `physical`, `other`), dimensional kind (including dimensionless scalar), and measurement basis (`per_unit`, `per_100g`, `per_100ml`, `absolute`). Property-value rows remain attached to ingredient catalogue items. Existing SQLite triggers continue to prohibit changing a referenced property's dimension or basis while values use it.

## Schema evolution

Migration `0003_catalogue_maintenance` is append-only. It adds revisions to preparation methods, categories, authors, yield types and ingredient-property definitions, adds the unit-alias table, and installs deterministic case-insensitive collision and revision-advance triggers. Migrations `0001` and `0002` are not modified. Existing catalogue rows begin at revision `1`.

## Validation status and known limits

The implementation patch adds typed create/read/update/delete use cases and SQLite repository operations for categories, authors, preparation methods, yield types, properties and units, along with unit aliases. Ingredient catalogue create/update/delete continues to use the KRE-041 repository and receives an explicit dependent-row delete guard.

The remaining KRE-044 acceptance work is not represented as complete by this document: merge preview/merge workflows for each shared entity and native Qt Widgets catalogue editors still require implementation and UI tests. Rust formatting, tests, Clippy and the Qt build/smoke test are `NOT RUN` when the pinned toolchains are unavailable. Do not treat this patch as validated or release-ready until those checks pass.

All tests use synthetic IDs and synthetic values. No real recipe collection, historical fixture, legacy database, external service or upstream source material is used.
