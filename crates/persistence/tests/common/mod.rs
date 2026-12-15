/// SPDX-FileCopyrightText: 2026 Revival Labs
/// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use krecipes_persistence::{migrate_to_latest, open_database};
use rusqlite::Connection;

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub struct TempDirectory {
    path: PathBuf,
}

impl TempDirectory {
    pub fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is after Unix epoch")
            .as_nanos();
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "krecipes-persistence-{label}-{}-{nonce}-{sequence}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create isolated test directory");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub fn database(label: &str) -> (TempDirectory, Connection) {
    let directory = TempDirectory::new(label);
    let connection = open_database(directory.path().join("test.sqlite"))
        .expect("open configured temporary SQLite database");
    (directory, connection)
}

#[allow(dead_code)]
pub fn migrated_database(label: &str) -> (TempDirectory, Connection) {
    let (directory, mut connection) = database(label);
    migrate_to_latest(&mut connection).expect("apply embedded schema");
    (directory, connection)
}

#[allow(dead_code)]
pub fn id(value: u64) -> [u8; 8] {
    value.to_be_bytes()
}
