# KRecipes Modern — Conceptual Data Model

- **Status:** `G2 DOMAIN SEMANTICS ACCEPTED (2026-12-15); KRE-043 LIFECYCLE AND KRE-045 RATING DOMAIN/PERSISTENCE PATCHES PREPARED; QT UI AND RUST VALIDATION PENDING`
- **Related implementation:** [KRE-045 rating workflow](../development/recipe-ratings.md)
- **Related issues:** `KRE-031` (conceptual data model), `KRE-039` (domain types and invariants)
- **Decision records:** [ADR-0005](../adr/ADR-0005-recipe-and-catalogue-domain-model.md), [ADR-0006](../adr/ADR-0006-quantity-and-measurement-semantics.md), [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md)
- **Historical basis:** [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md), [EVIDENCE-0018](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md), [EVIDENCE-0022](../evidence/EVIDENCE-0022-data-ownership-and-persistence-lifecycle.md), `docs/provenance/schema-inventory.tsv`
- **Data rule:** use synthetic fixtures only; no real user database was accessed or used.

## 1. Purpose and interpretation

This remains a conceptual target model, not a transcription of the historical schema. The As-Is model is based on 21 source-declared tables at the pinned KDE Invent `master` commit. Domain semantics are governed by accepted ADR-0005/ADR-0006; the independently authored physical SQLite mapping, constraints and lifecycle entities are documented in [sqlite-schema.md](sqlite-schema.md). No historical table names or relationships are treated as implicit implementation requirements.

The model follows the owner-selected application stack: Rust owns domain entities and persistence orchestration; Qt 6 Widgets presents them; CXX-Qt exposes only the narrow UI/application boundary. No SQL or filesystem types cross into the UI layer.

## 2. Logical ER diagram

```mermaid
erDiagram
    RECIPE ||--o{ RECIPE_INSTRUCTION : contains
    RECIPE ||--o{ RECIPE_INGREDIENT : uses
    INGREDIENT ||--o{ RECIPE_INGREDIENT : catalogue_reference
    RECIPE_INGREDIENT ||--o{ RECIPE_INGREDIENT_PREPARATION : prepared_by
    PREPARATION_METHOD ||--o{ RECIPE_INGREDIENT_PREPARATION : selected_method
    INGREDIENT_GROUP ||--o{ RECIPE_INGREDIENT : groups
    UNIT ||--o{ RECIPE_INGREDIENT : quantity_unit
    INGREDIENT ||--o{ CATALOGUE_SUBSTITUTION : ingredient_being_replaced
    INGREDIENT ||--o{ CATALOGUE_SUBSTITUTION : substitute_candidate
    RECIPE_INGREDIENT ||--o{ RECIPE_INGREDIENT_ALTERNATIVE : recipe_entry
    INGREDIENT ||--o{ RECIPE_INGREDIENT_ALTERNATIVE : alternative_candidate

    RECIPE ||--o{ RECIPE_CATEGORY : classified_as
    CATEGORY ||--o{ RECIPE_CATEGORY : assigned_to
    CATEGORY ||--o{ CATEGORY : parent_child
    RECIPE ||--o{ RECIPE_AUTHOR : credited_to
    AUTHOR ||--o{ RECIPE_AUTHOR : authored
    RECIPE ||--o{ RATING : receives
    RATING ||--o{ RATING_SCORE : has_score
    RATING_CRITERION ||--o{ RATING_SCORE : criterion
    RECIPE ||--o{ RECIPE_ATTACHMENT : contains
    ATTACHMENT ||--o{ RECIPE_ATTACHMENT : linked_to

    INGREDIENT ||--o{ INGREDIENT_PROPERTY_VALUE : has_property
    INGREDIENT_PROPERTY ||--o{ INGREDIENT_PROPERTY_VALUE : measures
    UNIT ||--o{ INGREDIENT_PROPERTY_VALUE : per_unit
    INGREDIENT ||--o{ INGREDIENT_WEIGHT : has_weight
    UNIT ||--o{ INGREDIENT_WEIGHT : amount_unit
    UNIT ||--o{ INGREDIENT_WEIGHT : weight_unit
    PREPARATION_METHOD ||--o{ INGREDIENT_WEIGHT : preparation_context
    UNIT ||--o{ UNIT_CONVERSION : conversion_from
    UNIT ||--o{ UNIT_CONVERSION : conversion_to
    UNIT ||--o{ INGREDIENT_UNIT : allowed_unit
    INGREDIENT ||--o{ INGREDIENT_UNIT : uses_unit
    YIELD_TYPE ||--o{ RECIPE : yield_type

    MIGRATION_BATCH ||--o{ MIGRATION_ISSUE : reports
    BACKUP_MANIFEST ||--o{ BACKUP_ATTACHMENT : inventories
    ATTACHMENT ||--o{ BACKUP_ATTACHMENT : backed_up
```

