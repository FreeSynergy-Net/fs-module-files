//! What the index knows about one id.
//!
//! Pattern: Value object – the data kept beside a real file, which the disk itself cannot hold.

use crate::relpath::RelPath;
use serde::{Deserialize, Serialize};

/// Where an entry was before it went into the trash (only on the top entry of a trashed tree).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrashInfo {
    /// Its real name.
    pub name: String,
    /// Its path before the trash.
    pub from: RelPath,
}

/// One indexed entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// Where the entry really is now (inside the hidden folder while it is trashed).
    pub path: RelPath,
    /// Set on the top entry of a trashed tree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trash: Option<TrashInfo>,
    /// What made it (AS2 `generator`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator: Option<String>,
}

impl Record {
    /// A fresh record for a live entry.
    #[must_use]
    pub fn at(path: RelPath) -> Self {
        Self {
            path,
            trash: None,
            generator: None,
        }
    }
}
