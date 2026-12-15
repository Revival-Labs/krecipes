-- KRecipes Modern: independently authored initial physical schema.
-- Numeric values and IDs use exact BLOB encodings; no REAL/NUMERIC storage.

CREATE TABLE yield_types (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    name TEXT NOT NULL UNIQUE CHECK (length(trim(name)) > 0),
    requires_unit INTEGER NOT NULL CHECK (requires_unit IN (0, 1))
) WITHOUT ROWID;

CREATE TABLE units (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    canonical_name TEXT NOT NULL CHECK (length(trim(canonical_name)) > 0),
    symbol TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(symbol)) > 0),
    dimension TEXT NOT NULL CHECK (dimension IN ('mass', 'volume', 'count', 'length', 'time', 'temperature'))
) WITHOUT ROWID;

CREATE TRIGGER units_reject_dimension_change_when_referenced
BEFORE UPDATE OF dimension ON units
WHEN NEW.dimension <> OLD.dimension
 AND (
    EXISTS (SELECT 1 FROM recipes WHERE yield_unit_id = OLD.id)
    OR EXISTS (SELECT 1 FROM ingredient_entries WHERE unit_id = OLD.id)
    OR EXISTS (SELECT 1 FROM unit_conversions WHERE source_unit_id = OLD.id OR target_unit_id = OLD.id)
    OR EXISTS (SELECT 1 FROM ingredient_weight_conversions WHERE source_unit_id = OLD.id OR target_unit_id = OLD.id)
    OR EXISTS (SELECT 1 FROM ingredient_property_values WHERE unit_id = OLD.id OR basis_unit_id = OLD.id)
 )
BEGIN
    SELECT RAISE(ABORT, 'unit dimension cannot change while the unit is referenced');
END;

CREATE TABLE recipes (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT,
    yield_type_id BLOB,
    yield_amount_coefficient BLOB,
    yield_amount_scale INTEGER,
    yield_unit_id BLOB,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (
        (yield_amount_coefficient IS NULL AND yield_amount_scale IS NULL)
        OR
        (typeof(yield_amount_coefficient) = 'blob'
            AND length(yield_amount_coefficient) = 16
            AND yield_amount_scale IS NOT NULL
            AND yield_amount_scale BETWEEN 0 AND 18
            AND substr(yield_amount_coefficient, 1, 1) < X'80')
    ),
    FOREIGN KEY (yield_type_id) REFERENCES yield_types(id) ON DELETE RESTRICT,
    FOREIGN KEY (yield_unit_id) REFERENCES units(id) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_recipes_yield_type ON recipes(yield_type_id);
CREATE INDEX idx_recipes_yield_unit ON recipes(yield_unit_id);

CREATE TRIGGER recipes_require_unit_for_unit_bearing_yield_insert
BEFORE INSERT ON recipes
WHEN NEW.yield_type_id IS NOT NULL
 AND (SELECT requires_unit FROM yield_types WHERE id = NEW.yield_type_id) = 1
 AND NEW.yield_unit_id IS NULL
BEGIN
    SELECT RAISE(ABORT, 'selected yield type requires a unit');
END;

CREATE TRIGGER recipes_require_unit_for_unit_bearing_yield_update
BEFORE UPDATE OF yield_type_id, yield_unit_id ON recipes
WHEN NEW.yield_type_id IS NOT NULL
 AND (SELECT requires_unit FROM yield_types WHERE id = NEW.yield_type_id) = 1
 AND NEW.yield_unit_id IS NULL
BEGIN
    SELECT RAISE(ABORT, 'selected yield type requires a unit');
END;

CREATE TRIGGER yield_types_reject_invalid_unit_policy_change
BEFORE UPDATE OF requires_unit ON yield_types
WHEN NEW.requires_unit = 1 AND OLD.requires_unit <> 1
 AND EXISTS (
    SELECT 1 FROM recipes
    WHERE yield_type_id = OLD.id AND yield_unit_id IS NULL
 )
BEGIN
    SELECT RAISE(ABORT, 'yield type cannot require a unit while referenced unitless recipes exist');
END;

CREATE TABLE instruction_steps (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    recipe_id BLOB NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 4294967295),
    instruction TEXT NOT NULL CHECK (length(trim(instruction)) > 0),
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    UNIQUE (recipe_id, position)
) WITHOUT ROWID;
CREATE INDEX idx_instruction_steps_recipe ON instruction_steps(recipe_id);