The diagram is logical. `CatalogueSubstitution` is a directed catalogue-item-to-catalogue-item recommendation; `RecipeIngredientAlternative` is a separate recipe-entry-to-catalogue-item association. They have different owners and ordering scopes and are never represented as one polymorphic relationship. Schema migration ledgers and backup manifests are system metadata and are not represented as ordinary recipe-domain tables; backup manifests live in the versioned backup package.

## 2.1 Rating semantics (accepted G2)

The accepted rating contract is defined in [ADR-0008](../adr/ADR-0008-rating-scale-and-aggregation.md): integer whole stars from 1 through 5, at least one scored criterion per rating, optional free-text rater attribution and comment, and no account or authenticated-user dependency. A rating is a recipe-owned record; a criterion is a shared named definition.

Recipe-level averages give each rating equal weight. Each rating's mean across its supplied criterion scores is first rounded to hundredths using integer `HALF_UP`; the recipe average is the mean of those per-rating values, rounded the same way. Per-criterion averages independently include only ratings that supplied that criterion. Absent scores do not contribute zero, and an unrated recipe has no numeric average. All public values use integer hundredths (`375` means `3.75`), never floating-point values.

The accepted scale and aggregation are target-state decisions, not claims about unverified historical runtime behavior. The SQLite schema enforces the stored score range and the application/domain layer produces the search-facing aggregates.

## 3. Entity catalogue

| Entity | Purpose | Historical traceability / status | Proposed key relationships |
|---|---|---|---|
| `Recipe` | Recipe header, instructions/metadata, yield, optional preparation time and UTC lifecycle timestamps | Legacy `recipes`; modern preparation-time/access metadata is target-only | Owns ingredient lines, category/author links, ratings and attachments |
| `RecipeInstruction` | Ordered instruction steps | Historical instructions are stored as recipe text; step granularity is a target proposal | Belongs to one recipe; ordered by stable position |
| `RecipeIngredient` | Ordered ingredient line with amount/range, unit, group and recipe-specific alternatives | Legacy `ingredient_list`; row semantics source-confirmed | References recipe, optional primary catalogue item, unit and optional group; owns preparation associations and recipe-specific alternative candidates |
| `Ingredient` | Shared ingredient catalogue entry | Legacy `ingredients`; source-confirmed | Referenced by recipe lines, catalogue-level substitution recommendations, property values, weights and allowed units |
| `IngredientGroup` | Ingredient section/group header | Legacy `ingredient_groups`; source-confirmed | Referenced by recipe ingredient lines |
| `PreparationMethod` | Preparation catalogue entry | Legacy `prep_methods`; source-confirmed | Linked to recipe ingredient lines and ingredient-specific weights |
| `RecipeIngredientPreparation` | Ordered method association for a recipe ingredient line | Legacy `prep_method_list`; source-confirmed columns, relationship inferred | Composite uniqueness over ingredient-line/method/order as required by domain rules |
| `Unit` | Measurement unit, aliases and type | Legacy `units`; source-confirmed | Used by recipe lines, property values, ingredient weights and conversions |
| `IngredientUnit` | Units associated with an ingredient | Legacy `unit_list`; relationship inferred from ID columns | Composite key `(ingredient_id, unit_id)` |
| `UnitConversion` | Directed or normalized conversion relationship/ratio | Legacy `units_conversion`; source-confirmed columns, semantics require tests | References two units; enforce unique canonical pair and valid non-zero ratio |
| `IngredientProperty` | Nutrient/property definition | Legacy `ingredient_properties`; source-confirmed | Referenced by property values |
| `IngredientPropertyValue` | Amount of a property for an ingredient, including basis unit | Legacy `ingredient_info`; source-confirmed columns | Unique `(ingredient_id, property_id, per_unit)` where domain rules permit |
| `IngredientWeight` | Ingredient-specific amount-to-weight conversion with preparation context | Legacy `ingredient_weights`; source-confirmed columns | References ingredient, amount unit, weight unit and optional preparation method |
| `Category` | Hierarchical category | Legacy `categories`; parent relationship inferred | Self-reference with cycle prevention; assigned through `RecipeCategory` |
| `RecipeCategory` | Recipe/category membership | Legacy `category_list`; source-confirmed columns, relationship inferred | Composite key `(recipe_id, category_id)`; no magic negative category IDs |
| `Author` | Recipe author/credit | Legacy `authors`; source-confirmed | Assigned through `RecipeAuthor` |
| `RecipeAuthor` | Recipe/author membership | Legacy `author_list`; source-confirmed columns | Composite key `(recipe_id, author_id)` |
| `YieldType` | Recipe yield type | Legacy `yield_types`; source-confirmed | Referenced by recipe |
| `Rating` | Account-free recipe review with optional rater text/comment and one or more whole-star criterion scores | Legacy `ratings`; source-confirmed; modern scale and aggregation accepted in ADR-0008 | Belongs to recipe; owns criterion scores; immutable creation timestamp and revisioned edits |
| `RatingCriterion` | Rating criterion definition | Legacy `rating_criteria`; source-confirmed | Referenced by rating scores |
| `RatingScore` | Score for one rating criterion | Legacy `rating_criterion_list`; source-confirmed columns | Composite key `(rating_id, criterion_id)` |
| `Attachment` | Managed image/file metadata and integrity digest | Legacy photos/sidecars are present; exact ownership/storage details vary | Content metadata and checksum; payload stored under an immutable/content-addressed per-profile path, or protected by an equivalent generation lease |
| `RecipeAttachment` | Association between recipe and attachment role/order | Target model; relation varies in legacy code | Composite/unique relationship with explicit ownership policy |
| `SchemaMigration` | Immutable migration ID/checksum and applied schema sequence | Target-only operational metadata | Ordered application to one database |
| `MigrationBatch` | One legacy import attempt and its preview/report | Target-only operational metadata | Owns migration issues and outcome/status |
| `MigrationIssue` | Orphan, duplicate, unsupported value or lossy mapping detail | Target-only operational metadata | Belongs to migration batch; must not silently discard source records |
| `BackupManifest` | Versioned backup generation metadata and checksums | Target-only operational metadata | Identifies a consistent database/attachment snapshot |
| `BackupAttachment` | Attachment inventory entry within a backup generation | Target-only operational metadata | References manifest and attachment checksum/path metadata |

