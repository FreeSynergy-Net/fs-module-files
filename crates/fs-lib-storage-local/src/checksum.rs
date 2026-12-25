//! The sha256 reference of a file, kept while the file does not change.
//!
//! Pattern: Cache (keyed by size and modification time) – a listing hashes a file once, not on every call.

use fs_kernel_types::{BasicValue, FileRef, MediaType, Reference};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Read;

/// The `FileRef` of bytes whose sha256 is `sha`.
#[must_use]
pub fn file_ref(sha: [u8; 32], media: &str) -> Option<FileRef> {
    let hex = sha.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    });
    Some(FileRef {
        iri: Reference::parse(&format!("urn:sha256:{hex}")).ok()?,
        sha256: sha,
        media_type: MediaType(media.to_owned()),
    })
}

/// The sha256 of everything `r` yields.
///
/// # Errors
/// What reading says.
pub fn digest(r: &mut impl Read) -> std::io::Result<[u8; 32]> {
    let mut h = Sha256::new();
    let mut buf = vec![0_u8; 64 * 1024].into_boxed_slice();
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 {
            return Ok(h.finalize().into());
        }
        h.update(&buf[..n]);
    }
}

/// What a file looked like when it was hashed.
type Stamp = (u64, Option<i64>);

/// Checksums by id.
#[derive(Debug, Default)]
pub struct Checksums {
    known: HashMap<String, (Stamp, [u8; 32])>,
}

impl Checksums {
    /// The sha256 for `id` when the file still looks as it did.
    #[must_use]
    pub fn get(&self, id: &str, stamp: Stamp) -> Option<[u8; 32]> {
        self.known
            .get(id)
            .filter(|(s, _)| *s == stamp)
            .map(|(_, sha)| *sha)
    }

    /// Remember it.
    pub fn put(&mut self, id: &str, stamp: Stamp, sha: [u8; 32]) {
        self.known.insert(id.to_owned(), (stamp, sha));
    }
}
