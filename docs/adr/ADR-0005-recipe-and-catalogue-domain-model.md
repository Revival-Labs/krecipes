# ADR-0005 — Recipe and Catalogue Domain Model

- **Status:** `ACCEPTED — G2 (2026-12-15)`
- **Decision date:** `2026-12-15`
- **Decision owner:** Human Project Owner
- **Approval reference:** The Human Project Owner's explicit approval of the Domain-first model and its associated domain proposals in the project conversation dated `2026-12-15`, plus the G2 addendum approved in the project conversation dated `2026-12-15`. No durable GitHub issue/comment reference was supplied.
- **Related issue:** `KRE-039` — Define and implement the modern domain model and invariants
- **Related decisions:** [ADR-0001](ADR-0001-modern-desktop-stack-and-application-architecture.md), [ADR-0002](ADR-0002-local-first-storage-and-data-migration.md), [ADR-0003](ADR-0003-functional-parity-and-interchange-compatibility.md)

## Context

The accepted target architecture assigns domain and application behavior to Rust, keeps Qt 6 Widgets in the presentation layer, and uses CXX-Qt as a narrow UI boundary. The existing `crates/domain` crate is currently only a bootstrap: it exposes `ProductIdentity` and does not yet contain recipe or catalogue domain types.

The conceptual model in [modern-data-model.md](../architecture/modern-data-model.md) distinguishes recipe rows from shared catalogue records, but implementation needs explicit identity, aggregate ownership, ordering, association validation and nullable semantics. Reproducing historical table names or relationships as Rust types would couple the domain to an unverified legacy schema and is not accepted.

## Decision

The Human Project Owner approves a **Domain-first model** for the Modern recipe and catalogue domain. The model is independently authored, storage-agnostic and independent of Qt.

### 1. Identity

1. Every independently addressable entity has a dedicated, strongly typed ID. The initial local ID representation is a non-zero unsigned 64-bit value (`NonZeroU64`); the persistence adapter may map it to an integer key, but the domain does not expose SQL rows, rowids or database handles.
2. IDs are stable for the lifetime of an entity and do not derive from mutable names, display text, list position, quantity or other business attributes.
3. Distinct ID types are required for at least `Recipe`, `InstructionStep`, `IngredientEntry`, `IngredientCatalogueItem`, `IngredientGroup`, `Unit`, `PreparationMethod`, `Category`, `Author`, `YieldType`, `Rating`, `RatingCriterion` and `IngredientProperty`.
4. Pure association records use their endpoint identity as their uniqueness key unless the association has its own lifecycle or metadata. Ordering is never an identity mechanism.
5. ID allocation and persistence mapping belong outside the domain. The domain validates IDs and relationships; it does not generate database keys or query a database.

### 2. Aggregate ownership and recipe-line/catalogue separation

1. `Recipe` is the aggregate root for its ordered instruction steps, ingredient entries and ingredient groups.
2. `IngredientEntry` is a recipe-line entity. It has its own stable ID, belongs to exactly one `Recipe`, and retains the recipe's ingredient wording independently of the shared catalogue.
3. `IngredientCatalogueItem` is a shared catalogue entity with its own stable ID, canonical name, aliases and catalogue-owned properties/relationships. It is not a recipe line and is not owned by a `Recipe`.
4. An `IngredientEntry` may reference zero or one `IngredientCatalogueItem`. An absent reference is a valid unlinked/custom recipe line, not an invalid placeholder. When a reference is present, application-level association validation must prove that the catalogue item exists before accepting the relationship.
5. The recipe line retains its own display/name snapshot. Renaming a catalogue item must not silently rewrite the wording stored in an existing recipe line. Explicit relinking or snapshot refresh is a use-case decision.
6. Shared catalogue items cannot be deleted while referenced. Unlinking a recipe line is an explicit operation and does not delete the catalogue item.

### 3. Ordering

