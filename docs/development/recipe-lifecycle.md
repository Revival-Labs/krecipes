# KRE-043 — Recipe lifecycle implementation notes

- **Scope:** recipe listing, detail access metadata, creation/edit persistence, duplication and dependency-aware deletion.
- **Decision:** [ADR-0007](../adr/ADR-0007-recipe-lifecycle-metadata-and-duplication-semantics.md)
- **Authorization:** [AUTH-KRE-0028](../governance/task-authorizations/AUTH-KRE-0028-KRE-043-recipe-lifecycle.md)
- **Storage baseline:** schema version `4`, append-only migration `0004_recipe_lifecycle_metadata`.
- **Data rule:** every test fixture and SQLite profile used for development is synthetic.

## Domain fields

`Recipe` owns its ordered instruction steps, ingredient entries and ingredient groups. Recipe-specific alternatives remain attached to their ingredient entry; catalogue-level substitutions remain a separate relation. `prep_time_minutes` is an optional unsigned whole-minute value. `None` means unknown and `Some(0)` is an explicit zero-minute value.

The repository returns a `RecipeRecord` containing the versioned domain aggregate and three UTC lifecycle values: creation, modification and most-recent detail access. Lifecycle timestamps use `YYYY-MM-DDTHH:MM:SS.mmmZ`. Reading a detail records `accessed_at` only; it must not change the aggregate revision or `updated_at`.

## Duplicate semantics

A duplicate receives a new root ID and new IDs for every instruction step, ingredient group and ingredient entry. Group references and alternative-owner references are remapped to the new child IDs. Recipe content, quantity values, preparation assignments, yield and preparation time are retained. Shared catalogue IDs are reused. Category links, ordered author credits and immutable attachment digest links are copied. The new recipe starts with default creation/modification timestamps and no access timestamp. Ratings are intentionally not copied.

ID allocation occurs inside the caller's write transaction. Each per-entity sequence is seeded above the maximum existing unsigned big-endian ID so pre-sequence rows cannot collide with newly issued IDs. Exhaustion is explicit; IDs never wrap through zero.

## Delete semantics

The preview counts recipe-owned instruction steps, ingredient entries, groups, category links, author links, ratings and attachment links. It is read-only. The presentation layer must show the preview and obtain an explicit confirmation before calling delete with the revision observed when the confirmation was prepared. Optimistic concurrency rejects stale confirmation. Recipe-owned rows and links cascade atomically; shared catalogue rows, attachment metadata and content-addressed bytes are retained.

## Transaction and validation boundary

Recipe root and owned-child writes use the existing SQLite Unit of Work. Category and author link replacement is available as an atomic application operation; foreign keys reject missing shared records and duplicate IDs are rejected before writes. Attachment payloads continue to use the existing immutable content-addressed store; recipe associations contain digests, never image bytes.

## Delivery status

The current source diff contains the domain preparation-time field and duplicate identity mapping, application lifecycle use cases, the schema-version-4 migration, metadata-aware SQLite repository operations and synthetic lifecycle tests. The Qt list/detail/editor dialogs, photo picker/read path, dirty-editor Save/Discard/Cancel workflow and UI end-to-end sequence are not yet implemented in this diff. Rust/Cargo and Qt builds/tests are `NOT RUN`; the diff is not compiled or applied to a local repository worktree. Do not treat this partial source patch as a completed KRE-043 delivery or as G4 approval.
