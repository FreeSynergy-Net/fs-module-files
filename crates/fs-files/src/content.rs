//! The TEXT of one file: read it whole, replace it only if the revision is the one that was read.
//!
//! Pattern: Facade method over the provider (`stat`, `open`, `replace`) – the caller says "this text, this revision"; the storage decides
//! per asker. Three refusals belong to THIS module and nothing else: a file above the cap (`too-large` 413, never cut), a file that is
//! not text (`not-text` 415: bytes that are no UTF-8, or a NUL byte), and a set without the revision that was read (`revision-needed`
//! 428). A moved file is the provider's `RevisionConflict` and comes back as `conflict` 409 with the current revision named.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_storage::{Ctl, Entry, EntryId, Error, Kind, MemSource, Revision};
use sha2::{Digest as _, Sha256};

use crate::errors::{refusal_of, refuse};
use crate::tree::Files;

/// One file as text, with the revision it was read at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextContent {
    /// The entry.
    pub entry: Entry,
    /// The whole text.
    pub text: String,
    /// The revision to name when this text is replaced.
    pub revision: Revision,
    /// The sha256 (lower case hex) of the bytes that were read: the second half of what a replace names, so a change from outside
    /// (cargo fmt, git) that kept the provider's revision is still refused.
    pub digest: String,
}

/// The sha256 of `bytes` as lower case hex.
#[must_use]
pub fn digest_of(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// Whether `bytes` is text this module takes: UTF-8 and no NUL byte.
fn as_text(bytes: Vec<u8>) -> Result<String, Refusal> {
    if bytes.contains(&0) {
        return Err(refuse("not-text", 415, "the file holds a NUL byte"));
    }
    String::from_utf8(bytes).map_err(|_| refuse("not-text", 415, "the file is not UTF-8 text"))
}

impl Files<'_> {
    /// The text of the file `id`, at most `cap` bytes.
    ///
    /// # Errors
    /// `too-large`, `not-text`, `unavailable` where the provider names no revision, or what the provider refuses.
    pub async fn read_text(&self, id: &EntryId, cap: u64) -> Result<TextContent, Refusal> {
        let entry = self.provider.stat(id).await.map_err(|e| refusal_of(&e))?;
        if entry.kind != Kind::File {
            return Err(refuse("not-text", 415, "that entry is not a file"));
        }
        if entry.size.is_some_and(|size| size > cap) {
            return Err(refuse(
                "too-large",
                413,
                format!("the file is above {cap} bytes"),
            ));
        }
        let blob = self
            .provider
            .open(id, &Ctl::none())
            .await
            .map_err(|e| refusal_of(&e))?;
        let opened = blob.entry().clone();
        let revision = opened
            .etag
            .clone()
            .or_else(|| entry.etag.clone())
            .ok_or_else(|| {
                refuse(
                    "unavailable",
                    503,
                    "the storage names no revision of this file",
                )
            })?;
        let mut bytes = Vec::new();
        let mut offset = 0_u64;
        loop {
            // one more byte than the cap tells a file that grew since the stat
            let want = (cap + 1).saturating_sub(offset);
            if want == 0 {
                break;
            }
            let chunk = blob.read(offset, want).await.map_err(|e| refusal_of(&e))?;
            if chunk.is_empty() {
                break;
            }
            offset += chunk.len() as u64;
            bytes.extend_from_slice(&chunk);
        }
        if bytes.len() as u64 > cap {
            return Err(refuse(
                "too-large",
                413,
                format!("the file is above {cap} bytes"),
            ));
        }
        let digest = digest_of(&bytes);
        let text = as_text(bytes)?;
        Ok(TextContent {
            entry: opened,
            text,
            revision,
            digest,
        })
    }

    /// Replace the text of the file `id` by `text`, only if its revision is still `expect` AND its bytes still have the sha256 `digest` the
    /// caller read (the file is read once more for that; a difference is `conflict`, nothing is written).
    ///
    /// # Errors
    /// `too-large` (the new text is above `cap`), `not-text` (a NUL byte), `conflict` (the revision moved on), or what the provider refuses.
    pub async fn write_text(
        &self,
        id: &EntryId,
        expect: &Revision,
        digest: &str,
        text: &str,
        cap: u64,
    ) -> Result<Entry, Refusal> {
        if text.len() as u64 > cap {
            return Err(refuse(
                "too-large",
                413,
                format!("the text is above {cap} bytes"),
            ));
        }
        if text.contains('\0') {
            return Err(refuse("not-text", 415, "the text holds a NUL byte"));
        }
        let now = self.read_text(id, cap).await?;
        if now.digest != digest || &now.revision != expect {
            return Err(refuse(
                "conflict",
                409,
                "the file changed since it was read (its bytes or its revision are not the ones read)",
            ));
        }
        let mut src = MemSource::from(text.as_bytes().to_vec());
        self.provider
            .replace(id, expect, &mut src, &Ctl::none())
            .await
            .map_err(|e| match e {
                Error::RevisionConflict { current } => refuse(
                    "conflict",
                    409,
                    format!("the file changed since it was read (now at revision {current})"),
                ),
                other => refusal_of(&other),
            })
    }
}
