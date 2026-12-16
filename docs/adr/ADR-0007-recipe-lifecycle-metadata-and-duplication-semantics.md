# ADR-0007 — Recipe Lifecycle Metadata, Photos, Duplication and Deletion

- **Status:** `ACCEPTED — G2 (2026-12-15)`
- **Decision owner:** Human Project Owner
- **Proposal date:** `2026-12-15`
- **Related issue:** `KRE-043` — Recipe create, view, edit, duplicate and delete workflows
- **Baseline reviewed:** `main` at `38910b5c53ee6ece7c04b762c4bc6c0efc452b4d4c6ab6d33dd5572243bca8e3`
- **Related accepted decisions:** `ADR-0001`, `ADR-0002`, `ADR-0005`, `ADR-0006`

> The Human Project Owner accepted this exact ADR on `2026-12-15`. This records a domain-specific G2 decision only; it does not grant G4 or authorize any work outside the separate AUTH-KRE-0028 scope.

## 1. Context

The accepted functional requirements `FR-001` and `FR-002` require a complete recipe lifecycle, including recipe content, ordered instructions and ingredient entries, photo, preparation time, yield, categories, authors and created/modified/accessed metadata. The accepted domain model already defines `Recipe` as an aggregate root for instruction steps, ingredient entries and ingredient groups. Recipe/category and recipe/author associations remain typed relationships. Recipe-specific alternatives are represented by `RecipeIngredientAlternative`, distinct from catalogue-level `CatalogueSubstitution`.

The current Modern schema already contains content-addressed attachment metadata and recipe attachment links, created/updated timestamps, recipe-owned children and revision-aware recipe writes. The domain/application boundary does not yet expose all of the required lifecycle fields and behaviors. The exact historical preparation-time representation is not established by the evidence register; the proposed representation below is a Modern target-state choice, not a claim about legacy storage.

## 2. Decisions

### 2.1 Preparation time

- Represent preparation time as an optional non-negative integer number of minutes (`Option<u32>`).
- `None` means no preparation-time value is recorded; `Some(0)` is an explicit zero-minute value.
- Store the value in a nullable SQLite integer column named `prep_time_minutes`, with a non-negative constraint.
- Do not infer, calculate or silently convert preparation time from instruction text.

### 2.2 Recipe timestamps

- Preserve the existing UTC text representation of `created_at` and `updated_at`.
- Add nullable UTC `accessed_at` metadata. It is `NULL` until a recipe detail is explicitly opened.
- Update `accessed_at` when a detail/view or edit workflow loads a recipe, not when the recipe appears in a list or search result.
- An access-time update is metadata-only and does not advance the recipe content revision or `updated_at`.
- Use an application-supplied clock abstraction so timestamp behavior can be tested deterministically. Do not expose local filesystem paths or private content in logs.

### 2.3 Recipe photo

- Model the recipe's displayed photo as an optional reference to an existing content-addressed attachment identified by its SHA-256 digest.
- Reuse the existing attachment store and `recipe_attachments` relationship; do not store photo bytes in SQLite or introduce another storage service.
- A photo replacement changes the recipe-to-attachment link transactionally. Removing a link does not delete attachment bytes or run garbage collection.
- Duplicating a recipe reuses the immutable attachment digest; it does not duplicate file bytes.

### 2.4 Recipe detail and associations

- Preserve the accepted aggregate boundary: `Recipe` owns instruction steps, ingredient entries and ingredient groups.
- Keep category and author links as their existing typed associations; validate that referenced catalogue entities exist before a write.
- Keep ingredient wording separate from shared catalogue identity.
- Preserve ordered positions for steps, ingredient entries, groups, preparation assignments and recipe-specific alternatives. Reject duplicate positions and invalid cross-aggregate references.
- Persist `RecipeIngredientAlternative` exactly as defined by the accepted ADR-0005 G2 addendum. Do not infer or synthesize catalogue substitutions.
- Do not introduce global ownership for `IngredientGroup`.

