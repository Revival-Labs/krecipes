/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
mod common;

use common::{id, migrated_database};
use krecipes_persistence::{
    decode_decimal, decode_id, encode_i128, encode_id, open_database, verify_connection,
};

#[test]
fn every_new_connection_enforces_foreign_keys_wal_and_full_sync() {
    let (directory, connection) = migrated_database("foreign-keys");
    verify_connection(&connection).expect("first connection is correctly configured");
    drop(connection);

    let second = open_database(directory.path().join("test.sqlite"))
        .expect("open second configured connection");
    verify_connection(&second).expect("second connection is independently configured");
    let foreign_keys: i64 = second
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("read foreign key setting");
    let synchronous: i64 = second
        .query_row("PRAGMA synchronous", [], |row| row.get(0))
        .expect("read synchronous setting");
    let journal_mode: String = second
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .expect("read journal setting");
    assert_eq!(foreign_keys, 1);
    assert_eq!(synchronous, 2);
    assert_eq!(journal_mode.to_ascii_lowercase(), "wal");
}

#[test]
fn invalid_references_and_cross_recipe_group_membership_are_rejected() {
    let (_directory, connection) = migrated_database("foreign-integrity");
    let invalid_entry = connection.execute(
        "INSERT INTO ingredient_entries \
         (id, recipe_id, position, display_text, quantity_mode) \
         VALUES (?1, ?2, 0, 'synthetic', 'unspecified')",
        (id(10).as_slice(), id(999).as_slice()),
    );
    assert!(invalid_entry.is_err(), "missing recipe FK must be rejected");

    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, 'recipe one'), (?2, 'recipe two')",
            (id(1).as_slice(), id(2).as_slice()),
        )
        .expect("insert synthetic recipes");
    connection
        .execute(
            "INSERT INTO ingredient_groups (id, recipe_id, position, name) VALUES (?1, ?2, 0, 'group')",
            (id(3).as_slice(), id(1).as_slice()),
        )
        .expect("insert synthetic group");
    connection
        .execute(
            "INSERT INTO ingredient_entries (id, recipe_id, position, display_text, quantity_mode) \
             VALUES (?1, ?2, 0, 'line', 'unspecified')",
            (id(4).as_slice(), id(2).as_slice()),
        )
        .expect("insert ingredient in second recipe");

    let cross_recipe_group = connection.execute(
        "INSERT INTO ingredient_group_members (recipe_id, group_id, ingredient_entry_id) \
         VALUES (?1, ?2, ?3)",
        (id(2).as_slice(), id(3).as_slice(), id(4).as_slice()),
    );
    assert!(
        cross_recipe_group.is_err(),
        "composite FK must prove same-recipe ownership"
    );
}

#[test]
fn shared_catalogue_rows_are_restricted_while_recipe_owned_rows_cascade() {
    let (_directory, connection) = migrated_database("deletion-policy");
    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, 'synthetic')",
            [id(1).as_slice()],
        )
        .expect("insert recipe");
    connection
        .execute(
            "INSERT INTO ingredient_catalogue_items (id, canonical_name) VALUES (?1, 'Flour')",
            [id(2).as_slice()],
        )
        .expect("insert catalogue item");
    connection
        .execute(
            "INSERT INTO ingredient_entries \
             (id, recipe_id, position, catalogue_item_id, display_text, quantity_mode) \
             VALUES (?1, ?2, 0, ?3, 'Flour', 'unspecified')",
            (id(3).as_slice(), id(1).as_slice(), id(2).as_slice()),
        )
        .expect("link ingredient entry");

    assert!(connection
        .execute(
            "DELETE FROM ingredient_catalogue_items WHERE id = ?1",
            [id(2).as_slice()]
        )
        .is_err());
    connection
        .execute("DELETE FROM recipes WHERE id = ?1", [id(1).as_slice()])
        .expect("delete recipe aggregate");
    let remaining_lines: i64 = connection
        .query_row("SELECT COUNT(*) FROM ingredient_entries", [], |row| {
            row.get(0)
        })
        .expect("count recipe lines");
    let remaining_catalogue: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM ingredient_catalogue_items",
            [],
            |row| row.get(0),
        )
        .expect("count catalogue records");
    assert_eq!(remaining_lines, 0);
    assert_eq!(remaining_catalogue, 1);
}

