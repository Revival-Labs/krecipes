/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
use std::collections::HashSet;
use std::fmt;

use rusqlite::{params, Connection, Transaction, TransactionBehavior};
use sha2::{Digest, Sha256};

use crate::{verify_connection, PersistenceError};

const LEDGER_TABLE_SQL: &str = r#"CREATE TABLE schema_migrations (
    migration_id TEXT NOT NULL PRIMARY KEY CHECK (length(trim(migration_id)) > 0),
    from_version INTEGER NOT NULL CHECK (from_version >= 0),
    to_version INTEGER NOT NULL UNIQUE CHECK (to_version = from_version + 1),
    checksum BLOB NOT NULL CHECK (typeof(checksum) = 'blob' AND length(checksum) = 32),
    schema_fingerprint BLOB NOT NULL
        CHECK (typeof(schema_fingerprint) = 'blob' AND length(schema_fingerprint) = 32),
    applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) WITHOUT ROWID"#;
const LEDGER_UPDATE_TRIGGER_SQL: &str = r#"CREATE TRIGGER schema_migrations_reject_update
BEFORE UPDATE ON schema_migrations
BEGIN
    SELECT RAISE(ABORT, 'schema migration ledger is immutable');
END"#;
const LEDGER_DELETE_TRIGGER_SQL: &str = r#"CREATE TRIGGER schema_migrations_reject_delete
BEFORE DELETE ON schema_migrations
BEGIN
    SELECT RAISE(ABORT, 'schema migration ledger is immutable');
END"#;
const LEDGER_DDL: &str = r#"
CREATE TABLE schema_migrations (
    migration_id TEXT NOT NULL PRIMARY KEY CHECK (length(trim(migration_id)) > 0),
    from_version INTEGER NOT NULL CHECK (from_version >= 0),
    to_version INTEGER NOT NULL UNIQUE CHECK (to_version = from_version + 1),
    checksum BLOB NOT NULL CHECK (typeof(checksum) = 'blob' AND length(checksum) = 32),
    schema_fingerprint BLOB NOT NULL
        CHECK (typeof(schema_fingerprint) = 'blob' AND length(schema_fingerprint) = 32),
    applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) WITHOUT ROWID;
CREATE TRIGGER schema_migrations_reject_update
BEFORE UPDATE ON schema_migrations
BEGIN
    SELECT RAISE(ABORT, 'schema migration ledger is immutable');
END;
CREATE TRIGGER schema_migrations_reject_delete
BEFORE DELETE ON schema_migrations
BEGIN
    SELECT RAISE(ABORT, 'schema migration ledger is immutable');
END;
"#;

/// One immutable, sequential schema migration.
#[derive(Debug, Clone, Copy)]
pub struct Migration<'a> {
    /// Stable migration identifier persisted in the ledger.
    pub id: &'a str,
    /// Schema version expected before this migration.
    pub from_version: u32,
    /// Schema version written atomically with the ledger entry.
    pub to_version: u32,
    /// Exact embedded SQL source whose bytes are checksummed.
    pub sql: &'a str,
}

/// Migration preflight, execution and integrity errors.
#[derive(Debug)]
pub enum MigrationError {
    /// SQLite rejected a query or transaction.
    Sqlite(rusqlite::Error),
    /// The embedded migration list is not a valid immutable sequence.
    InvalidMigrationChain(String),
    /// The database ledger or schema version is inconsistent or untrusted.
    CorruptDatabase(String),
    /// The database was created by a newer application version.
    NewerSchema { found: u32, supported: u32 },
    /// The stored source checksum differs from the embedded migration.
    ChecksumMismatch { migration_id: String },
    /// SQLite reported an integrity or foreign-key violation.
    IntegrityCheck(String),
}

impl fmt::Display for MigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite migration error: {error}"),
            Self::InvalidMigrationChain(message) => {
                write!(f, "invalid embedded migration chain: {message}")
            }
            Self::CorruptDatabase(message) => write!(f, "corrupt migration state: {message}"),
            Self::NewerSchema { found, supported } => write!(
                f,
                "database schema version {found} is newer than supported version {supported}"
            ),
            Self::ChecksumMismatch { migration_id } => {
                write!(f, "migration checksum mismatch for {migration_id}")
            }
            Self::IntegrityCheck(message) => {
                write!(f, "post-migration integrity check failed: {message}")
            }
        }
    }
}

