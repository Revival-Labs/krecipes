-- KRE-044: revision-aware shared catalogue maintenance and unit aliases.
-- Existing rows receive revision 1. Earlier migration files remain immutable.

ALTER TABLE preparation_methods
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);
ALTER TABLE categories
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);
ALTER TABLE authors
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);
ALTER TABLE yield_types
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);
ALTER TABLE ingredient_properties
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);

CREATE TABLE unit_aliases (
    unit_id BLOB NOT NULL,
    alias TEXT NOT NULL COLLATE NOCASE CHECK (length(trim(alias)) > 0),
    PRIMARY KEY (unit_id, alias),
    UNIQUE (alias),
    FOREIGN KEY (unit_id) REFERENCES units(id) ON DELETE CASCADE
) WITHOUT ROWID;
-- A unit's canonical name, symbol and aliases occupy one shared case-insensitive
-- namespace. The triggers cover both insertion directions, so an alias cannot
-- silently shadow a unit created later.
CREATE TRIGGER unit_aliases_reject_existing_name_insert
BEFORE INSERT ON unit_aliases
WHEN EXISTS (
    SELECT 1 FROM units
    WHERE canonical_name = NEW.alias COLLATE NOCASE
       OR symbol = NEW.alias COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'unit alias conflicts with a canonical name or symbol');
END;

CREATE TRIGGER unit_aliases_reject_existing_name_update
BEFORE UPDATE OF alias, unit_id ON unit_aliases
WHEN EXISTS (
    SELECT 1 FROM units
    WHERE canonical_name = NEW.alias COLLATE NOCASE
       OR symbol = NEW.alias COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'unit alias conflicts with a canonical name or symbol');
END;

CREATE TRIGGER units_reject_alias_collision_insert
BEFORE INSERT ON units
WHEN EXISTS (
    SELECT 1 FROM unit_aliases
    WHERE alias = NEW.canonical_name COLLATE NOCASE
       OR alias = NEW.symbol COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'unit name or symbol conflicts with an alias');
END;

CREATE TRIGGER units_reject_alias_collision_update
BEFORE UPDATE OF canonical_name, symbol ON units
WHEN EXISTS (
    SELECT 1 FROM unit_aliases
    WHERE alias = NEW.canonical_name COLLATE NOCASE
       OR alias = NEW.symbol COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'unit name or symbol conflicts with an alias');
END;

CREATE TRIGGER preparation_methods_revision_must_advance_once
BEFORE UPDATE ON preparation_methods
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'preparation method revision must advance by exactly one');
END;
CREATE TRIGGER categories_revision_must_advance_once
BEFORE UPDATE ON categories
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'category revision must advance by exactly one');
END;
CREATE TRIGGER authors_revision_must_advance_once
BEFORE UPDATE ON authors
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'author revision must advance by exactly one');
END;
CREATE TRIGGER yield_types_revision_must_advance_once
BEFORE UPDATE ON yield_types
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'yield type revision must advance by exactly one');
END;
CREATE TRIGGER ingredient_properties_revision_must_advance_once
BEFORE UPDATE ON ingredient_properties
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'ingredient property revision must advance by exactly one');
END;

-- Category hierarchy updates must remain valid even when performed outside the UI.
-- The version-1 recursive triggers continue to reject self and indirect cycles.

CREATE TRIGGER units_reject_name_symbol_collision_insert
BEFORE INSERT ON units
WHEN EXISTS (
    SELECT 1 FROM units
    WHERE canonical_name = NEW.canonical_name COLLATE NOCASE
       OR canonical_name = NEW.symbol COLLATE NOCASE
       OR symbol = NEW.canonical_name COLLATE NOCASE
       OR symbol = NEW.symbol COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'unit canonical name or symbol already exists');
END;

CREATE TRIGGER units_reject_name_symbol_collision_update
BEFORE UPDATE OF canonical_name, symbol ON units
WHEN EXISTS (
    SELECT 1 FROM units
    WHERE id <> OLD.id
     AND (
          canonical_name = NEW.canonical_name COLLATE NOCASE
          OR canonical_name = NEW.symbol COLLATE NOCASE
          OR symbol = NEW.canonical_name COLLATE NOCASE
          OR symbol = NEW.symbol COLLATE NOCASE
      )
)
BEGIN
    SELECT RAISE(ABORT, 'unit canonical name or symbol already exists');
END;


CREATE TRIGGER catalogue_aliases_reject_canonical_collision_insert
BEFORE INSERT ON catalogue_aliases
WHEN EXISTS (
    SELECT 1 FROM ingredient_catalogue_items
    WHERE canonical_name = NEW.alias COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'ingredient alias conflicts with a canonical catalogue name');
END;

CREATE TRIGGER catalogue_aliases_reject_canonical_collision_update
BEFORE UPDATE OF alias, catalogue_item_id ON catalogue_aliases
WHEN EXISTS (
    SELECT 1 FROM ingredient_catalogue_items
    WHERE canonical_name = NEW.alias COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'ingredient alias conflicts with a canonical catalogue name');
END;

CREATE TRIGGER ingredients_reject_alias_collision_insert
BEFORE INSERT ON ingredient_catalogue_items
WHEN EXISTS (
    SELECT 1 FROM catalogue_aliases
    WHERE alias = NEW.canonical_name COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'ingredient canonical name conflicts with an alias');
END;

CREATE TRIGGER ingredients_reject_alias_collision_update
BEFORE UPDATE OF canonical_name ON ingredient_catalogue_items
WHEN EXISTS (
    SELECT 1 FROM catalogue_aliases
    WHERE alias = NEW.canonical_name COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'ingredient canonical name conflicts with an alias');
END;

CREATE TRIGGER authors_reject_duplicate_display_name_insert
BEFORE INSERT ON authors
WHEN EXISTS (
    SELECT 1 FROM authors WHERE display_name = NEW.display_name COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'author display name already exists');
END;

CREATE TRIGGER authors_reject_duplicate_display_name_update
BEFORE UPDATE OF display_name ON authors
WHEN EXISTS (
    SELECT 1 FROM authors
    WHERE id <> OLD.id AND display_name = NEW.display_name COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'author display name already exists');
END;

CREATE TRIGGER yield_types_reject_duplicate_name_insert
BEFORE INSERT ON yield_types
WHEN EXISTS (
    SELECT 1 FROM yield_types WHERE name = NEW.name COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'yield type name already exists');
END;

CREATE TRIGGER yield_types_reject_duplicate_name_update
BEFORE UPDATE OF name ON yield_types
WHEN EXISTS (
    SELECT 1 FROM yield_types
    WHERE id <> OLD.id AND name = NEW.name COLLATE NOCASE
)
BEGIN
    SELECT RAISE(ABORT, 'yield type name already exists');
END;