1. Every ordered child/association has an explicit zero-based `position: u32` scoped to its parent collection.
2. Positions must be unique within that collection. Gaps are valid; contiguity is not an invariant.
3. Reordering changes positions only. It does not change entity IDs or recreate the entities.
4. Unordered relationships, such as a recipe's category membership where no user-visible order is defined, must not receive artificial ordering semantics.
5. A collection is serialized in ascending position order. Equal positions are invalid and must not be resolved by relying on database row order.

Ordered collections include recipe instruction steps, ingredient entries, ingredient groups and preparation-method associations. Both substitution collections defined in the G2 addendum below have explicit per-source/per-entry positions.

### 4. Associations and invalid-link rejection

1. A recipe ingredient may reference only a group owned by the same recipe.
2. Recipe/category and recipe/author associations must reference existing endpoints and must not contain duplicate pairs.
3. Preparation associations must reference an existing preparation method and their owning ingredient entry; duplicate association records are rejected.
4. A recipe's yield must reference a valid unit where the selected yield representation requires a unit.
5. A rating score must reference an existing rating and criterion; a criterion cannot occur twice in the same rating.
6. An ingredient-property value must reference an existing property and a compatible measurement basis.
7. A category parent must exist when present; category hierarchy cycles are rejected.
8. Substitution relationships are the two distinct typed associations `CatalogueSubstitution` and `RecipeIngredientAlternative`, defined by the G2 addendum below. There is no generic or untyped `SubstituteLink` domain type. Do not infer either relationship from the historical `substitute_for` field.
9. Cross-aggregate references are checked at the application/domain-service boundary against the relevant validated catalogue snapshot. A bare typed ID is not proof that its target exists.
10. Invalid associations fail validation. They are never silently dropped, coerced to `None`, or replaced with a sentinel ID.

### 5. Nullable and empty-value semantics

| Representation | Meaning |
|---|---|
| `Option<T>::None` | The optional relationship/value is absent or not supplied; it does not mean zero. |
| `Some(0)` | A numeric value that is explicitly zero, where zero is valid for that field. |
| `Unknown` | The value is known to be unavailable/unknown and must remain distinguishable from absence when the domain requires that distinction. |
| `NotApplicable` | The property does not apply to this item. |
| Empty collection | No associated elements exist. |
| `ToTaste` | An explicit quantity mode, not a null amount or a unit. |
| Empty text | Accepted only for fields whose validation explicitly permits it; it is not a substitute for a missing relationship. |

Use a domain enum when absence, unknown and not-applicable have distinct business meanings. Do not use magic negative IDs, zero IDs, empty strings, fake catalogue rows or overloaded null values as sentinels.

### 6. Recipe and catalogue concepts

The domain includes the following distinct concepts:

- `Recipe`, `InstructionStep`, `IngredientEntry`, `IngredientGroup` and `Yield`.
- `IngredientCatalogueItem`, `CatalogueSubstitution` and `RecipeIngredientAlternative`.
- `Unit`, `PreparationMethod` and unit/ingredient-specific measurement relationships.
- `Category`, `Author`, `Rating` and `RatingCriterion`.
- `IngredientProperty` and values associated with catalogue items.

A rating is a record attached to a recipe, not an author identity. An `Author` is a recipe-credit domain entity and is not an authenticated user/account. A category is a classification entity, not a free-form recipe label.

### 7. Validation boundary

- Value-object constructors enforce local invariants (valid IDs, valid positions, well-formed names, valid ranges and numeric bounds).
- Aggregate constructors enforce ownership and uniqueness of their children.
- Domain services/application use cases validate cross-aggregate references and compatible units against explicitly supplied domain snapshots.
- Deserialized or repository-loaded data is untrusted until it has passed the same validation rules as newly created data.
- Validation returns typed, actionable domain errors; it does not depend on Qt widgets, SQL errors or localized UI strings.

### 8. Serialization and dependency boundary