CREATE TABLE ingredient_catalogue_items (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    canonical_name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(canonical_name)) > 0),
    description TEXT
) WITHOUT ROWID;

CREATE TABLE catalogue_aliases (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    catalogue_item_id BLOB NOT NULL,
    alias TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(alias)) > 0),
    FOREIGN KEY (catalogue_item_id) REFERENCES ingredient_catalogue_items(id) ON DELETE CASCADE,
    UNIQUE (catalogue_item_id, alias)
) WITHOUT ROWID;
CREATE INDEX idx_catalogue_aliases_item ON catalogue_aliases(catalogue_item_id);

CREATE TABLE ingredient_groups (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    recipe_id BLOB NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 4294967295),
    name TEXT,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    UNIQUE (recipe_id, position),
    UNIQUE (recipe_id, id)
) WITHOUT ROWID;
CREATE INDEX idx_ingredient_groups_recipe ON ingredient_groups(recipe_id);

CREATE TABLE ingredient_entries (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    recipe_id BLOB NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 4294967295),
    catalogue_item_id BLOB,
    display_text TEXT NOT NULL CHECK (length(trim(display_text)) > 0),
    quantity_mode TEXT NOT NULL CHECK (quantity_mode IN ('unspecified', 'exact', 'range', 'to_taste')),
    amount_coefficient BLOB,
    amount_scale INTEGER,
    lower_coefficient BLOB,
    lower_scale INTEGER,
    upper_coefficient BLOB,
    upper_scale INTEGER,
    unit_id BLOB,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    FOREIGN KEY (catalogue_item_id) REFERENCES ingredient_catalogue_items(id) ON DELETE RESTRICT,
    FOREIGN KEY (unit_id) REFERENCES units(id) ON DELETE RESTRICT,
    UNIQUE (recipe_id, position),
    UNIQUE (recipe_id, id),
    CHECK (
        (quantity_mode = 'unspecified'
            AND amount_coefficient IS NULL AND amount_scale IS NULL
            AND lower_coefficient IS NULL AND lower_scale IS NULL
            AND upper_coefficient IS NULL AND upper_scale IS NULL AND unit_id IS NULL)
        OR
        (quantity_mode = 'exact'
            AND typeof(amount_coefficient) = 'blob' AND length(amount_coefficient) = 16
            AND amount_scale IS NOT NULL AND amount_scale BETWEEN 0 AND 18
            AND substr(amount_coefficient, 1, 1) < X'80'
            AND lower_coefficient IS NULL AND lower_scale IS NULL
            AND upper_coefficient IS NULL AND upper_scale IS NULL)
        OR
        (quantity_mode = 'range'
            AND amount_coefficient IS NULL AND amount_scale IS NULL
            AND typeof(lower_coefficient) = 'blob' AND length(lower_coefficient) = 16
            AND lower_scale IS NOT NULL AND lower_scale BETWEEN 0 AND 18
            AND typeof(upper_coefficient) = 'blob' AND length(upper_coefficient) = 16
            AND upper_scale IS NOT NULL AND upper_scale BETWEEN 0 AND 18
            AND substr(lower_coefficient, 1, 1) < X'80'
            AND substr(upper_coefficient, 1, 1) < X'80')
        OR
        (quantity_mode = 'to_taste'
            AND amount_coefficient IS NULL AND amount_scale IS NULL
            AND lower_coefficient IS NULL AND lower_scale IS NULL
            AND upper_coefficient IS NULL AND upper_scale IS NULL AND unit_id IS NULL)
    )
) WITHOUT ROWID;
CREATE INDEX idx_ingredient_entries_recipe ON ingredient_entries(recipe_id);
CREATE INDEX idx_ingredient_entries_catalogue ON ingredient_entries(catalogue_item_id);
CREATE INDEX idx_ingredient_entries_unit ON ingredient_entries(unit_id);

