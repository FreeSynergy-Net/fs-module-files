//! A path inside the root, always with `/`.
//!
//! Pattern: Value object – the one way a place below the root is written, so no other code splices paths together.

use serde::{Deserialize, Serialize};

/// A relative path below the root. The empty path is the root itself.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RelPath(String);

impl RelPath {
    /// The root.
    #[must_use]
    pub fn root() -> Self {
        Self::default()
    }

    /// The path of `name` directly below this one.
    #[must_use]
    pub fn join(&self, name: &str) -> Self {
        if self.0.is_empty() {
            Self(name.to_owned())
        } else {
            Self(format!("{}/{name}", self.0))
        }
    }

    /// The folder this path lies in (the root for a top-level name or the root).
    #[must_use]
    pub fn parent(&self) -> Self {
        Self(
            self.0
                .rsplit_once('/')
                .map(|(p, _)| p.to_owned())
                .unwrap_or_default(),
        )
    }

    /// The last segment.
    #[must_use]
    pub fn name(&self) -> &str {
        self.0.rsplit_once('/').map_or(self.0.as_str(), |(_, n)| n)
    }

    /// The path as it is handed to the confined directory (`.` for the root).
    #[must_use]
    pub fn on_disk(&self) -> &str {
        if self.0.is_empty() { "." } else { &self.0 }
    }

    /// Whether this is `base` itself or lies below it.
    #[must_use]
    pub fn is_within(&self, base: &Self) -> bool {
        base.0.is_empty()
            || self.0 == base.0
            || self
                .0
                .strip_prefix(&base.0)
                .is_some_and(|rest| rest.starts_with('/'))
    }

    /// This path with the prefix `from` replaced by `to` (unchanged when it does not lie below `from`).
    #[must_use]
    pub fn rebased(&self, from: &Self, to: &Self) -> Self {
        if !self.is_within(from) {
            return self.clone();
        }
        let rest = self.0.get(from.0.len()..).unwrap_or_default();
        Self(format!("{}{rest}", to.0))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