impl std::error::Error for MigrationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for MigrationError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

const INITIAL_SCHEMA: &str = include_str!("../migrations/0001_initial_schema.sql");
const REPOSITORY_SCHEMA: &str =
    include_str!("../migrations/0002_repository_revisions_and_substitutions.sql");
const CATALOGUE_SCHEMA: &str = include_str!("../migrations/0003_catalogue_maintenance.sql");
const RECIPE_LIFECYCLE_SCHEMA: &str =
    include_str!("../migrations/0004_recipe_lifecycle_metadata.sql");
const RATING_WORKFLOW_SCHEMA: &str = include_str!("../migrations/0005_rating_workflow.sql");
const RECIPE_BROWSING_SCHEMA: &str = include_str!("../migrations/0006_recipe_browsing_search.sql");

const EMBEDDED_MIGRATIONS: &[Migration<'static>] = &[
    Migration {
        id: "0001_initial_schema",
        from_version: 0,
        to_version: 1,
        sql: INITIAL_SCHEMA,
    },
    Migration {
        id: "0002_repository_revisions_and_substitutions",
        from_version: 1,
        to_version: 2,
        sql: REPOSITORY_SCHEMA,
    },
    Migration {
        id: "0003_catalogue_maintenance",
        from_version: 2,
        to_version: 3,
        sql: CATALOGUE_SCHEMA,
    },
    Migration {
        id: "0004_recipe_lifecycle_metadata",
        from_version: 3,
        to_version: 4,
        sql: RECIPE_LIFECYCLE_SCHEMA,
    },
    Migration {
        id: "0005_rating_workflow",
        from_version: 4,
        to_version: 5,
        sql: RATING_WORKFLOW_SCHEMA,
    },
    Migration {
        id: "0006_recipe_browsing_search",
        from_version: 5,
        to_version: 6,
        sql: RECIPE_BROWSING_SCHEMA,
    },
];

/// Return the immutable migration chain embedded in this release.
pub fn embedded_migrations() -> &'static [Migration<'static>] {
    EMBEDDED_MIGRATIONS
}

/// Apply all embedded migrations to the latest supported schema version.
pub fn migrate_to_latest(connection: &mut Connection) -> Result<(), MigrationError> {
    run_migrations(connection, EMBEDDED_MIGRATIONS)
}