### 2.5 Duplicate semantics

Duplicating a recipe creates a new recipe identity and new identities for all recipe-owned instruction steps, ingredient groups and ingredient entries. It copies the recipe content, yield, preparation time, ordered relationships, recipe-specific alternatives, category links and author credits. It preserves references to shared catalogue items, units, preparation methods and the immutable photo attachment.

The duplicate receives new creation/modification timestamps and a `NULL` accessed timestamp. Ratings and rating scores are not copied. KRE-043 may preserve and display existing rating associations but does not implement rating creation, editing, removal or aggregation; those remain in KRE-045.

### 2.6 Safe deletion

- Require a dependency preview before deletion and show counts of recipe-owned instructions, ingredient entries/groups, category and author links, ratings and attachment links.
- Delete the recipe and its recipe-owned rows in one Unit-of-Work transaction, relying only on the accepted aggregate cascade rules.
- Never delete shared catalogue entities, units, authors, categories, preparation methods or content-addressed attachment bytes as a side effect of recipe deletion.
- A failed delete leaves the recipe and all dependent rows unchanged.
- The UI must require explicit confirmation and provide a non-destructive cancel path.

### 2.7 Unsaved editor state

- Track changes to all editable recipe fields and associations.
- On close or navigation with unsaved changes, offer Save, Discard and Cancel.
- Validation or persistence failures keep the editor open and preserve the user's current input.
- Save is atomic across the recipe root, children, associations and attachment link.

## 3. Consequences

- A small append-only SQLite migration is required for `prep_time_minutes` and `accessed_at`; existing migration files remain immutable.
- Existing attachment tables and file store are reused.
- Application recipe use cases need an injectable clock, recipe detail/list models, duplicate and delete-preview operations.
- The Qt bridge must expose only presentation DTOs and commands; SQL and persistence types remain behind Rust application/persistence boundaries.
- The recipe list/detail/editor workflow can be completed without implementing advanced search, rating CRUD, catalogue CRUD, import/export, shopping or menu workflows.

## 4. Explicit non-goals

- No changes to the accepted aggregate ownership model or substitution relationship types.
- No new third-party dependency, hosted service, telemetry or network behavior.
- No rating editor or rating aggregation implementation.
- No global ingredient-group catalogue.
- No automatic attachment garbage collection.
- No legacy source import, historical fixture reuse, production migration or real user recipe data access.

## 5. G2 decision record

**Owner decision:** `ACCEPT — G2 (2026-12-15)`

**Approval reference:** The Human Project Owner explicitly accepted this exact ADR-0007 text in the project conversation on `2026-12-15` and explicitly approved the matching one-time AUTH-KRE-0028 G3 record.

The decisions above are accepted target-state requirements for KRE-043. Their implementation remains limited to the exact one-time AUTH-KRE-0028 authorization.

---

## Evidence classification

| Claim | Status | Basis |
|---|---|---|
| `FR-001` and `FR-002` require recipe content, photo, preparation time, yield, metadata and ingredient associations. | `CONFIRMED` | `docs/product/functional-parity-spec.md` |
| The current domain aggregate owns ordered steps, ingredient entries and groups. | `CONFIRMED` | Accepted `ADR-0005` and `crates/domain/src/recipe.rs` at the baseline above. |
| The existing SQLite schema has created/updated timestamps and content-addressed recipe attachment links. | `CONFIRMED` | `docs/architecture/sqlite-schema.md` and migration `0001_initial_schema.sql` at the baseline above. |
| The current domain/application model fully persists preparation time and accessed metadata. | `CONTRADICTED` | Those fields are not present in the current `Recipe` domain type or recipe persistence mapping. |
| Historical preparation time is measured in minutes. | `UNKNOWN` | The inspected evidence confirms the field but does not establish its exact stored unit or range semantics. |
| The `Option<u32>` minutes representation and detail-open access semantics are accepted Modern behavior. | `ACCEPTED — G2 (2026-12-15)` | Human Project Owner approval of this ADR-0007. |