#[test]
fn category_cycle_updates_are_rejected() {
    let (_directory, connection) = migrated_database("category-cycle");
    connection
        .execute(
            "INSERT INTO categories (id, name) VALUES (?1, 'A'), (?2, 'B')",
            (id(1).as_slice(), id(2).as_slice()),
        )
        .expect("insert categories");
    connection
        .execute(
            "UPDATE categories SET parent_id = ?1, revision = revision + 1 WHERE id = ?2",
            (id(1).as_slice(), id(2).as_slice()),
        )
        .expect("set B below A");
    let cycle = connection.execute(
        "UPDATE categories SET parent_id = ?1, revision = revision + 1 WHERE id = ?2",
        (id(2).as_slice(), id(1).as_slice()),
    );
    assert!(cycle.is_err(), "cycle trigger must reject A below B");
}

#[test]
fn generic_conversions_and_property_values_enforce_dimensions() {
    let (_directory, connection) = migrated_database("measurement-dimensions");
    connection
        .execute(
            "INSERT INTO units (id, canonical_name, symbol, dimension) VALUES \
             (?1, 'gram', 'g', 'mass'), (?2, 'millilitre', 'ml', 'volume'), \
             (?3, 'piece', 'pc', 'count')",
            (id(10).as_slice(), id(11).as_slice(), id(12).as_slice()),
        )
        .expect("insert synthetic units");
    connection
        .execute(
            "INSERT INTO unit_conversions \
             (source_unit_id, target_unit_id, factor_numerator, factor_denominator, offset_numerator, offset_denominator) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (
                id(10).as_slice(),
                id(11).as_slice(),
                1_i128.to_be_bytes().as_slice(),
                1_i128.to_be_bytes().as_slice(),
                0_i128.to_be_bytes().as_slice(),
                1_i128.to_be_bytes().as_slice(),
            ),
        )
        .expect_err("generic unit conversion must not cross dimensions");

    connection
        .execute(
            "INSERT INTO ingredient_properties (id, name, semantic_kind, dimension, measurement_basis) \
             VALUES (?1, 'protein', 'nutrient', 'mass', 'per_100g')",
            [id(20).as_slice()],
        )
        .expect("insert synthetic ingredient property");
    connection
        .execute(
            "INSERT INTO ingredient_catalogue_items (id, canonical_name) VALUES (?1, 'synthetic food')",
            [id(21).as_slice()],
        )
        .expect("insert synthetic catalogue item");
    connection
        .execute(
            "INSERT INTO ingredient_property_values \
             (catalogue_item_id, property_id, value_state, value_coefficient, value_scale, unit_id, basis_coefficient, basis_scale, basis_unit_id) \
             VALUES (?1, ?2, 'exact', ?3, 0, ?4, ?5, 0, ?6)",
            (
                id(21).as_slice(),
                id(20).as_slice(),
                12_i128.to_be_bytes().as_slice(),
                id(12).as_slice(),
                100_i128.to_be_bytes().as_slice(),
                id(12).as_slice(),
            ),
        )
        .expect_err("mass-valued property must reject count units and count-based denominators");
}

#[test]
fn unit_bearing_yield_type_requires_an_explicit_unit() {
    let (_directory, connection) = migrated_database("yield-unit-policy");
    connection
        .execute(
            "INSERT INTO yield_types (id, name, requires_unit) VALUES (?1, 'volume', 1)",
            [id(90).as_slice()],
        )
        .expect("insert synthetic unit-bearing yield type");
    assert!(connection
        .execute(
            "INSERT INTO recipes (id, title, yield_type_id) VALUES (?1, 'synthetic', ?2)",
            (id(91).as_slice(), id(90).as_slice()),
        )
        .is_err());
}

