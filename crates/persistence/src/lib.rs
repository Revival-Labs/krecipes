// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

/// Local SQLite persistence primitives for KRecipes Modern.
///
/// This crate deliberately does not expose recipe-domain entities or legacy
/// schema adapters. It owns connection configuration, schema migration,
/// exact-value storage codecs, ID allocation and immutable attachment files.
mod attachments;
mod backup;
mod backup_barrier;
mod connection;
pub mod generation;
mod migration;
mod repositories;
pub mod restore;
mod schema;
mod unit_of_work;

pub use attachments::{AttachmentDescriptor, AttachmentStore, MAX_ATTACHMENT_BYTES};
pub use backup::{
    ActiveGeneration, BackupAttachmentRecord, BackupError, BackupFileRecord, BackupManager,
    BackupManifest, BackupSummary, ProfileGenerationStore, RestorePreview, SqliteBackupPort,
    ACTIVE_POINTER_FORMAT_VERSION, BACKUP_FORMAT_VERSION,
};
pub use backup_barrier::BackupBarrier;
pub use connection::{open_database, verify_connection};
pub use migration::{
    embedded_migrations, migrate_to_latest, run_migrations, Migration, MigrationError,
};
pub use schema::SCHEMA_VERSION;
pub use unit_of_work::SqliteUnitOfWorkFactory;

use std::cmp::Ordering;
use std::fmt;
use std::num::NonZeroU64;

/// Errors surfaced by the persistence boundary.
#[derive(Debug)]
pub enum PersistenceError {
    /// SQLite rejected an operation.
    Sqlite(rusqlite::Error),
    /// A filesystem operation failed.
    Io(std::io::Error),
    /// Persisted or supplied values violate the storage contract.
    InvalidValue(&'static str),
    /// A configured connection does not satisfy the required PRAGMA policy.
    ConnectionPolicy(&'static str),
    /// Stored data or a content-addressed file failed integrity validation.
    Integrity(String),
    /// A schema migration failed preflight or execution.
    Migration(MigrationError),
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite error: {error}"),
            Self::Io(error) => write!(f, "filesystem error: {error}"),
            Self::InvalidValue(message) => write!(f, "invalid persistence value: {message}"),
            Self::ConnectionPolicy(message) => write!(f, "SQLite connection policy: {message}"),
            Self::Integrity(message) => write!(f, "persistence integrity error: {message}"),
            Self::Migration(error) => write!(f, "migration error: {error}"),
        }
    }
}

impl std::error::Error for PersistenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::Migration(error) => Some(error),
            Self::InvalidValue(_) | Self::ConnectionPolicy(_) | Self::Integrity(_) => None,
        }
    }
}

impl From<rusqlite::Error> for PersistenceError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<std::io::Error> for PersistenceError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<MigrationError> for PersistenceError {
    fn from(value: MigrationError) -> Self {
        Self::Migration(value)
    }
}

/// Exact decimal storage value matching ADR-0006.
///
/// The original scale is retained. Arithmetic and rounding are intentionally
/// outside this persistence codec.
#[derive(Debug, Clone, Copy)]
pub struct DecimalValue {
    coefficient: i128,
    scale: u8,
}

impl PartialEq for DecimalValue {
    fn eq(&self, other: &Self) -> bool {
        compare_decimal(*self, *other) == Ordering::Equal
    }
}

impl Eq for DecimalValue {}

impl PartialOrd for DecimalValue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DecimalValue {
    fn cmp(&self, other: &Self) -> Ordering {
        compare_decimal(*self, *other)
    }
}

impl DecimalValue {
    /// Construct a decimal only when the approved scale range is respected.
    pub fn new(coefficient: i128, scale: u8) -> Result<Self, PersistenceError> {
        if scale > 18 {
            return Err(PersistenceError::InvalidValue(
                "decimal scale must be within 0..=18",
            ));
        }
        Ok(Self { coefficient, scale })
    }

    /// Return the exact signed coefficient.
    pub const fn coefficient(self) -> i128 {
        self.coefficient
    }

    /// Return the retained decimal scale.
    pub const fn scale(self) -> u8 {
        self.scale
    }

    /// Encode the decimal coefficient as a 16-byte big-endian two's-complement BLOB.
    pub const fn coefficient_blob(self) -> [u8; 16] {
        self.coefficient.to_be_bytes()
    }

