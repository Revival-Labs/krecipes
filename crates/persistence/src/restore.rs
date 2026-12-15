// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only restore preview and safe restore-to-copy API.
//!
//! These types are backed by the common A1 verifier, which validates the exact
//! file inventory, checksums, SQLite integrity and referenced attachment set.

pub use crate::backup::{BackupManifest, BackupSummary, RestorePreview};