#[test]
fn changing_a_referenced_unit_dimension_is_rejected() {
    let (_directory, connection) = migrated_database("immutable-unit-dimension");
    connection
        .execute(
            "INSERT INTO units (id, canonical_name, symbol, dimension) VALUES (?1, 'gram', 'g', 'mass')",
            [id(101).as_slice()],
        )
        .expect("insert unit");
    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, 'synthetic')",
            [id(102).as_slice()],
        )
        .expect("insert recipe");
    connection
        .execute(
            "INSERT INTO ingredient_entries \
             (id, recipe_id, position, display_text, quantity_mode, amount_coefficient, amount_scale, unit_id) \
             VALUES (?1, ?2, 0, 'line', 'exact', ?3, 0, ?4)",
            (
                id(103).as_slice(),
                id(102).as_slice(),
                1_i128.to_be_bytes().as_slice(),
                id(101).as_slice(),
            ),
        )
        .expect("link unit to recipe line");
    assert!(connection
        .execute(
            "UPDATE units SET dimension = 'volume' WHERE id = ?1",
            [id(101).as_slice()]
        )
        .is_err());
}

#[test]
fn raw_unconfigured_connection_fails_closed() {
    let (directory, _connection) = migrated_database("unconfigured-connection");
    let raw = rusqlite::Connection::open(directory.path().join("test.sqlite"))
        .expect("open raw SQLite connection");
    raw.execute_batch("PRAGMA foreign_keys = OFF;")
        .expect("disable foreign-key enforcement on the raw connection");
    let foreign_keys: i64 = raw
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("read raw connection foreign-key setting");
    assert_eq!(
        foreign_keys, 0,
        "test precondition: foreign keys must be off"
    );
    assert!(verify_connection(&raw).is_err());
}

