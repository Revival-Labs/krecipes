-- KRE-041: append-only schema additions for revision-aware repositories and
-- the two accepted, explicitly distinct substitution relationship types.

ALTER TABLE recipes
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);

ALTER TABLE ingredient_catalogue_items
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);

ALTER TABLE units
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
    CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9223372036854775807);

CREATE TABLE catalogue_substitutions (
    ingredient_id BLOB NOT NULL,
    substitute_id BLOB NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 4294967295),
    PRIMARY KEY (ingredient_id, substitute_id),
    UNIQUE (ingredient_id, position),
    CHECK (ingredient_id <> substitute_id),
    FOREIGN KEY (ingredient_id) REFERENCES ingredient_catalogue_items(id) ON DELETE CASCADE,
    FOREIGN KEY (substitute_id) REFERENCES ingredient_catalogue_items(id) ON DELETE RESTRICT
) WITHOUT ROWID;

CREATE INDEX idx_catalogue_substitutions_target
    ON catalogue_substitutions(substitute_id);

CREATE TABLE recipe_ingredient_alternatives (
    ingredient_entry_id BLOB NOT NULL,
    catalogue_item_id BLOB NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 4294967295),
    PRIMARY KEY (ingredient_entry_id, catalogue_item_id),
    UNIQUE (ingredient_entry_id, position),
    FOREIGN KEY (ingredient_entry_id) REFERENCES ingredient_entries(id) ON DELETE CASCADE,
    FOREIGN KEY (catalogue_item_id) REFERENCES ingredient_catalogue_items(id) ON DELETE RESTRICT
) WITHOUT ROWID;

CREATE INDEX idx_recipe_ingredient_alternatives_catalogue
    ON recipe_ingredient_alternatives(catalogue_item_id);

CREATE TRIGGER recipes_revision_must_advance_once
BEFORE UPDATE ON recipes
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'recipe revision must advance by exactly one');
END;

CREATE TRIGGER ingredient_catalogue_revision_must_advance_once
BEFORE UPDATE ON ingredient_catalogue_items
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'ingredient catalogue revision must advance by exactly one');
END;

CREATE TRIGGER units_revision_must_advance_once
BEFORE UPDATE ON units
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'unit revision must advance by exactly one');
END;

CREATE TRIGGER ingredient_weight_conversions_validate_dimensions_insert
BEFORE INSERT ON ingredient_weight_conversions
WHEN (SELECT dimension FROM units WHERE id = NEW.target_unit_id) <> 'mass'
  OR (SELECT dimension FROM units WHERE id = NEW.source_unit_id) NOT IN ('mass', 'volume', 'count')
BEGIN
    SELECT RAISE(ABORT, 'ingredient weight conversion requires mass target and mass, volume or count source');
END;

CREATE TRIGGER ingredient_weight_conversions_validate_dimensions_update
BEFORE UPDATE OF source_unit_id, target_unit_id ON ingredient_weight_conversions
WHEN (SELECT dimension FROM units WHERE id = NEW.target_unit_id) <> 'mass'
  OR (SELECT dimension FROM units WHERE id = NEW.source_unit_id) NOT IN ('mass', 'volume', 'count')
BEGIN
    SELECT RAISE(ABORT, 'ingredient weight conversion requires mass target and mass, volume or count source');
END;

CREATE TRIGGER recipe_alternatives_reject_primary_duplicate_insert
BEFORE INSERT ON recipe_ingredient_alternatives
WHEN (SELECT catalogue_item_id FROM ingredient_entries WHERE id = NEW.ingredient_entry_id) = NEW.catalogue_item_id
BEGIN
    SELECT RAISE(ABORT, 'recipe alternative cannot repeat the primary catalogue item');
END;

CREATE TRIGGER recipe_alternatives_reject_primary_duplicate_update
BEFORE UPDATE OF ingredient_entry_id, catalogue_item_id ON recipe_ingredient_alternatives
WHEN (SELECT catalogue_item_id FROM ingredient_entries WHERE id = NEW.ingredient_entry_id) = NEW.catalogue_item_id
BEGIN
    SELECT RAISE(ABORT, 'recipe alternative cannot repeat the primary catalogue item');
END;


CREATE TRIGGER ingredient_entries_reject_primary_alternative_update
BEFORE UPDATE OF catalogue_item_id ON ingredient_entries
WHEN EXISTS (
    SELECT 1 FROM recipe_ingredient_alternatives
    WHERE ingredient_entry_id = OLD.id
      AND catalogue_item_id = NEW.catalogue_item_id
)
BEGIN
    SELECT RAISE(ABORT, 'primary catalogue item cannot also be a recipe alternative');
END;
