// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{Connection, TransactionBehavior};

use krecipes_application::repositories::RepositoryError;
use krecipes_application::unit_of_work::{RepositorySession, UnitOfWork};

use crate::repositories::SqliteRepositorySession;
use crate::connection::configure_search_functions;

/// A SQLite-backed Unit of Work. One connection is serialized behind a mutex;
/// each callback receives repositories borrowing the same SQLite transaction.
pub struct SqliteUnitOfWorkFactory {
    connection: Mutex<Connection>,
    backup_barrier: BackupBarrier,
}

impl SqliteUnitOfWorkFactory {
    /// Open a writable local SQLite database and apply its embedded migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, PersistenceError> {
        Self::open_with_barrier(path, BackupBarrier::new())
    }

    /// Open a writable database coordinated with the supplied profile barrier.
    pub fn open_with_barrier(
        path: impl AsRef<Path>,
        backup_barrier: BackupBarrier,
    ) -> Result<Self, PersistenceError> {
        let connection = open_database(path)?;
        Self::from_connection_with_barrier(connection, backup_barrier)
    }

    /// Adopt an already configured connection after verifying/upgrading its schema.
    /// The connection must satisfy the KRE-040 foreign-key, WAL and FULL-sync policy.
    pub fn from_connection(connection: Connection) -> Result<Self, PersistenceError> {
        Self::from_connection_with_barrier(connection, BackupBarrier::new())
    }

    /// Adopt a configured connection and share the barrier with attachment and
    /// backup services for the same profile.
    pub fn from_connection_with_barrier(
        mut connection: Connection,
        backup_barrier: BackupBarrier,
    ) -> Result<Self, PersistenceError> {
        configure_search_functions(&connection)?;
        migrate_to_latest(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
            backup_barrier,
        })
    }

    /// Clone the profile barrier into the attachment store and backup manager.
    pub fn backup_barrier(&self) -> BackupBarrier {
        self.backup_barrier.clone()
    }

    /// Close the current profile connection and reopen the database selected by
    /// a newly published active-generation pointer. Call this after a successful
    /// restore/rollback and before accepting another application write.
    pub fn reopen_database(&self, path: impl AsRef<Path>) -> Result<(), PersistenceError> {
        let _exclusive = self.backup_barrier.write_guard()?;
        self.reopen_database_unlocked(path)
    }

    /// Lock the SQLite connection while the caller already holds the exclusive
    /// profile barrier. This is the only supported way for backup/recovery code
    /// to snapshot the unit-of-work database without racing a transaction.
    pub(crate) fn connection_guard_unlocked(
        &self,
    ) -> Result<MutexGuard<'_, Connection>, PersistenceError> {
        self.connection
            .lock()
            .map_err(|_| PersistenceError::ConnectionPolicy("SQLite connection lock was poisoned"))
    }

    pub(crate) fn reopen_database_unlocked(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<(), PersistenceError> {
        let mut replacement = open_database(path)?;
        migrate_to_latest(&mut replacement)?;
        let mut current = self.connection.lock().map_err(|_| {
            PersistenceError::ConnectionPolicy("SQLite connection lock was poisoned")
        })?;
        *current = replacement;
        Ok(())
    }
}

impl UnitOfWork for SqliteUnitOfWorkFactory {
    fn transaction<T, F>(&self, operation: F) -> Result<T, RepositoryError>
    where
        F: FnOnce(&mut dyn RepositorySession) -> Result<T, RepositoryError>,
    {
        // A shared guard permits concurrent local readers/writers while an
        // exclusive backup guard waits for all in-process mutations to finish.
        let _mutation = self.backup_barrier.read_guard().map_err(storage)?;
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