-- Group membership is a separate association so deleting a group does not
-- delete its recipe lines. Both composite foreign keys prove same-recipe ownership.
CREATE TABLE ingredient_group_members (
    recipe_id BLOB NOT NULL,
    group_id BLOB NOT NULL,
    ingredient_entry_id BLOB NOT NULL,
    PRIMARY KEY (group_id, ingredient_entry_id),
    UNIQUE (recipe_id, ingredient_entry_id),
    FOREIGN KEY (recipe_id, group_id) REFERENCES ingredient_groups(recipe_id, id) ON DELETE CASCADE,
    FOREIGN KEY (recipe_id, ingredient_entry_id) REFERENCES ingredient_entries(recipe_id, id) ON DELETE CASCADE
) WITHOUT ROWID;
CREATE INDEX idx_group_members_entry ON ingredient_group_members(recipe_id, ingredient_entry_id);

CREATE TABLE preparation_methods (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0),
    description TEXT
) WITHOUT ROWID;

CREATE TABLE ingredient_entry_preparations (
    ingredient_entry_id BLOB NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 4294967295),
    preparation_method_id BLOB NOT NULL,
    note TEXT,
    PRIMARY KEY (ingredient_entry_id, position),
    UNIQUE (ingredient_entry_id, preparation_method_id),
    FOREIGN KEY (ingredient_entry_id) REFERENCES ingredient_entries(id) ON DELETE CASCADE,
    FOREIGN KEY (preparation_method_id) REFERENCES preparation_methods(id) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_entry_preparations_method ON ingredient_entry_preparations(preparation_method_id);

CREATE TABLE unit_conversions (
    source_unit_id BLOB NOT NULL,
    target_unit_id BLOB NOT NULL,
    factor_numerator BLOB NOT NULL CHECK (typeof(factor_numerator) = 'blob' AND length(factor_numerator) = 16 AND substr(factor_numerator, 1, 1) < X'80' AND factor_numerator <> zeroblob(16)),
    factor_denominator BLOB NOT NULL CHECK (typeof(factor_denominator) = 'blob' AND length(factor_denominator) = 16 AND substr(factor_denominator, 1, 1) < X'80' AND factor_denominator <> zeroblob(16)),
    offset_numerator BLOB NOT NULL CHECK (typeof(offset_numerator) = 'blob' AND length(offset_numerator) = 16),
    offset_denominator BLOB NOT NULL CHECK (typeof(offset_denominator) = 'blob' AND length(offset_denominator) = 16 AND substr(offset_denominator, 1, 1) < X'80' AND offset_denominator <> zeroblob(16)),
    PRIMARY KEY (source_unit_id, target_unit_id),
    CHECK (source_unit_id <> target_unit_id),
    FOREIGN KEY (source_unit_id) REFERENCES units(id) ON DELETE RESTRICT,
    FOREIGN KEY (target_unit_id) REFERENCES units(id) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_unit_conversions_target ON unit_conversions(target_unit_id);

CREATE TRIGGER unit_conversions_reject_dimension_mismatch_insert
BEFORE INSERT ON unit_conversions
WHEN (SELECT dimension FROM units WHERE id = NEW.source_unit_id)
     IS NOT (SELECT dimension FROM units WHERE id = NEW.target_unit_id)
BEGIN
    SELECT RAISE(ABORT, 'generic unit conversion cannot cross physical dimensions');
END;

CREATE TRIGGER unit_conversions_reject_dimension_mismatch_update
BEFORE UPDATE OF source_unit_id, target_unit_id ON unit_conversions
WHEN (SELECT dimension FROM units WHERE id = NEW.source_unit_id)
     IS NOT (SELECT dimension FROM units WHERE id = NEW.target_unit_id)
BEGIN
    SELECT RAISE(ABORT, 'generic unit conversion cannot cross physical dimensions');
END;

CREATE TABLE ingredient_weight_conversions (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    catalogue_item_id BLOB NOT NULL,
    source_unit_id BLOB NOT NULL,
    target_unit_id BLOB NOT NULL,
    preparation_method_id BLOB,
    factor_numerator BLOB NOT NULL CHECK (typeof(factor_numerator) = 'blob' AND length(factor_numerator) = 16 AND substr(factor_numerator, 1, 1) < X'80' AND factor_numerator <> zeroblob(16)),
    factor_denominator BLOB NOT NULL CHECK (typeof(factor_denominator) = 'blob' AND length(factor_denominator) = 16 AND substr(factor_denominator, 1, 1) < X'80' AND factor_denominator <> zeroblob(16)),
    FOREIGN KEY (catalogue_item_id) REFERENCES ingredient_catalogue_items(id) ON DELETE RESTRICT,
    FOREIGN KEY (source_unit_id) REFERENCES units(id) ON DELETE RESTRICT,
    FOREIGN KEY (target_unit_id) REFERENCES units(id) ON DELETE RESTRICT,
    FOREIGN KEY (preparation_method_id) REFERENCES preparation_methods(id) ON DELETE RESTRICT,
    CHECK (source_unit_id <> target_unit_id)
) WITHOUT ROWID;
CREATE UNIQUE INDEX uq_ingredient_weight_no_preparation
    ON ingredient_weight_conversions(catalogue_item_id, source_unit_id, target_unit_id)
    WHERE preparation_method_id IS NULL;
CREATE UNIQUE INDEX uq_ingredient_weight_with_preparation
    ON ingredient_weight_conversions(catalogue_item_id, source_unit_id, target_unit_id, preparation_method_id)
    WHERE preparation_method_id IS NOT NULL;
CREATE INDEX idx_ingredient_weight_source ON ingredient_weight_conversions(source_unit_id);
CREATE INDEX idx_ingredient_weight_target ON ingredient_weight_conversions(target_unit_id);
CREATE INDEX idx_ingredient_weight_preparation ON ingredient_weight_conversions(preparation_method_id);

CREATE TABLE categories (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    parent_id BLOB,
    name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0),
    FOREIGN KEY (parent_id) REFERENCES categories(id) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_categories_parent ON categories(parent_id);

CREATE TRIGGER categories_reject_cycle_insert
BEFORE INSERT ON categories
WHEN NEW.parent_id IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'category hierarchy cycle')
    WHERE NEW.parent_id = NEW.id
       OR EXISTS (
            WITH RECURSIVE descendants(id) AS (
                SELECT id FROM categories WHERE parent_id = NEW.id
                UNION ALL
                SELECT category.id
                FROM categories AS category
                JOIN descendants ON category.parent_id = descendants.id
            )
            SELECT 1 FROM descendants WHERE id = NEW.parent_id
       );
