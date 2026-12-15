// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

/// Application-facing facts about a completed backup generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupSummary {
    pub generation_id: String,
    pub format_version: u32,
    pub schema_version: u32,
    pub created_at_unix_seconds: u64,
    pub attachment_count: usize,
    pub total_bytes: u64,
    pub location: PathBuf,
}

/// Read-only result of validating a backup before restore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePreview {
    pub generation_id: String,
    pub format_version: u32,
    pub schema_version: u32,
    pub created_at_unix_seconds: u64,
    pub attachment_count: usize,
    pub total_bytes: u64,
}

/// Active profile generation after activation or rollback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveGeneration {
    pub sequence: u64,
    pub generation_id: String,
    pub location: PathBuf,
}

/// Port implemented by the persistence adapter for local backup/recovery.
///
/// The application layer deliberately accepts paths rather than SQLite handles;
/// SQL and filesystem mechanics remain behind the persistence boundary.
pub trait BackupPort {
    type Error;

    fn create_backup(&mut self, destination_parent: &Path) -> Result<BackupSummary, Self::Error>;
    fn preview_restore(&self, backup: &Path) -> Result<RestorePreview, Self::Error>;
    fn restore_to_copy(
        &mut self,
        backup: &Path,
        destination_parent: &Path,
    ) -> Result<BackupSummary, Self::Error>;
    fn activate_restore(&mut self, backup: &Path) -> Result<ActiveGeneration, Self::Error>;
    fn rollback(&mut self) -> Result<ActiveGeneration, Self::Error>;
}

/// Thin application use cases. They contain no storage policy and cannot bypass
/// the persistence adapter's backup barrier or validation.
pub struct BackupUseCases<P> {
    port: P,
}

impl<P> BackupUseCases<P> {
    pub fn new(port: P) -> Self {
        Self { port }
    }

    pub fn into_port(self) -> P {
        self.port
    }

    pub fn port(&self) -> &P {
        &self.port
    }

    pub fn port_mut(&mut self) -> &mut P {
        &mut self.port
    }
}

impl<P: BackupPort> BackupUseCases<P> {
    pub fn create_backup(&mut self, destination_parent: &Path) -> Result<BackupSummary, P::Error> {
        self.port.create_backup(destination_parent)
    }

    pub fn preview_restore(&self, backup: &Path) -> Result<RestorePreview, P::Error> {
        self.port.preview_restore(backup)
    }

    pub fn restore_to_copy(
        &mut self,
        backup: &Path,
        destination_parent: &Path,
    ) -> Result<BackupSummary, P::Error> {
        self.port.restore_to_copy(backup, destination_parent)
    }

    pub fn activate_restore(&mut self, backup: &Path) -> Result<ActiveGeneration, P::Error> {
        self.port.activate_restore(backup)
    }

    pub fn rollback(&mut self) -> Result<ActiveGeneration, P::Error> {
        self.port.rollback()
    }
}
