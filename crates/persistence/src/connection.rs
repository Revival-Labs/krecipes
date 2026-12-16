/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::Path;
use std::time::Duration;

use rusqlite::{functions::FunctionFlags, Connection};

use crate::PersistenceError;

/// Open a writable database and apply the mandatory per-connection policy.
///
/// The parent directory must already exist. WAL is required, so in-memory
/// databases fail closed. The caller must ensure the database path is on a
/// supported local filesystem; SQLite PRAGMAs cannot reliably identify a
/// network-mounted path.
pub fn open_database(path: impl AsRef<Path>) -> Result<Connection, PersistenceError> {
    let connection = Connection::open(path)?;
    configure_connection(&connection)?;
    configure_search_functions(&connection)?;
    Ok(connection)
}

/// Register deterministic Unicode lowercase support used by the short-query
/// fallback where the FTS5 trigram tokenizer cannot produce a three-code-point term.
pub(crate) fn configure_search_functions(connection: &Connection) -> Result<(), PersistenceError> {
    connection.create_scalar_function(
        "krecipes_lower",
        1,
        FunctionFlags::SQLITE_DETERMINISTIC,
        |context| {
            let value: String = context.get(0)?;
            Ok(value.to_lowercase())
        },
    )?;
    Ok(())
}

/// Verify the effective foreign-key, WAL and durability settings for a connection.
///
/// This check does not change settings; callers must use [`open_database`] or
/// explicitly configure the connection before relying on it.
pub fn verify_connection(connection: &Connection) -> Result<(), PersistenceError> {
    let foreign_keys: i64 = connection.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
    if foreign_keys != 1 {
        return Err(PersistenceError::ConnectionPolicy(
            "PRAGMA foreign_keys must be enabled on every connection",
        ));
    }

    let journal_mode: String = connection.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(PersistenceError::ConnectionPolicy(
            "writable databases must use WAL journal mode",
        ));
    }

    let synchronous: i64 = connection.query_row("PRAGMA synchronous", [], |row| row.get(0))?;
    if synchronous != 2 {
        return Err(PersistenceError::ConnectionPolicy(
            "writable connections must use synchronous=FULL",
        ));
    }
    Ok(())
}

fn configure_connection(connection: &Connection) -> Result<(), PersistenceError> {
    connection.busy_timeout(Duration::from_secs(5))?;

    // Foreign keys are connection-scoped and must be enabled before any
    // application statement or transaction is run on this connection.
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    let foreign_keys: i64 = connection.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
    if foreign_keys != 1 {
        return Err(PersistenceError::ConnectionPolicy(
            "SQLite did not enable foreign-key enforcement",
        ));
    }

    let journal_mode: String =
        connection.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(PersistenceError::ConnectionPolicy(
            "SQLite refused WAL journal mode",
        ));
    }

    connection.execute_batch("PRAGMA synchronous = FULL;")?;
    let synchronous: i64 = connection.query_row("PRAGMA synchronous", [], |row| row.get(0))?;
    if synchronous != 2 {
        return Err(PersistenceError::ConnectionPolicy(
            "SQLite refused synchronous=FULL",
        ));
    }
    verify_connection(connection)
}
