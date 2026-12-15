# Repository, Unit of Work and Measurement Conversion Guide

- **Status:** `KRE-041 IMPLEMENTATION PATCH DELIVERED; RUST VALIDATION PENDING`
- **Architecture decisions:** A1 transaction-scoped repositories; B1 revision-based optimistic concurrency; C1 explicit directional conversion rules.
- **Domain semantics:** [ADR-0005](../adr/ADR-0005-recipe-and-catalogue-domain-model.md) and [ADR-0006](../adr/ADR-0006-quantity-and-measurement-semantics.md).
- **Physical storage:** [SQLite schema](../architecture/sqlite-schema.md) and [migration guide](sqlite-migrations.md).

## 1. Dependency direction

The application crate owns the `RecipeRepository`, `CatalogueRepository`, query specifications, `RepositorySession` and `UnitOfWork` contracts. These interfaces return validated domain values and application-level errors; they do not expose SQL strings, SQLite rows, database handles or driver errors.

The persistence crate implements those contracts with SQLite. The persistence crate depends on the application and domain crates; neither the application nor domain crate depends on SQLite or `rusqlite`. Domain conversion services consume domain units and explicit conversion definitions and remain independent of persistence and Qt.

UI code and application use cases call repository interfaces through a Unit of Work. They must not prepare SQL, construct SQL fragments, or access the persistence connection directly.

## 2. Transaction-scoped repositories

`SqliteUnitOfWorkFactory::open(path)` opens a configured local SQLite database, verifies the KRE-040 connection policy, and applies the embedded migration chain. Each `UnitOfWork::transaction` call:

1. locks the factory's connection;
2. begins one `IMMEDIATE` SQLite transaction;
3. constructs recipe and catalogue repositories borrowing that same transaction;
4. passes the repositories to the operation callback;
5. commits if the callback returns `Ok`, or rolls back if it returns `Err`.

Repository handles are scoped to the callback and cannot be retained after it returns. A recipe root update and its ordered steps, groups, ingredient entries, group membership, preparation assignments and alternatives therefore share one atomic transaction. A catalogue item update, aliases and catalogue-owned substitution links use the same boundary. A failed operation does not leave a partially updated aggregate or a partial multi-repository edit.

The factory serializes access to its single SQLite connection. This is intentionally simple for the local desktop process; it is not a connection pool or a network database adapter. SQLite WAL, foreign-key and `synchronous=FULL` settings continue to be established and verified by the existing persistence connection layer.

## 3. Repository APIs and query composition

`RecipeRepository` supports get, search, insert, revision-checked update and revision-checked delete. `CatalogueRepository` supports ingredient lookup/search/insert/update/revision-checked delete, unit lookup/insert/revision-checked update, lookup of generic conversion rules touching a unit in either direction, ingredient-specific weight conversion lookup, preparation-method lookup, catalogue substitutions and conversion-rule registration.

Search criteria are typed structures. Text and ID filters are always bound values. Sort columns and sort direction are selected from closed Rust enums; callers cannot supply SQL identifiers, expressions, operators or arbitrary fragments. Pagination is clamped to a bounded result size. Recipe-title and ingredient-canonical-name searches are deterministic and return explicit ordering.

SQL identifiers and structural tokens in the implementation are fixed by the adapter. Every caller-provided value—including text that resembles SQL—is passed through rusqlite bind parameters. Do not replace these bindings with string interpolation.

## 4. Optimistic concurrency

Recipe, ingredient-catalogue item and unit aggregate roots carry a positive SQLite revision. Newly inserted roots begin at revision `1`. Reads return `Versioned<T>` containing the domain value and revision observed in the same Unit of Work transaction.

Updates and deletes must include the expected revision:

```sql
UPDATE recipes
SET title = ?, revision = revision + 1
WHERE id = ? AND revision = ?
```

