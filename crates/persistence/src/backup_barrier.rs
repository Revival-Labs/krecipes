// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::PersistenceError;

/// Shared in-process barrier between ordinary local mutations and backup/restore.
///
/// Writers (unit-of-work transactions and attachment publication) take a shared
/// guard. A snapshot or active-generation transition takes the exclusive guard,
/// so the SQLite snapshot and attachment inventory describe one stable state.
#[derive(Debug, Clone, Default)]
pub struct BackupBarrier {
    inner: Arc<RwLock<()>>,
}

impl BackupBarrier {
    /// Create a new barrier. Clone this value into every writer and backup service
    /// that operates on the same profile.
    pub fn new() -> Self {
        Self::default()
    }

    /// Return whether two components coordinate through the same in-process lock.
    pub fn is_same_instance(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    pub(crate) fn read_guard(&self) -> Result<RwLockReadGuard<'_, ()>, PersistenceError> {
        self.inner
            .read()
            .map_err(|_| PersistenceError::ConnectionPolicy("backup barrier is poisoned"))
    }

    pub(crate) fn write_guard(&self) -> Result<RwLockWriteGuard<'_, ()>, PersistenceError> {
        self.inner
            .write()
            .map_err(|_| PersistenceError::ConnectionPolicy("backup barrier is poisoned"))
    }
}