`ShoppingList`, menu plans and other saved planning entities are not included here as confirmed historical persistence: the As-Is evidence does not establish a saved persistence contract for them. If persistence is proposed, it must be explicitly classified as a new target capability rather than inferred from the UI.

## 4. Relationship and deletion policy

- Every modern relationship that represents a required reference must have an explicit foreign key.
- Use `ON DELETE CASCADE` only for aggregate-owned child rows (recipe instructions, ingredient lines, recipe-category/author associations, rating scores and attachment links where payload ownership is controlled by reference counting).
- Use `RESTRICT`/`NO ACTION` for shared catalogue rows referenced by any recipe or conversion. The user must resolve references explicitly before deleting shared catalogue data.
- Represent uncategorized state as an explicit nullable/enum relationship, never a magic negative ID.
- Protect category hierarchy against cycles. Reject self-substitution, duplicate substitution edges and dangling endpoints; catalogue substitution recommendations are direct, non-transitive relationships, and reciprocal recommendations may be represented explicitly.
- Use composite keys/unique constraints for association records to prevent duplicate relationships and ambiguous ordering.
- Avoid deleting a shared attachment payload merely because one recipe link is removed; only delete content when no references remain and a user-approved retention policy permits it.

## 5. Historical-to-modern mapping cautions

| Historical item | Modern representation | Caution |
|---|---|---|
| `recipes.instructions` | `RecipeInstruction` or a text-preserving instruction field | Splitting into steps is not a confirmed legacy semantic; preserve original text during migration. |
| `ingredient_list.substitute_for` | No automatic modern mapping | Historical field references a catalogue ID, but that alone does not establish whether a catalogue-wide recommendation or a recipe-specific alternative was intended. Keep mapping unresolved until a separately authorized importer design and synthetic fixtures establish its meaning. |
| `category_list.category_id = -1` | Explicit uncategorized state | Do not import negative sentinel as a valid category ID. |
| `ingredient_weights` | `IngredientWeight` | Historical 0.95 migration hazard is source-confirmed; preserve and compare all source rows. |
| `ingredient_info.per_units` | Property-value basis unit | Check unit semantics and conversion behavior; do not infer missing values. |
| `units_conversion` | Normalized `UnitConversion` | Direction, inverse ratio and rounding semantics require characterization. |
| photos/BLOB/text differences | `Attachment` metadata + managed payload | Legacy SQLite/MySQL/PostgreSQL storage differs; decode/encode rules remain migration-specific and unverified. |
| ratings/rater strings | `Rating` and `RatingScore` | Do not infer authenticated identity or user ownership from free-text rater fields. |

