# KRecipes Modern — SQLite Physical Schema

- **Status:** `KRE-046 BROWSING/SEARCH PATCH PREPARED; RUST AND QT VALIDATION PENDING`
- **Schema version:** `6`
- **Latest migration source:** `crates/persistence/migrations
- **Runtime adapter:** `krecipes_persistence` using `rusqlite = 0.44.0` with `bundled` and `backup` features
- **Bundled SQLite:** `3.55.0` (package-release metadata; the KRecipes build has not yet been verified)
- **Hash implementation:** `sha2 = 0.11.3`
- **Decision records:** [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md), [ADR-0005](../adr/ADR-0005-recipe-and-catalogue-domain-model.md), [ADR-0006](../adr/ADR-0006-quantity-and-measurement-semantics.md)

## 1. Scope and compatibility boundary

This is an independently authored Modern schema. It is derived from the accepted domain semantics in ADR-0005/0006 and the storage constraints in ADR-0002. It is **not** a translation, clone, or presumed normalization of the historical 21-table schema. Historical names and relationships are not treated as authoritative target names or semantics.

The initial migration creates 25 application tables. The migration ledger is bootstrapped separately by the runner as system metadata. The schema contains no `SubstituteLink` table or substitute endpoint columns: ADR-0005 leaves its endpoint scope open, so the relationship is deliberately omitted until a separate G2 addendum.

No legacy database detection, data import, schema conversion, or real-user data access is implemented here. Modern repositories, backup/profile management and the schema-versioned query index are implemented by separate gated work.

## 2. Entity/table groups

| Group | Tables | Purpose |
|---|---|---|
| Recipe aggregate | `recipes`, `instruction_steps`, `ingredient_groups`, `ingredient_entries`, `ingredient_group_members` | Recipe root and explicitly ordered owned children; group membership is a separate association so deleting a group does not delete ingredient lines. |
| Shared ingredient catalogue | `ingredient_catalogue_items`, `catalogue_aliases` | Canonical shared catalogue identities and aliases; recipe-line wording remains independently stored on `ingredient_entries`. |
| Preparation | `preparation_methods`, `ingredient_entry_preparations` | Shared preparation catalogue and ordered recipe-line associations. |
| Measurement | `units`, `unit_aliases`, `unit_conversions`, `ingredient_weight_conversions`, `yield_types` | Physical dimensions, globally unique case-insensitive unit aliases, generic same-dimension conversions, ingredient-specific contextual weight conversions, and yield-unit policy. |
| Classification and credit | `categories`, `recipe_categories`, `authors`, `recipe_authors` | Hierarchical categories and unordered recipe/category membership; ordered author credits. |
| Ratings | `ratings`, `rating_criteria`, `rating_scores` | Recipe-owned rating records, shared criteria and one score per criterion per rating. A rater label is descriptive text, not an authenticated user identity. |
| Browsing search | `recipe_search_documents`, `recipe_search_fts` | Ordered instruction/title search document keyed by recipe plus an FTS5 external-content trigram index; the FTS virtual table is an index, not a domain identity store. |
| Ingredient properties | `ingredient_properties`, `ingredient_property_values` | Property definitions and explicit exact/unknown/not-applicable values with a declared measurement dimension and basis. |
| Attachments | `attachments`, `recipe_attachments` | SHA-256 payload metadata plus recipe/role/order links; the payload bytes remain outside SQLite. |
| ID allocation | `id_sequences` | Transactionally advanced per-entity sequences that can issue the complete non-zero `u64` range without signed narrowing or wraparound. |

Operational migration metadata:

- `schema_migrations` is created by the migration runner on an otherwise empty database. It records each stable migration ID, source/target schema version, SHA-256 source checksum, SHA-256 fingerprint of the resulting `sqlite_schema` catalog and UTC application timestamp.
- The ledger table definition and its exact `UPDATE`/`DELETE` rejection triggers are verified on every migration open. The latest stored schema fingerprint detects out-of-band table, index, view or trigger changes before another migration is applied.
- `PRAGMA user_version` is kept in sync with the ledger in the same transaction that applies each migration.

## 3. Identity, numeric values and ordering

### IDs

Every entity identifier is stored as an exactly 8-byte unsigned big-endian BLOB. This is the lossless SQLite representation of the approved `NonZeroU64` domain range. SQL constraints reject non-BLOB values, incorrect lengths and the all-zero value. The encoding preserves the full `1..=u64::MAX` range; it is not an SQLite `INTEGER` and must not be cast to one.

`id_sequences.next_value` uses the same representation. `allocate_id` takes a `BEGIN IMMEDIATE` transaction, issues the current non-zero value and advances the named sequence. `u64::MAX` can be issued once; the sequence then enters an explicit exhausted state instead of wrapping to zero.

### Decimal and rational values

- A signed `i128` Decimal coefficient is stored as a 16-byte big-endian two's-complement BLOB.
- Scale is stored separately as an integer constrained to `0..=18`.
- Exact rational numerators and denominators are stored as 16-byte integer BLOBs. Denominators are checked positive and non-zero; conversion offsets may be signed.
- Non-negative recipe ingredient and yield amounts are constrained to non-negative coefficients at the SQL boundary. The codec preserves all signed `i128` values for generic Decimal contexts.
- No quantity, conversion or property value is stored as SQLite `REAL`/`NUMERIC`. No implicit rounding occurs.
- Range endpoint ordering and exact conversion evaluation are application-level validations using integer arithmetic; SQLite does not compare the BLOB coefficients as numbers.

`DecimalValue` retains the supplied scale while equality and ordering compare numeric value across scales. It does not implement arithmetic or rounding; those belong to domain/application operations.

### Ordering and flags

- Ordered child collections use zero-based `u32` positions stored as non-negative SQLite integers, unique within the owning collection. Gaps are permitted; contiguous numbering is not required.
- Boolean flags use integer `0`/`1` with `CHECK` constraints.
- Timestamps written by the schema default to UTC ISO-8601 text. This is a local storage convention, not a reconstruction of historical timestamp values.

## 4. Referential integrity and deletion policy

All operational connections enable and verify `PRAGMA foreign_keys=ON`. The schema uses explicit primary keys, foreign keys, `NOT NULL`, `CHECK`, `UNIQUE`, composite keys and supporting indexes.

- Recipe-owned children (`instruction_steps`, `ingredient_groups`, `ingredient_entries`, ratings and recipe association rows) cascade with their owning recipe where the ownership is unambiguous.
- Shared catalogue entities, units, preparation methods, authors, criteria, yield types, properties and attachment payload metadata are restricted while referenced. A recipe deletion must not delete shared catalogue data or content-addressed file bytes.
- `ingredient_group_members` uses composite foreign keys to both `(recipe_id, group_id)` and `(recipe_id, ingredient_entry_id)`. This makes cross-recipe group membership impossible at the SQLite boundary.
- Category self-references are protected by recursive `INSERT` and `UPDATE` triggers that reject cycles, including cycles attempted through a single multi-row insert.
- Generic `unit_conversions` reject cross-dimension endpoints. A referenced unit's dimension cannot be changed while any recipe, conversion, weight conversion or property value uses it.
- Unit-bearing yield types require a non-null yield unit; changing a referenced yield type to require units is rejected when existing recipes lack them. Ingredient-property values reject units whose dimensions disagree with the property and reject measurement-basis units whose dimensions do not match `per_unit` (count), `per_100g` (mass) or `per_100ml` (volume). Basis amounts must be positive and non-zero. `absolute` values have no denominator basis. Referenced property dimension/basis semantics cannot be changed in place.
- Unique constraints prevent duplicate membership and duplicate ordering positions. Unordered associations are not assigned artificial positions.

SQLite checks constraints locally; compatibility of conversion ratios, scale arithmetic, lower/upper range ordering and other cross-record domain invariants remains the responsibility of validated application operations. These rows are not accepted as trusted domain objects merely because they can be read from SQLite.

## 5. Index inventory

The migration creates 26 explicit lookup/unique indexes for foreign-key and common relationship paths (24 ordinary indexes and two partial unique indexes):

- Recipe children: `idx_instruction_steps_recipe`, `idx_ingredient_groups_recipe`, `idx_ingredient_entries_recipe`, `idx_ingredient_entries_catalogue`, `idx_ingredient_entries_unit`, `idx_group_members_entry`.
- Catalogue/preparation: `idx_catalogue_aliases_item`, `idx_entry_preparations_method`.
- Measurement: `idx_unit_conversions_target`, `idx_ingredient_weight_source`, `idx_ingredient_weight_target`, `idx_ingredient_weight_preparation`.
- Categories/credits: `idx_categories_parent`, `idx_recipe_categories_category`, `idx_authors_display_name`, `idx_recipe_authors_author`.
- Ratings/properties: `idx_ratings_recipe`, `idx_rating_scores_criterion`, `idx_property_values_property`, `idx_property_values_unit`, `idx_property_values_basis_unit`.
- Attachments/yield: `idx_recipe_attachments_digest`, `idx_recipes_yield_type`, `idx_recipes_yield_unit`.
- Partial unique indexes `uq_ingredient_weight_no_preparation` and `uq_ingredient_weight_with_preparation` enforce one contextual conversion for each ingredient/unit pair, with or without a preparation method.

Primary-key and table-level `UNIQUE` constraints also create SQLite-managed indexes. Their presence is intentional and should not be duplicated with extra manual indexes without query-plan evidence.

## 6. Per-connection policy

`open_database` opens a writable file-backed connection and performs these steps before exposing it:

1. Set a five-second busy timeout.
2. Enable `PRAGMA foreign_keys=ON` and read it back; fail if the effective value is not `1`.
3. Set `PRAGMA journal_mode=WAL` and read it back; fail if SQLite does not report `wal`.
4. Set `PRAGMA synchronous=FULL` and read it back; fail if the effective numeric value is not `2` (`FULL`).

`verify_connection` re-checks all three settings. It is called by migration, ID allocation and attachment registration paths.

WAL requires a supported local filesystem; active databases on network filesystems are unsupported. The PRAGMA checks do not reliably identify a network mount, so choosing and validating a local database path is a caller/platform precondition. This module does not claim to detect network filesystems. In-memory databases are rejected because they cannot satisfy the WAL policy.

## 7. Immutable external attachments

Attachment bytes are stored outside SQLite under a path derived solely from the SHA-256 digest (`<root>/<first-two-hex>/<remaining-hex>`). SQLite stores the digest, byte length, media type and recipe association metadata.

`AttachmentStore::put_reader` streams bytes into a unique staging file, hashes incrementally, flushes the file, marks it read-only, verifies both its permissions and content digest, and publishes it using a no-overwrite hard link on the same filesystem. A pre-existing digest path is verified and reused; different bytes are never overwritten. The directory entries are synchronized before returning success. `put_bytes` is a convenience wrapper.

Only after publication does `register_for_recipe` verify the content again and insert/validate metadata and the recipe link in one SQLite transaction. If the database transaction fails, the immutable object may remain as an unreferenced orphan. No automatic deletion, pruning or garbage collection is implemented. Removing a recipe link does not remove shared bytes. Backup-generation coordination and restore are outside KRE-040.

## 8. Validation status and known limits

The schema DDL was executed using the Python SQLite `3.46.1` library. SQL-level checks verified schema creation (25 application tables, 26 explicit indexes and 11 application triggers), `integrity_check`, `foreign_key_check`, cross-dimension conversion rejection, cycle rejection on multi-row category inserts, yield-unit enforcement, property-unit/basis rejection, referenced-unit dimension immutability, yield/property semantic-change protection, migration-ledger immutability, schema-fingerprint drift detection and transactional rollback scenarios. This is not a test of the bundled SQLite `3.55.0` binary or of rusqlite integration.

Rust/Cargo tooling was not available in the patch-generation environment. Consequently `Cargo.lock` was not regenerated; the complete dependency closure and its declared licenses remain to be reviewed before any crate archive is fetched. `cargo fmt`, `cargo check`, Rust integration tests, clippy and workspace tests remain `NOT RUN`. Do not treat this patch as a validated executable build until those checks pass in the approved Rust `1.100.1` environment.

## 9. KRE-041 schema version 2 additions

The append-only `0002_repository_revisions_and_substitutions` migration adds:

- `revision` to `recipes`, `ingredient_catalogue_items` and `units`. Existing version-1 records receive revision `1`. Each subsequent row update must advance the revision by exactly one; the SQLite triggers reject direct updates that do not follow that rule.
- `catalogue_substitutions`, a directed catalogue-item-to-catalogue-item association keyed by its endpoint pair. Its ordered positions are unique per source ingredient. Reciprocal and multi-hop recommendations remain permitted; callers must not infer transitive substitutability.
- `recipe_ingredient_alternatives`, a recipe-entry-to-catalogue-item association keyed by its endpoint pair. It has a per-entry unique position and cannot repeat the entry's primary catalogue item.
- database checks for ingredient-specific weight conversion dimensions: the target must be mass and the source must be mass, volume or count.

The version-2 migration adds two application tables, two explicit indexes and eight invariant triggers. It does not modify migration `0001_initial_schema`, infer historical substitution relationships, or migrate a legacy KRecipes database. The accepted ADR-0005 substitution types remain separate in the repository/domain API.

The three revision columns are SQLite INTEGER values constrained to the positive signed 64-bit range. This storage range is deliberate because SQLite INTEGER is signed; revision exhaustion returns an explicit error and is never wrapped. The `NonZeroU64` domain identity mapping remains independent of revision storage.

A Python standard-library SQLite smoke check using a synthetic version-1 table set passed for migration-0002 DDL, initial revision values, one-step revision enforcement, substitution relationships, primary-alternative rejection, ingredient-weight dimension triggers and `PRAGMA foreign_key_check` (SQLite `3.46.1`). This isolated check does not execute the complete KRE-040 version-1 migration or validate rusqlite integration / bundled SQLite `3.55.0`.

KRE-041 Rust repository, full migration integration and conversion tests were not run in the patch-generation environment because the Rust toolchain is unavailable. The KRE-040 version-1 schema validation observations above do not establish execution or correctness of version 2. Rust validation remains `NOT RUN` pending the exact offline Cargo commands recorded in `AUTH-KRE-0024`.

## 11. KRE-045 schema version 5 rating workflow

The append-only `0005_rating_workflow` migration preserves the existing `ratings`, `rating_criteria` and `rating_scores` identities and relationships while adding:

- `ratings.updated_at`, initialized from the existing immutable `created_at` value;
- `ratings.revision`, initialized to `1` for existing records and constrained to positive values;
- a trigger requiring each rating-row update to advance its revision exactly once;
- a database-level `rating_scores.score` constraint of integer `1..=5`.

`rating_scores` is rebuilt transactionally so the range constraint is enforced by SQLite. Before rebuilding, temporary guard tables validate every existing score and ensure every stored rating has at least one score. A legacy score outside `1..=5` or a scoreless rating causes the migration to fail and roll back; the migration never clamps, drops, or silently rewrites a record. The temporary guard table is not retained in the application schema. The criterion score index is recreated after the table rebuild.

New and edited ratings write UTC timestamps in `YYYY-MM-DDTHH:MM:SS.mmmZ` form. Creation time is retained through edits; update time and revision advance on each successful edit. Deleting a rating cascades to its criterion-score rows. Criterion definitions remain shared records and are restricted while referenced.

The schema remains at 28 application tables; version 5 adds no application table. It recreates the existing `idx_rating_scores_criterion` index and introduces four rating revision/metadata triggers. The complete embedded migration chain remains append-only: migrations `0001` through `0004` are unchanged.

A Python 3 standard-library `sqlite3` smoke check passed against an in-memory synthetic version-4-shaped schema using SQLite `3.46.1`. It exercised the score range/type constraint, immutable creation time, revision advancement and rollback of the legacy score/scoreless guards. This was a targeted migration-contract smoke check, not execution of the complete embedded migration chain or rusqlite repository tests. Rust/rusqlite integration, application transaction tests, Qt dialog tests, Cargo formatting/build/clippy and CMake/CTest validation remain `NOT RUN` where the required pinned toolchains or dependency caches are unavailable. Do not treat preparation of this patch as proof of a successful executable build.

## 10. KRE-044 schema version 3 additions

The append-only `0003_catalogue_maintenance` migration adds:

- Positive revision columns to preparation methods, categories, authors, yield types and ingredient-property definitions. Existing rows start at revision `1`; updates must advance the revision exactly once.
- `unit_aliases`, a unit-owned, case-insensitive alias table. Unit canonical names, symbols and aliases share a namespace; database triggers reject collisions regardless of whether the alias or unit is inserted first.
- Case-insensitive duplicate-name guards for authors and yield types, plus cross-namespace collision guards for ingredient canonical names and aliases.

The migration does not rewrite `0001` or `0002`, does not introduce global ingredient groups, and does not change recipe/category or recipe/author association ownership. `IngredientGroup` remains owned by its `Recipe` aggregate as required by ADR-0005.

At schema version 3 the schema contained 28 application tables: 25 from schema version 1, two from schema version 2, and `unit_aliases` from schema version 3. Rust/rusqlite integration, migration-chain, Qt UI and Clippy validation for those earlier patches remain `NOT RUN` until the pinned offline toolchains are available.

## 12. KRE-046 schema version 6 recipe search additions

The append-only `0006_recipe_browsing_search` migration adds:

- `recipe_search_documents`, one row per recipe with the full recipe title and instruction text concatenated in explicit `instruction_steps.position` order. Its integer rowid is an FTS implementation key only; recipe identity remains the existing eight-byte BLOB.
- `recipe_search_fts`, an FTS5 external-content virtual table using the `trigram` tokenizer over title and instructions. FTS5 maintains its own shadow tables and indexes; application code must not write them directly.
- Triggers to backfill/maintain search documents when recipes are inserted, renamed or deleted, or instruction steps are inserted, edited, moved or deleted. Document-row triggers keep the FTS index synchronized. Existing rows are backfilled and the FTS index is rebuilt in the migration transaction.

Queries of three or more Unicode code points use a quoted, bound FTS phrase. Queries shorter than three code points use the deterministic `krecipes_lower()` SQLite scalar and `instr()` fallback. The scalar is registered on every Unit of Work connection and applies Rust Unicode lowercase mapping. The FTS trigram tokenizer is case-insensitive by default and does not remove diacritics. User text is never interpolated into SQL or FTS syntax.

The `rusqlite` adapter enables `bundled-full` so FTS5 is compiled into the pinned bundled SQLite runtime. No network service, remote search endpoint or external extension load is used. Migration `0006` is append-only; existing migrations `0001` through `0005` and prior schema fingerprints remain unchanged. The schema contains 29 ordinary application tables plus the FTS5 virtual table and its SQLite-managed shadow objects.

KRE-046 adds no recipe-content table, no persisted search presets and no new domain IDs. Search documents are derived and rebuildable from the owning recipe/instruction rows. The migration runs through the normal checksummed migration ledger. Tests use synthetic recipes and temporary databases only.