#[test]
fn full_width_ids_and_decimal_coefficients_round_trip_through_blob_columns() {
    let (_directory, connection) = migrated_database("blob-round-trip");
    let recipe_id = std::num::NonZeroU64::new(u64::MAX).expect("non-zero maximum ID");
    let entry_id = std::num::NonZeroU64::new(u64::MAX - 1).expect("non-zero entry ID");
    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, 'full-width synthetic recipe')",
            [encode_id(recipe_id).as_slice()],
        )
        .expect("insert full-width recipe ID");
    connection
        .execute(
            "INSERT INTO ingredient_entries \
             (id, recipe_id, position, display_text, quantity_mode, amount_coefficient, amount_scale) \
             VALUES (?1, ?2, 0, 'full-width amount', 'exact', ?3, 18)",
            (
                encode_id(entry_id).as_slice(),
                encode_id(recipe_id).as_slice(),
                encode_i128(i128::MAX).as_slice(),
            ),
        )
        .expect("insert full-width ID and Decimal BLOB");
    let stored_id: Vec<u8> = connection
        .query_row(
            "SELECT id FROM ingredient_entries WHERE recipe_id = ?1",
            [encode_id(recipe_id).as_slice()],
            |row| row.get(0),
        )
        .expect("read entry ID BLOB");
    let stored_decimal: (Vec<u8>, i64) = connection
        .query_row(
            "SELECT amount_coefficient, amount_scale FROM ingredient_entries WHERE id = ?1",
            [encode_id(entry_id).as_slice()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read Decimal BLOB and scale");
    assert_eq!(
        decode_id(&stored_id).expect("decode full-width ID"),
        entry_id
    );
    assert_eq!(
        decode_decimal(&stored_decimal.0, stored_decimal.1)
            .expect("decode full-width Decimal")
            .coefficient(),
        i128::MAX
    );
}

#[test]
fn category_cycles_are_rejected_even_in_one_multirow_insert() {
    let (_directory, connection) = migrated_database("category-cycle-insert");
    let cycle = connection.execute(
        "INSERT INTO categories (id, parent_id, name) VALUES \
         (?1, ?2, 'A'), (?2, ?1, 'B')",
        (id(1).as_slice(), id(2).as_slice()),
    );
    assert!(
        cycle.is_err(),
        "a multirow insert must not create a category cycle"
    );
    let count: i64 = connection
        .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
        .expect("count categories after rejected insert");
    assert_eq!(
        count, 0,
        "the failed statement must leave no partial hierarchy"
    );
}

#[test]
fn referenced_property_semantics_and_yield_unit_policy_cannot_be_weakened_or_invalidated() {
    let (_directory, connection) = migrated_database("referenced-semantics");
    connection
        .execute(
            "INSERT INTO units (id, canonical_name, symbol, dimension) VALUES (?1, 'gram', 'g', 'mass')",
            [id(1).as_slice()],
        )
        .expect("insert mass unit");
    connection
        .execute(
            "INSERT INTO ingredient_properties (id, name, semantic_kind, dimension, measurement_basis) \
             VALUES (?1, 'protein', 'nutrient', 'mass', 'per_100g')",
            [id(2).as_slice()],
        )
        .expect("insert property");
    connection
        .execute(
            "INSERT INTO ingredient_catalogue_items (id, canonical_name) VALUES (?1, 'synthetic food')",
            [id(3).as_slice()],
        )
        .expect("insert catalogue item");
    connection
        .execute(
            "INSERT INTO ingredient_property_values \
             (catalogue_item_id, property_id, value_state, value_coefficient, value_scale, unit_id, basis_coefficient, basis_scale, basis_unit_id) \
             VALUES (?1, ?2, 'exact', ?3, 0, ?4, ?5, 0, ?4)",
            (
                id(3).as_slice(),
                id(2).as_slice(),
                12_i128.to_be_bytes().as_slice(),
                id(1).as_slice(),
                100_i128.to_be_bytes().as_slice(),
            ),
        )
        .expect("insert valid property value");
    assert!(connection
        .execute(
            "INSERT INTO ingredient_catalogue_items (id, canonical_name) VALUES (?1, 'zero basis food')",
            [id(6).as_slice()],
        )
        .is_ok());
    assert!(connection
        .execute(
            "INSERT INTO ingredient_property_values \
             (catalogue_item_id, property_id, value_state, value_coefficient, value_scale, unit_id, basis_coefficient, basis_scale, basis_unit_id) \
             VALUES (?1, ?2, 'exact', ?3, 0, ?4, zeroblob(16), 0, ?4)",
            (id(6).as_slice(), id(2).as_slice(), 1_i128.to_be_bytes().as_slice(), id(1).as_slice()),
        )
        .is_err(), "measurement basis must be positive and non-zero");
    assert!(
        connection
            .execute(
                "UPDATE ingredient_properties SET dimension = 'volume' WHERE id = ?1",
                [id(2).as_slice()]
            )
            .is_err(),
        "a referenced property's measurement semantics must remain stable"
    );

    connection
        .execute(
            "INSERT INTO yield_types (id, name, requires_unit) VALUES (?1, 'yield', 0)",
            [id(4).as_slice()],
        )
        .expect("insert unit-optional yield type");
    connection
        .execute(
            "INSERT INTO recipes (id, title, yield_type_id) VALUES (?1, 'unitless yield', ?2)",
            (id(5).as_slice(), id(4).as_slice()),
        )
        .expect("insert recipe with unitless yield");
    assert!(
        connection
            .execute(
                "UPDATE yield_types SET requires_unit = 1 WHERE id = ?1",
                [id(4).as_slice()]
            )
            .is_err(),
        "a yield policy must not invalidate existing recipes"
    );
}

#[test]
fn ordered_children_require_unique_positions_but_allow_gaps() {
    let (_directory, connection) = migrated_database("ordered-children");
    connection
        .execute(
            "INSERT INTO recipes (id, title) VALUES (?1, 'ordered recipe')",
            [id(201).as_slice()],
        )
        .expect("insert recipe");
    connection
        .execute(
            "INSERT INTO instruction_steps (id, recipe_id, position, instruction) \
             VALUES (?1, ?2, 0, 'first'), (?3, ?2, 7, 'later')",
            (id(202).as_slice(), id(201).as_slice(), id(203).as_slice()),
        )
        .expect("gaps in ordered positions are valid");
    assert!(
        connection
            .execute(
                "INSERT INTO instruction_steps (id, recipe_id, position, instruction) \
             VALUES (?1, ?2, 0, 'duplicate position')",
                (id(204).as_slice(), id(201).as_slice()),
            )
            .is_err(),
        "duplicate ordered positions must be rejected"
    );
}