## 6. Data types and constraints (draft)

- Persist the domain `NonZeroU64` identity as an 8-byte unsigned big-endian BLOB; the SQLite mapping and zero/length checks are specified in [sqlite-schema.md](sqlite-schema.md), not as signed integer surrogate IDs.
- Store timestamps in a documented UTC representation, preserving source values and timezone uncertainty during migration. Modern recipe `created_at`/`updated_at` use SQLite UTC defaults; `accessed_at` is an optional detail-open event and must not advance content revision or `updated_at`.
- Persist the approved `i128` Decimal coefficient as a 16-byte big-endian two's-complement BLOB with a separate scale constrained to `0..=18`; preserve exact rational numerators/denominators and prohibit implicit rounding or SQLite floating-point storage.
- Distinguish unknown, absent and zero values. Do not coerce missing historical data to zero.
- Store photos/attachments as managed immutable/content-addressed files with content digest and metadata, or use an equivalent generation-lease mechanism that prevents mutation/deletion while backup snapshots are captured. Validate the choice with backup/migration tests before implementation.
- Set explicit length/resource limits and validate imported values before persistence.

## 7. Status and validation boundary

- Historical table names/columns: `CONFIRMED` by static source inspection at the pinned baseline.
- Many relationships: `INFERRED` from application queries and ID columns; the historical DDL often lacks foreign keys.
- Modern domain semantics: `ACCEPTED` under ADR-0005/ADR-0006; the physical SQLite schema and migration/attachment implementation are delivered under KRE-040, with Cargo lockfile and Rust validation still pending.
- Actual historical user data, deployed schemas and backend versions: `UNKNOWN`.

The preceding statement records the KRE-031 state at the time it was written: KRE-031 created no DDL or application code. KRE-040 now supplies the independently authored initial physical schema and transactional migration framework under a separate one-time G3 authorization. All schema, migration and attachment tests use generated synthetic data; real user recipe collections remain excluded.

## 8. KRE-040 physical persistence implementation

- The initial schema is version `1` and is defined only by `crates/persistence/migrations/0001_initial_schema.sql`. The migration ledger is system metadata bootstrapped by the runner; immutable rows contain migration ID, source/target versions, SHA-256 source checksum and a fingerprint of the resulting SQLite schema catalog. Exact ledger DDL and immutable triggers are verified on each open; schema drift is rejected before further migration.
- Entity IDs retain the full `NonZeroU64` range as 8-byte big-endian BLOBs. Decimal coefficients retain the full signed `i128` range as 16-byte big-endian two's-complement BLOBs; scales remain separate integers in `0..=18`. Exact rational values use integer BLOBs; no domain numeric value uses SQLite `REAL`/`NUMERIC`.
- Recipe-owned children cascade only with their aggregate. Shared catalogue, unit, author, criterion, property and attachment references are restricted while referenced. Ordering is an explicit zero-based `u32` position with per-parent uniqueness; gaps are valid.
- Images and large attachments are immutable external SHA-256 content-addressed files. SQLite stores only digest, size, media type and recipe association metadata. No automatic orphan deletion or garbage collection is implemented.
- Every writable connection enables and verifies foreign keys, WAL and `synchronous=FULL`. Active databases on network filesystems are unsupported; mount-locality is a caller/platform precondition, not an automatically detected property.
- The open `SubstituteLink` endpoint decision remains unresolved. No substitute table or endpoint interpretation is introduced by this physical schema.
- Category cycle, unit-dimension, yield-unit and referenced property-measurement invariants are guarded against invalid inserts and semantic updates. See [sqlite-schema.md](sqlite-schema.md) for all 25 application tables, 26 explicit indexes, constraints and deletion rules, and [the migration guide](../development/sqlite-migrations.md) for migration authoring and validation.
- The implementation patch is delivered, but `Cargo.lock` generation, complete transitive license review, Rust compilation and Rust test/clippy/workspace validation remain pending because Cargo/Rust tooling was unavailable in the patch-generation environment.