END;

CREATE TRIGGER categories_reject_cycle_update
BEFORE UPDATE OF parent_id ON categories
WHEN NEW.parent_id IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'category hierarchy cycle')
    WHERE NEW.parent_id = NEW.id
       OR EXISTS (
            WITH RECURSIVE descendants(id) AS (
                SELECT id FROM categories WHERE parent_id = NEW.id
                UNION ALL
                SELECT category.id
                FROM categories AS category
                JOIN descendants ON category.parent_id = descendants.id
            )
            SELECT 1 FROM descendants WHERE id = NEW.parent_id
       );
END;

CREATE TABLE recipe_categories (
    recipe_id BLOB NOT NULL,
    category_id BLOB NOT NULL,
    PRIMARY KEY (recipe_id, category_id),
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_recipe_categories_category ON recipe_categories(category_id);

CREATE TABLE authors (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    display_name TEXT NOT NULL CHECK (length(trim(display_name)) > 0)
) WITHOUT ROWID;
CREATE INDEX idx_authors_display_name ON authors(display_name COLLATE NOCASE);

CREATE TABLE recipe_authors (
    recipe_id BLOB NOT NULL,
    author_id BLOB NOT NULL,
    credit_position INTEGER NOT NULL CHECK (credit_position BETWEEN 0 AND 4294967295),
    PRIMARY KEY (recipe_id, author_id),
    UNIQUE (recipe_id, credit_position),
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    FOREIGN KEY (author_id) REFERENCES authors(id) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_recipe_authors_author ON recipe_authors(author_id);

CREATE TABLE ratings (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    recipe_id BLOB NOT NULL,
    rater_label TEXT,
    comment TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
) WITHOUT ROWID;
CREATE INDEX idx_ratings_recipe ON ratings(recipe_id);

CREATE TABLE rating_criteria (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0)
) WITHOUT ROWID;

CREATE TABLE rating_scores (
    rating_id BLOB NOT NULL,
    criterion_id BLOB NOT NULL,
    score INTEGER NOT NULL CHECK (score >= 0),
    PRIMARY KEY (rating_id, criterion_id),
    FOREIGN KEY (rating_id) REFERENCES ratings(id) ON DELETE CASCADE,
    FOREIGN KEY (criterion_id) REFERENCES rating_criteria(id) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_rating_scores_criterion ON rating_scores(criterion_id);

CREATE TABLE ingredient_properties (
    id BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(id) = 'blob' AND length(id) = 8 AND id <> zeroblob(8)),
    name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0),
    semantic_kind TEXT NOT NULL CHECK (semantic_kind IN ('nutrient', 'physical', 'other')),
    dimension TEXT NOT NULL CHECK (dimension IN ('mass', 'volume', 'count', 'length', 'time', 'temperature', 'dimensionless')),
    measurement_basis TEXT NOT NULL CHECK (measurement_basis IN ('per_unit', 'per_100g', 'per_100ml', 'absolute'))
) WITHOUT ROWID;