    /// Compare numeric values exactly, independent of their retained scales.
    pub fn cmp_numeric(self, other: Self) -> Ordering {
        compare_decimal(self, other)
    }
}

/// Validate a non-negative inclusive range without floating-point arithmetic.
pub fn validate_decimal_range(
    lower: DecimalValue,
    upper: DecimalValue,
) -> Result<(), PersistenceError> {
    if lower.coefficient < 0 || upper.coefficient < 0 {
        return Err(PersistenceError::InvalidValue(
            "recipe quantity range endpoints must be non-negative",
        ));
    }
    if lower.cmp_numeric(upper) == Ordering::Greater {
        return Err(PersistenceError::InvalidValue(
            "quantity range lower bound must not exceed its upper bound",
        ));
    }
    Ok(())
}

fn compare_decimal(left: DecimalValue, right: DecimalValue) -> Ordering {
    if left.coefficient == 0 {
        return match right.coefficient.cmp(&0) {
            Ordering::Less => Ordering::Greater,
            Ordering::Equal => Ordering::Equal,
            Ordering::Greater => Ordering::Less,
        };
    }
    if right.coefficient == 0 {
        return if left.coefficient < 0 {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    let left_negative = left.coefficient < 0;
    let right_negative = right.coefficient < 0;
    match (left_negative, right_negative) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        _ => {
            let left_digits = left.coefficient.unsigned_abs().to_string();
            let right_digits = right.coefficient.unsigned_abs().to_string();
            let left_integer_digits = left_digits.len() as i16 - i16::from(left.scale);
            let right_integer_digits = right_digits.len() as i16 - i16::from(right.scale);
            let magnitude = left_integer_digits
                .cmp(&right_integer_digits)
                .then_with(|| {
                    let width = left_digits.len().max(right_digits.len());
                    let left_aligned = format!("{left_digits:0<width$}");
                    let right_aligned = format!("{right_digits:0<width$}");
                    left_aligned.cmp(&right_aligned)
                });
            if left_negative {
                magnitude.reverse()
            } else {
                magnitude
            }
        }
    }
}

/// Encode a non-zero unsigned domain ID without narrowing its `u64` range.
pub const fn encode_id(id: NonZeroU64) -> [u8; 8] {
    id.get().to_be_bytes()
}

/// Decode exactly eight bytes and reject the reserved zero value.
pub fn decode_id(bytes: &[u8]) -> Result<NonZeroU64, PersistenceError> {
    let encoded: [u8; 8] = bytes
        .try_into()
        .map_err(|_| PersistenceError::InvalidValue("an ID BLOB must contain exactly 8 bytes"))?;
    NonZeroU64::new(u64::from_be_bytes(encoded)).ok_or(PersistenceError::InvalidValue(
        "zero is not a valid domain ID",
    ))
}

/// Encode every `i128` value as a 16-byte big-endian two's-complement BLOB.
pub const fn encode_i128(value: i128) -> [u8; 16] {
    value.to_be_bytes()
}

/// Decode a 16-byte big-endian two's-complement integer BLOB.
pub fn decode_i128(bytes: &[u8]) -> Result<i128, PersistenceError> {
    let encoded: [u8; 16] = bytes.try_into().map_err(|_| {
        PersistenceError::InvalidValue("an i128 coefficient BLOB must contain exactly 16 bytes")
    })?;
    Ok(i128::from_be_bytes(encoded))
}

/// Decode the coefficient and scale columns of a stored decimal value.
pub fn decode_decimal(coefficient: &[u8], scale: i64) -> Result<DecimalValue, PersistenceError> {
    if !(0..=18).contains(&scale) {
        return Err(PersistenceError::InvalidValue(
            "stored decimal scale must be within 0..=18",
        ));
    }
    DecimalValue::new(decode_i128(coefficient)?, scale as u8)
}

/// Allocate the next stable, non-zero `u64` ID from a named sequence.
///
/// Allocation is serialized with `BEGIN IMMEDIATE`. The maximum `u64` value
/// can be issued once; the sequence then enters an explicit exhausted state.
pub fn allocate_id(
    connection: &mut rusqlite::Connection,
    sequence_name: &str,
) -> Result<NonZeroU64, PersistenceError> {
    use rusqlite::{params, OptionalExtension, TransactionBehavior};

    if sequence_name.trim().is_empty() {
        return Err(PersistenceError::InvalidValue(
            "sequence name must not be empty",
        ));
    }
    verify_connection(connection)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let row: Option<(Vec<u8>, i64)> = transaction
        .query_row(
            "SELECT next_value, exhausted FROM id_sequences WHERE sequence_name = ?1",
            [sequence_name],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let (next_value, exhausted) = match row {
        Some(value) => value,
        None => {
            transaction.execute(
                "INSERT INTO id_sequences (sequence_name, next_value, exhausted) VALUES (?1, ?2, 0)",
                params![sequence_name, 1_u64.to_be_bytes().as_slice()],
            )?;
            (1_u64.to_be_bytes().to_vec(), 0)
        }
    };

    if exhausted != 0 {
        return Err(PersistenceError::InvalidValue("ID sequence is exhausted"));
    }
    let current = decode_id(&next_value)?;
    if current.get() == u64::MAX {
        transaction.execute(
            "UPDATE id_sequences SET exhausted = 1 WHERE sequence_name = ?1",
            [sequence_name],
        )?;
    } else {
        let following = (current.get() + 1).to_be_bytes();
        transaction.execute(
            "UPDATE id_sequences SET next_value = ?2 WHERE sequence_name = ?1",
            params![sequence_name, following.as_slice()],
        )?;
    }
    transaction.commit()?;
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_domain_id_and_decimal_values_round_trip() {
        let max_id = NonZeroU64::new(u64::MAX).expect("non-zero maximum");
        assert_eq!(
            decode_id(&encode_id(max_id)).expect("decode max ID"),
            max_id
        );
        assert!(decode_id(&[0; 8]).is_err());
        assert!(decode_id(&[1; 7]).is_err());

        for coefficient in [i128::MIN, -1, 0, 1, i128::MAX] {
            assert_eq!(
                decode_i128(&encode_i128(coefficient)).expect("decode i128"),
                coefficient
            );
        }
        for scale in [0, 18] {
            let value = DecimalValue::new(i128::MIN, scale).expect("valid scale");
            let decoded = decode_decimal(&value.coefficient_blob(), i64::from(scale))
                .expect("decode decimal");
            assert_eq!(decoded, value);
        }
        assert!(DecimalValue::new(1, 19).is_err());
        assert!(decode_decimal(&[0; 15], 0).is_err());
        assert!(decode_decimal(&[0; 16], 19).is_err());
    }

    #[test]
    fn decimal_numeric_comparison_preserves_scale_but_compares_by_value() {
        let one_point_five = DecimalValue::new(15, 1).expect("decimal");
        let one_point_fifty = DecimalValue::new(150, 2).expect("decimal");
        let one_point_six = DecimalValue::new(16, 1).expect("decimal");
        let negative_one_point_five = DecimalValue::new(-15, 1).expect("decimal");
        let negative_one_point_fifty = DecimalValue::new(-150, 2).expect("decimal");
        let negative_one_point_four_nine = DecimalValue::new(-149, 2).expect("decimal");
        let zero = DecimalValue::new(0, 18).expect("decimal zero");
        let tiny_positive = DecimalValue::new(1, 18).expect("tiny positive decimal");
        let tiny_negative = DecimalValue::new(-1, 18).expect("tiny negative decimal");
        assert_eq!(one_point_five.cmp_numeric(one_point_fifty), Ordering::Equal);
        assert_eq!(one_point_five, one_point_fifty);
        assert_eq!(one_point_fifty.cmp_numeric(one_point_six), Ordering::Less);
        assert_eq!(negative_one_point_five, negative_one_point_fifty);
        assert!(negative_one_point_five < negative_one_point_four_nine);
        assert!(tiny_negative < zero);
        assert!(zero < tiny_positive);
        assert_eq!(
            DecimalValue::new(i128::MIN, 0)
                .expect("minimum")
                .coefficient(),
            i128::MIN
        );
        assert_eq!(
            DecimalValue::new(0, 0).unwrap(),
            DecimalValue::new(0, 18).unwrap()
        );
        assert!(DecimalValue::new(-1, 0).unwrap() < DecimalValue::new(0, 18).unwrap());
        assert!(validate_decimal_range(one_point_five, one_point_six).is_ok());
        assert!(validate_decimal_range(one_point_six, one_point_five).is_err());
        assert!(validate_decimal_range(DecimalValue::new(-1, 0).unwrap(), one_point_six).is_err());
    }
}