The actual adapter binds all three values. A successful update returns the incremented revision. If no row is changed, the repository reads the current revision and returns `RepositoryError::Conflict` with the expected and actual versions (or `None` when the aggregate no longer exists). It does not retry, overwrite, merge, or silently reload stale user data.

Revision triggers reject writes that change a root without advancing its revision exactly once. Revisions use the positive signed 64-bit SQLite INTEGER range and never wrap. The identity representation (`NonZeroU64`) is separate and remains stored as an eight-byte unsigned big-endian BLOB.

## 5. Generic unit conversion

`UnitConversionService` resolves a source unit, target unit and explicit `UnitConversion` definition. It does not guess by unit name, symbol, magnitude or dimension label, and it does not search arbitrary conversion graphs. A directly stored directional rule is preferred. When only the opposite direction is stored, the service derives the mathematically exact inverse affine transform; it rejects the inverse if the rational coefficients overflow the supported `i128` representation. When both directions are stored, they must agree as exact inverses or the rule set is rejected.

The domain definition uses exact rational factor and offset values. Linear conversions use zero offset; affine conversions are permitted only for temperature. Source and target dimensions must match. Decimal arithmetic uses checked integer operations; overflow, unsupported scale and repeating decimal results are returned as explicit errors. No conversion silently rounds or falls back to binary floating point.

Requesting the same unit is an identity operation after confirming that the unit exists. For distinct units, a missing directional rule returns `MissingUnitConversion`. Missing units, incompatible dimensions, invalid endpoints, overflow and inexact results remain distinct failure cases.

## 6. Ingredient-specific weight conversion

`IngredientWeightConversionService` is separate from generic unit conversion. Each rule is keyed by ingredient catalogue item, amount unit, mass unit and optional preparation method. The target dimension must be mass; the source dimension may be mass, volume or count. The domain service requires an exact match for the requested preparation context. It does not silently fall back from a preparation-specific rule to a general rule or vice versa. A reverse request may use the exact reciprocal of one explicitly stored rule; two stored directions must be exact reciprocals. No ingredient-specific conversion is inferred from another ingredient or preparation.

Missing ingredient-specific mappings return `MissingIngredientWeightConversion`. Missing ingredient/preparation references and incompatible unit roles are explicit errors. All factors remain exact rationals; the same checked decimal conversion path rejects overflow and non-terminating decimal results rather than rounding.

## 7. Testing and synthetic data

Domain tests cover explicit linear and affine conversions, directionality, dimension rejection, repeating decimals and ingredient/preparation-specific matching. SQLite integration tests use temporary databases and synthetic IDs/names only. They cover repository round trips, ordering and quantity state, catalogue aliases/substitutions, query value binding, conversion rule persistence, cross-repository commit/rollback, and stale revision conflicts.

Never use a real user's recipe database or historical KRecipes fixtures in these tests. A repository-loaded aggregate must pass the same local and cross-aggregate domain validation as a newly supplied aggregate before it is returned to application code.

## 8. Validation status

A Python standard-library SQLite 3.46.1 smoke check passed against a minimal synthetic version-1 table set. It exercised the version-2 DDL, default revision values, revision triggers, distinct substitution tables, the recipe-primary-alternative guard, contextual weight-conversion dimension checks and foreign-key validation. This is a bounded DDL check, not an execution of the complete KRE-040 version-1 migration or the Rust/rusqlite adapter.

The patch-generation environment did not contain `cargo`, `rustc` or `rustfmt`, and no local repository archive/worktree was available. Consequently no Rust formatting, build, unit test, integration test, Clippy, workspace test or application check was run for KRE-041. These checks are `NOT RUN`, not passed. Execute only the offline, locked commands listed in [AUTH-KRE-0024](../governance/task-authorizations/AUTH-KRE-0024-KRE-041-repositories-uow-and-conversions.md) in the authorized repository worktree; do not fetch dependencies or substitute toolchains as part of this task.