/// Validate the ledger and apply the remaining migrations transactionally.
///
/// This public slice-based entry point also allows integration tests to verify
/// multi-version chains and failure paths without shipping mutable migrations.
pub fn run_migrations(
    connection: &mut Connection,
    migrations: &[Migration<'_>],
) -> Result<(), MigrationError> {
    verify_connection(connection).map_err(|error| match error {
        PersistenceError::Sqlite(sqlite) => MigrationError::Sqlite(sqlite),
        other => MigrationError::CorruptDatabase(other.to_string()),
    })?;
    validate_migration_chain(migrations)?;
    let supported_version = u32::try_from(migrations.len()).map_err(|_| {
        MigrationError::InvalidMigrationChain("more migrations than u32 schema versions".into())
    })?;

    let user_version = read_user_version(connection)?;
    if user_version > supported_version {
        return Err(MigrationError::NewerSchema {
            found: user_version,
            supported: supported_version,
        });
    }

    ensure_ledger(connection, user_version)?;
    verify_ledger(connection, migrations, user_version)?;

    for migration in migrations.iter().skip(user_version as usize) {
        apply_one(connection, migration)?;
    }

    verify_ledger(connection, migrations, supported_version)?;
    verify_connection(connection).map_err(|error| {
        MigrationError::CorruptDatabase(format!(
            "connection policy changed during migration: {error}"
        ))
    })?;
    verify_database_integrity(connection)?;
    Ok(())
}

fn validate_migration_chain(migrations: &[Migration<'_>]) -> Result<(), MigrationError> {
    if migrations.is_empty() {
        return Err(MigrationError::InvalidMigrationChain(
            "at least one embedded migration is required".into(),
        ));
    }
    let mut ids = HashSet::with_capacity(migrations.len());
    for (index, migration) in migrations.iter().enumerate() {
        let expected_from = u32::try_from(index).map_err(|_| {
            MigrationError::InvalidMigrationChain("migration index exceeds u32".into())
        })?;
        let expected_to = expected_from.checked_add(1).ok_or_else(|| {
            MigrationError::InvalidMigrationChain("schema version overflow".into())
        })?;
        if migration.id.trim().is_empty() || !ids.insert(migration.id) {
            return Err(MigrationError::InvalidMigrationChain(
                "migration IDs must be non-empty and unique".into(),
            ));
        }
        if migration.from_version != expected_from || migration.to_version != expected_to {
            return Err(MigrationError::InvalidMigrationChain(format!(
                "migration {} must move {expected_from} -> {expected_to}, found {} -> {}",
                migration.id, migration.from_version, migration.to_version
            )));
        }
        if migration.sql.trim().is_empty() {
            return Err(MigrationError::InvalidMigrationChain(format!(
                "migration {} has an empty SQL source",
                migration.id
            )));
        }
    }
    Ok(())
}

fn read_user_version(connection: &Connection) -> Result<u32, MigrationError> {
    let raw: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    u32::try_from(raw).map_err(|_| {
        MigrationError::CorruptDatabase(format!("invalid PRAGMA user_version value {raw}"))
    })
}

fn ensure_ledger(connection: &mut Connection, user_version: u32) -> Result<(), MigrationError> {
    let ledger_exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'schema_migrations')",
        [],
        |row| row.get(0),
    )?;
    let user_object_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM sqlite_schema \
         WHERE name NOT LIKE 'sqlite_%' \
           AND name NOT IN ( \
             'schema_migrations', \
             'schema_migrations_reject_update', \
             'schema_migrations_reject_delete' \
           )",
        [],
        |row| row.get(0),
    )?;

    if ledger_exists {
        if user_version == 0 && user_object_count != 0 {
            return Err(MigrationError::CorruptDatabase(
                "an empty migration ledger accompanies untracked schema objects; refusing to infer a schema".into(),
            ));
        }
        verify_ledger_definitions(connection)?;
        return Ok(());
    }

    if user_version != 0 || user_object_count != 0 {
        return Err(MigrationError::CorruptDatabase(
            "database has schema objects but no migration ledger; refusing to infer a schema"
                .into(),
        ));
    }

    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute_batch(LEDGER_DDL)?;
    transaction.commit()?;
    Ok(())
}

