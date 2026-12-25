//! The log of changes made through this provider.
//!
//! Pattern: Event log (append only) – `changes(since)` answers the part of the log after a token.

use fs_kernel_storage::{Change, ChangeKind, ChangeSet, EntryId, Error, Result, Token};
use std::time::{SystemTime, UNIX_EPOCH};

/// Changes since this provider was opened. A token carries the start time, so a token of an earlier run is `Changed`
/// (the caller then reads the tree anew).
#[derive(Debug)]
pub struct ChangeLog {
    epoch: u128,
    changes: Vec<Change>,
}

impl Default for ChangeLog {
    fn default() -> Self {
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        Self {
            epoch,
            changes: Vec::new(),
        }
    }
}

impl ChangeLog {
    /// Note one change.
    pub fn note(&mut self, id: &EntryId, kind: ChangeKind) {
        self.changes.push(Change {
            id: id.clone(),
            kind,
        });
    }

    fn token(&self) -> Token {
        Token(format!("{}:{}", self.epoch, self.changes.len()))
    }

    /// Everything after `since`; `None` is "from now".
    ///
    /// # Errors
    /// `Changed` for a token that is not of this run or lies behind the log.
    pub fn since(&self, since: Option<&Token>) -> Result<ChangeSet> {
        let from = match since {
            None => self.changes.len(),
            Some(t) => {
                let (epoch, n) = t.0.split_once(':').ok_or(Error::Changed)?;
                let n: usize = n.parse().map_err(|_| Error::Changed)?;
                if epoch != self.epoch.to_string() || n > self.changes.len() {
                    return Err(Error::Changed);
                }
                n
            }
        };
        Ok(ChangeSet {
            changes: self.changes.get(from..).unwrap_or_default().to_vec(),
            token: self.token(),
        })
    }
}