CREATE TABLE ingredient_property_values (
    catalogue_item_id BLOB NOT NULL,
    property_id BLOB NOT NULL,
    value_state TEXT NOT NULL CHECK (value_state IN ('exact', 'unknown', 'not_applicable')),
    value_coefficient BLOB,
    value_scale INTEGER,
    unit_id BLOB,
    basis_coefficient BLOB,
    basis_scale INTEGER,
    basis_unit_id BLOB,
    PRIMARY KEY (catalogue_item_id, property_id),
    FOREIGN KEY (catalogue_item_id) REFERENCES ingredient_catalogue_items(id) ON DELETE RESTRICT,
    FOREIGN KEY (property_id) REFERENCES ingredient_properties(id) ON DELETE RESTRICT,
    FOREIGN KEY (unit_id) REFERENCES units(id) ON DELETE RESTRICT,
    FOREIGN KEY (basis_unit_id) REFERENCES units(id) ON DELETE RESTRICT,
    CHECK (
        (value_state = 'exact'
            AND typeof(value_coefficient) = 'blob' AND length(value_coefficient) = 16
            AND value_scale IS NOT NULL AND value_scale BETWEEN 0 AND 18)
        OR
        (value_state IN ('unknown', 'not_applicable')
            AND value_coefficient IS NULL AND value_scale IS NULL
            AND unit_id IS NULL AND basis_coefficient IS NULL
            AND basis_scale IS NULL AND basis_unit_id IS NULL)
    ),
    CHECK (
        (basis_coefficient IS NULL AND basis_scale IS NULL AND basis_unit_id IS NULL)
        OR
        (typeof(basis_coefficient) = 'blob' AND length(basis_coefficient) = 16
            AND substr(basis_coefficient, 1, 1) < X'80'
            AND basis_coefficient <> zeroblob(16)
            AND basis_scale IS NOT NULL AND basis_scale BETWEEN 0 AND 18 AND basis_unit_id IS NOT NULL)
    )
) WITHOUT ROWID;
CREATE INDEX idx_property_values_property ON ingredient_property_values(property_id);
CREATE INDEX idx_property_values_unit ON ingredient_property_values(unit_id);
CREATE INDEX idx_property_values_basis_unit ON ingredient_property_values(basis_unit_id);

CREATE TRIGGER ingredient_property_values_validate_units_insert
BEFORE INSERT ON ingredient_property_values
WHEN NEW.value_state = 'exact'
 AND EXISTS (
    SELECT 1
    FROM ingredient_properties AS property
    WHERE property.id = NEW.property_id
      AND (
        (property.dimension = 'dimensionless' AND NEW.unit_id IS NOT NULL)
        OR
        (property.dimension <> 'dimensionless' AND (
            NEW.unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.unit_id) IS NOT property.dimension
        ))
        OR
        (property.measurement_basis = 'absolute' AND (
            NEW.basis_coefficient IS NOT NULL OR NEW.basis_scale IS NOT NULL OR NEW.basis_unit_id IS NOT NULL
        ))
        OR
        (property.measurement_basis = 'per_unit' AND (
            NEW.basis_coefficient IS NULL OR NEW.basis_scale IS NULL OR NEW.basis_unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.basis_unit_id) IS NOT 'count'
        ))
        OR
        (property.measurement_basis = 'per_100g' AND (
            NEW.basis_coefficient IS NULL OR NEW.basis_scale IS NULL OR NEW.basis_unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.basis_unit_id) IS NOT 'mass'
        ))
        OR
        (property.measurement_basis = 'per_100ml' AND (
            NEW.basis_coefficient IS NULL OR NEW.basis_scale IS NULL OR NEW.basis_unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.basis_unit_id) IS NOT 'volume'
        ))
      )
 )