- Domain types contain no `QWidget`, Qt, CXX-Qt, SQL driver, `rusqlite`, filesystem or concrete JSON/XML serialization dependency.
- Domain types express domain values and invariants only. Storage rows, interchange DTOs and UI bridge DTOs are separate representations.
- Infrastructure maps validated persistence records to domain values and back. Interchange adapters map parsed input to validated application/domain commands and map domain snapshots to format-specific output DTOs.
- Qt/CXX-Qt receives presentation-facing DTOs through the application boundary; domain internals are not exposed as QObject API.
- Serialization must preserve stable IDs where the format owns them, explicit ordering, decimal precision and the distinction between absent, unknown, zero and `ToTaste`.

## G2 Addendum — Separate substitution relationship types

- **Status:** `ACCEPTED — G2 (2026-12-15)`
- **Decision owner:** Human Project Owner
- **Approval reference:** The Human Project Owner's explicit direction in the project conversation dated `2026-12-15` to keep the substitution relationships separate and proceed under `AUTH-KRE-0022`.

The ambiguous umbrella concept `SubstituteLink` is not implemented. The domain defines two different directed association types because their owners, scopes and meanings differ.

1. **`CatalogueSubstitution` — catalogue item to catalogue item.** This is a catalogue-level recommendation that one `IngredientCatalogueItem` may be replaced by another `IngredientCatalogueItem` in general. The `ingredient` endpoint is the item being replaced; the `substitute` endpoint is the candidate replacement. The relation is directed, not automatically reciprocal, and carries a zero-based `position` scoped to the source catalogue item. Its identity is the endpoint pair; it has no surrogate ID. Self-substitution and duplicate endpoint pairs/positions for one source are rejected. Reciprocal and multi-hop direct recommendations are allowed; they do not imply transitive substitutability and must not be expanded transitively by callers.
2. **`RecipeIngredientAlternative` — recipe ingredient entry to catalogue item.** This is a recipe-specific candidate replacement for one `IngredientEntry`. Each association explicitly stores its `ingredient_entry_id` and `catalogue_item_id`; its identity is that endpoint pair and it has no surrogate ID. The alternatives belong to that recipe entry and have a zero-based `position` scoped to the entry. They do not mutate the entry's wording or its optional primary `catalogue_item_id`, do not create or imply a catalogue-level substitution, and are not automatically copied from catalogue recommendations. An alternative may be recorded even when the primary recipe entry is not linked to the catalogue. When a primary catalogue item exists, it cannot also appear as its own alternative. Duplicate candidates, duplicate positions and associations nested under a different entry owner are rejected.

Both association types must resolve their catalogue endpoints against an explicitly supplied validated catalogue snapshot. A `RecipeIngredientAlternative` must resolve its explicit `ingredient_entry_id` to the owning `IngredientEntry` through the recipe aggregate; attaching it to a different entry is invalid. No historical importer mapping, schema table or repository mapping is implied by this addendum; those remain separately authorized implementation work. In particular, the historical `substitute_for` field is not evidence that either modern relationship is present.

This decision closes the `SubstituteLink` endpoint-scope open item for the domain model. The two associations remain separate in the domain API and in future persistence mappings; they must never be merged into a single relation with polymorphic/untyped endpoints.

## Consequences

- Recipe lines and shared catalogue ingredients have separate identities and lifecycles.
- Catalogue-wide replacement recommendations and recipe-specific alternatives have separate types, owners, ordering scopes and validation rules.
- The domain can be unit-tested without Qt, SQLite, a database file or a real recipe collection.
- Database foreign keys and unique constraints may reinforce domain invariants, but they are not the definition of the domain model.
- Historical mappings remain evidence-bounded. In particular, the historical `substitute_for` field must not be interpreted as either modern association without a separately approved importer mapping and fixtures.
- Physical SQLite schema, repository mapping and production migration are outside this ADR and remain separately gated.
- Implementation requires a separate task-specific G3 authorization. This ADR does not authorize code changes, dependency installation, build/test execution, merge or release.

## Decision and gate effect

`ACCEPTED — G2 (2026-12-15)` by the Human Project Owner. The previously open substitution item is closed by the G2 addendum above. This decision does not modify the aggregate KRE-034 outcome or alter G4. Implementation is separately authorized only by the one-time `AUTH-KRE-0022` grant recorded below; no standing G3 exists.
