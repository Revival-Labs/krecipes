// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, TransactionBehavior};

use krecipes_application::repositories::RepositoryError;
use krecipes_application::unit_of_work::{RepositorySession, UnitOfWork};

use crate::repositories::SqliteRepositorySession;
use crate::{migrate_to_latest, open_database, PersistenceError};

/// A SQLite-backed Unit of Work. One connection is serialized behind a mutex;
/// each callback receives repositories borrowing the same SQLite transaction.
pub struct SqliteUnitOfWorkFactory {
    connection: Mutex<Connection>,
}

impl SqliteUnitOfWorkFactory {
    /// Open a writable local SQLite database and apply its embedded migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, PersistenceError> {
        let connection = open_database(path)?;
        Self::from_connection(connection)
    }

    /// Adopt an already configured connection after verifying/upgrading its schema.
    /// The connection must satisfy the KRE-040 foreign-key, WAL and FULL-sync policy.
    pub fn from_connection(mut connection: Connection) -> Result<Self, PersistenceError> {
        migrate_to_latest(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }
}

impl UnitOfWork for SqliteUnitOfWorkFactory {
    fn transaction<T, F>(&self, operation: F) -> Result<T, RepositoryError>
    where
        F: FnOnce(&mut dyn RepositorySession) -> Result<T, RepositoryError>,
    {
        let mut connection = self.connection.lock().map_err(|error| {
            RepositoryError::Storage(format!("SQLite connection lock was poisoned: {error}"))
        })?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;

        let outcome = {
            let mut session = SqliteRepositorySession::new(&transaction);
            operation(&mut session)
        };

        match outcome {
            Ok(value) => {
                transaction.commit().map_err(storage)?;
                Ok(value)
            }
            Err(operation_error) => match transaction.rollback() {
                Ok(()) => Err(operation_error),
                Err(rollback_error) => Err(RepositoryError::Storage(format!(
                    "operation failed ({operation_error}); transaction rollback also failed ({rollback_error})"
                ))),
            },
        }
    }
}

fn storage(error: impl fmt::Display) -> RepositoryError {
    RepositoryError::Storage(error.to_string())
}