fn normalize_sql(sql: &str) -> String {
    sql.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn verify_ledger_definitions(connection: &Connection) -> Result<(), MigrationError> {
    let table_sql: String = connection.query_row(
        "SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = 'schema_migrations'",
        [],
        |row| row.get(0),
    )?;
    if normalize_sql(&table_sql) != normalize_sql(LEDGER_TABLE_SQL) {
        return Err(MigrationError::CorruptDatabase(
            "migration ledger table definition does not match the supported immutable schema"
                .into(),
        ));
    }

    for (name, expected_sql) in [
        ("schema_migrations_reject_update", LEDGER_UPDATE_TRIGGER_SQL),
        ("schema_migrations_reject_delete", LEDGER_DELETE_TRIGGER_SQL),
    ] {
        let actual: String = connection.query_row(
            "SELECT sql FROM sqlite_schema WHERE type = 'trigger' AND name = ?1",
            [name],
            |row| row.get(0),
        )?;
        if normalize_sql(&actual) != normalize_sql(expected_sql) {
            return Err(MigrationError::CorruptDatabase(format!(
                "migration ledger trigger {name} has been changed"
            )));
        }
    }
    Ok(())
}

/// Hash the actual SQLite schema catalog, including tables, indexes and triggers.
/// Length-prefixing makes the byte stream unambiguous across adjacent fields.
fn schema_fingerprint(connection: &Connection) -> Result<[u8; 32], MigrationError> {
    let mut statement = connection.prepare(
        "SELECT type, name, tbl_name, COALESCE(sql, '') \
         FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' \
         ORDER BY type, name, tbl_name",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    let mut hasher = Sha256::new();
    for row in rows {
        let (kind, name, table_name, sql) = row?;
        for field in [kind, name, table_name, sql] {
            let bytes = field.as_bytes();
            let length = u64::try_from(bytes.len()).map_err(|_| {
                MigrationError::CorruptDatabase(
                    "schema catalog field is too large to fingerprint".into(),
                )
            })?;
            hasher.update(length.to_be_bytes());
            hasher.update(bytes);
        }
    }
    Ok(hasher.finalize().into())
}

#[derive(Debug)]
struct LedgerEntry {
    id: String,
    from_version: i64,
    to_version: i64,
    checksum: Vec<u8>,
    schema_fingerprint: Vec<u8>,
}

fn verify_ledger(
    connection: &Connection,
    migrations: &[Migration<'_>],
    user_version: u32,
) -> Result<(), MigrationError> {
    let mut statement = connection.prepare(
        "SELECT migration_id, from_version, to_version, checksum, schema_fingerprint \
         FROM schema_migrations ORDER BY to_version ASC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(LedgerEntry {
            id: row.get(0)?,
            from_version: row.get(1)?,
            to_version: row.get(2)?,
            checksum: row.get(3)?,
            schema_fingerprint: row.get(4)?,
        })
    })?;
    let mut entries = Vec::new();
    for row in rows {
        entries.push(row?);
    }

    if entries.len() != user_version as usize {
        return Err(MigrationError::CorruptDatabase(format!(
            "user_version is {user_version}, but the ledger contains {} rows",
            entries.len()
        )));
    }

    for (index, entry) in entries.iter().enumerate() {
        let migration = migrations.get(index).ok_or_else(|| {
            MigrationError::CorruptDatabase("ledger contains an unknown applied migration".into())
        })?;
        if entry.id != migration.id
            || entry.from_version != i64::from(migration.from_version)
            || entry.to_version != i64::from(migration.to_version)
        {
            return Err(MigrationError::CorruptDatabase(format!(
                "ledger sequence is not contiguous at applied version {}",
                index + 1
            )));
        }
        if entry.checksum.as_slice() != migration_checksum(migration).as_slice() {
            return Err(MigrationError::ChecksumMismatch {
                migration_id: migration.id.to_owned(),
            });
        }
    }

    if let Some(latest) = entries.last() {
        let current_fingerprint = schema_fingerprint(connection)?;
        if latest.schema_fingerprint.as_slice() != current_fingerprint.as_slice() {
            return Err(MigrationError::CorruptDatabase(
                "SQLite schema objects differ from the fingerprint recorded by the latest migration".into(),
            ));
        }
    }
    Ok(())
}

fn migration_checksum(migration: &Migration<'_>) -> [u8; 32] {
    Sha256::digest(migration.sql.as_bytes()).into()
}

fn apply_one(connection: &mut Connection, migration: &Migration<'_>) -> Result<(), MigrationError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute_batch(migration.sql)?;
    let checksum = migration_checksum(migration);
    let schema_fingerprint = schema_fingerprint(&transaction)?;
    transaction.execute(
        "INSERT INTO schema_migrations \
         (migration_id, from_version, to_version, checksum, schema_fingerprint) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            migration.id,
            i64::from(migration.from_version),
            i64::from(migration.to_version),
            checksum.as_slice(),
            schema_fingerprint.as_slice()
        ],
    )?;
    transaction.execute_batch(&format!("PRAGMA user_version = {};", migration.to_version))?;
    verify_transaction_integrity(&transaction)?;
    transaction.commit()?;
    Ok(())
}

fn verify_transaction_integrity(transaction: &Transaction<'_>) -> Result<(), MigrationError> {
    let result: String = transaction.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result != "ok" {
        return Err(MigrationError::IntegrityCheck(result));
    }
    let mut statement = transaction.prepare("PRAGMA foreign_key_check")?;
    let mut rows = statement.query([])?;
    if rows.next()?.is_some() {
        return Err(MigrationError::IntegrityCheck(
            "PRAGMA foreign_key_check reported one or more violations".into(),
        ));
    }
    Ok(())
}

fn verify_database_integrity(connection: &Connection) -> Result<(), MigrationError> {
    let result: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result != "ok" {
        return Err(MigrationError::IntegrityCheck(result));
    }
    let mut statement = connection.prepare("PRAGMA foreign_key_check")?;
    let mut rows = statement.query([])?;
    if rows.next()?.is_some() {
        return Err(MigrationError::IntegrityCheck(
            "PRAGMA foreign_key_check reported one or more violations".into(),
        ));
    }
    Ok(())
}