BEGIN
    SELECT RAISE(ABORT, 'ingredient property value has an incompatible unit or measurement basis');
END;

CREATE TRIGGER ingredient_property_values_validate_units_update
BEFORE UPDATE OF property_id, value_state, unit_id, basis_unit_id, basis_coefficient, basis_scale
ON ingredient_property_values
WHEN NEW.value_state = 'exact'
 AND EXISTS (
    SELECT 1
    FROM ingredient_properties AS property
    WHERE property.id = NEW.property_id
      AND (
        (property.dimension = 'dimensionless' AND NEW.unit_id IS NOT NULL)
        OR
        (property.dimension <> 'dimensionless' AND (
            NEW.unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.unit_id) IS NOT property.dimension
        ))
        OR
        (property.measurement_basis = 'absolute' AND (
            NEW.basis_coefficient IS NOT NULL OR NEW.basis_scale IS NOT NULL OR NEW.basis_unit_id IS NOT NULL
        ))
        OR
        (property.measurement_basis = 'per_unit' AND (
            NEW.basis_coefficient IS NULL OR NEW.basis_scale IS NULL OR NEW.basis_unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.basis_unit_id) IS NOT 'count'
        ))
        OR
        (property.measurement_basis = 'per_100g' AND (
            NEW.basis_coefficient IS NULL OR NEW.basis_scale IS NULL OR NEW.basis_unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.basis_unit_id) IS NOT 'mass'
        ))
        OR
        (property.measurement_basis = 'per_100ml' AND (
            NEW.basis_coefficient IS NULL OR NEW.basis_scale IS NULL OR NEW.basis_unit_id IS NULL
            OR (SELECT dimension FROM units WHERE id = NEW.basis_unit_id) IS NOT 'volume'
        ))
      )
 )
BEGIN
    SELECT RAISE(ABORT, 'ingredient property value has an incompatible unit or measurement basis');
END;

CREATE TRIGGER ingredient_properties_reject_semantics_change_when_referenced
BEFORE UPDATE OF dimension, measurement_basis ON ingredient_properties
WHEN (NEW.dimension <> OLD.dimension OR NEW.measurement_basis <> OLD.measurement_basis)
 AND EXISTS (
    SELECT 1 FROM ingredient_property_values WHERE property_id = OLD.id
 )
BEGIN
    SELECT RAISE(ABORT, 'ingredient property semantics cannot change while values reference it');
END;

CREATE TABLE attachments (
    sha256 BLOB NOT NULL PRIMARY KEY
        CHECK (typeof(sha256) = 'blob' AND length(sha256) = 32),
    byte_length INTEGER NOT NULL CHECK (byte_length >= 0),
    media_type TEXT NOT NULL CHECK (length(trim(media_type)) > 0),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) WITHOUT ROWID;

CREATE TABLE recipe_attachments (
    recipe_id BLOB NOT NULL,
    attachment_sha256 BLOB NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 4294967295),
    role TEXT NOT NULL DEFAULT 'image' CHECK (role IN ('image', 'document', 'other')),
    alt_text TEXT,
    PRIMARY KEY (recipe_id, attachment_sha256),
    UNIQUE (recipe_id, position),
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    FOREIGN KEY (attachment_sha256) REFERENCES attachments(sha256) ON DELETE RESTRICT
) WITHOUT ROWID;
CREATE INDEX idx_recipe_attachments_digest ON recipe_attachments(attachment_sha256);

CREATE TABLE id_sequences (
    sequence_name TEXT NOT NULL PRIMARY KEY CHECK (length(trim(sequence_name)) > 0),
    next_value BLOB NOT NULL
        CHECK (typeof(next_value) = 'blob' AND length(next_value) = 8 AND next_value <> zeroblob(8)),
    exhausted INTEGER NOT NULL DEFAULT 0 CHECK (exhausted IN (0, 1))
) WITHOUT ROWID;
