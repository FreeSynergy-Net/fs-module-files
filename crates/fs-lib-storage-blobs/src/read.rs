//! The read path: a blob is verified against its digest before any byte is handed out, then read by range.
//!
//! Pattern: Proxy (the opened blob is the file behind a digest check done once at open; a changed file is `BackendFailed`, never bytes).

use std::io::{Read as _, Seek as _, SeekFrom};
use std::sync::Mutex;

use async_trait::async_trait;
use cap_std::fs::{Dir, File};
use fs_kernel_storage::{
    Blob, ByteCount, Entry, EntryId, Error, Kind, MAX_READ, PersonRef, Result, StorageFacts,
};
use sha2::{Digest as _, Sha256};

use crate::layout::Digest;
use crate::sniff::{HEAD, sniff};

fn io(e: &std::io::Error) -> Error {
    Error::BackendFailed(format!("disk: {}", e.kind()))
}

/// The facts of the blob if it is there (size, the type and picture size sniffed from its first bytes); `NotFound` (never `Forbidden`)
/// when it is not.
pub(crate) fn facts_of(dir: &Dir, owner: &PersonRef, digest: Digest) -> Result<StorageFacts> {
    let mut file = dir.open(digest.path()).map_err(|_| digest.not_found())?;
    let size = file.metadata().map_err(|e| io(&e))?.len();
    let mut head = Vec::new();
    file.by_ref()
        .take(HEAD as u64)
        .read_to_end(&mut head)
        .map_err(|e| io(&e))?;
    let (media, image) = sniff(&head);
    let facts = StorageFacts::new(
        digest.file_ref(media.clone())?,
        ByteCount::new(size),
        media,
        owner.clone(),
    );
    Ok(image.map_or(facts.clone(), |i| facts.with_image(i)))
}

/// Whether the file under this digest really has these bytes (a full read; the dedupe step trusts nothing on disk).
pub(crate) fn holds(dir: &Dir, digest: Digest) -> bool {
    dir.open(digest.path())
        .is_ok_and(|mut f| hash_of(&mut f).is_ok_and(|(d, _)| d == digest))
}

fn hash_of(file: &mut File) -> std::io::Result<(Digest, u64)> {
    let mut hasher = Sha256::new();
    let (mut size, mut buf) = (0_u64, vec![0_u8; 64 * 1024]);
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok((Digest::of(hasher.finalize().into()), size));
        }
        size += n as u64;
        hasher.update(&buf[..n]);
    }
}

pub(crate) struct Opened {
    entry: Entry,
    file: Mutex<File>,
}

pub(crate) fn open(dir: &Dir, owner: &PersonRef, digest: Digest) -> Result<Opened> {
    let mut file = dir.open(digest.path()).map_err(|_| digest.not_found())?;
    let (got, size) = hash_of(&mut file).map_err(|e| io(&e))?;
    if got != digest {
        return Err(Error::BackendFailed(
            "the stored bytes differ from their reference".to_owned(),
        ));
    }
    let facts = facts_of(dir, owner, digest)?;
    let file_ref = facts.file_ref().clone();
    let entry = Entry {
        id: EntryId(digest.hex()),
        name: digest.hex(),
        kind: Kind::File,
        size: Some(size),
        modified: None,
        media_type: Some(file_ref.media_type.clone()),
        file_ref: Some(file_ref),
        owner: owner.clone(),
        etag: None,
        link_target: None,
        generator: None,
    };
    Ok(Opened {
        entry,
        file: Mutex::new(file),
    })
}

#[async_trait]
impl Blob for Opened {
    fn entry(&self) -> &Entry {
        &self.entry
    }

    async fn read(&self, offset: u64, length: u64) -> Result<Vec<u8>> {
        let want = length.min(MAX_READ);
        let mut file = self
            .file
            .lock()
            .map_err(|_| Error::BackendFailed("poisoned".to_owned()))?;
        file.seek(SeekFrom::Start(offset)).map_err(|e| io(&e))?;
        let mut out = Vec::new();
        file.by_ref()
            .take(want)
            .read_to_end(&mut out)
            .map_err(|e| io(&e))?;
        Ok(out)
    }
}
