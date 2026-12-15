// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

//! B1 versioned active-profile generation API.
//!
//! The generation store is implemented alongside the backup format primitives
//! so pointer activation can reuse exactly the same manifest, integrity and
//! no-follow filesystem checks.

pub use crate::backup::{ActiveGeneration, ProfileGenerationStore};
