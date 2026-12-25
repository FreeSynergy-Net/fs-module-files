//! The provider object: stub until the red rows of `tests/blob_rows.rs` are made green.
//!
//! Pattern: Strategy (a `StorageProvider` that answers only the by-reference words).

use std::path::Path;

use async_trait::async_trait;
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use fs_kernel_storage::provider::not_possible;
use fs_kernel_storage::{
    Blob, BlobOpts, ByteCount, ByteSource, Ctl, Entry, EntryId, Error, FileRef, PageReq, PersonRef,
    Result, Root, StorageCaps, StorageFacts, StorageProvider,
};
use fs_kernel_types::BasicValue as _;

use crate::layout::{BLOBS, Digest, OWNER, STAGING};
use crate::{read, store};

/// What a person may set about the store: the most one blob may have. DATA with a default; the provider keeps its own ceiling
/// ([`CEILING`]) above it that no caller raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobLimits {
    /// The most bytes one blob may have.
    pub max_bytes: ByteCount,
}

/// The ceiling no limit may pass (a floor of safety: stricter yes, weaker never).
pub const CEILING: u64 = 4 * 1024 * 1024 * 1024;

/// The blob store of ONE owner below ONE root.
#[derive(Debug)]
pub struct LocalBlobs {
    dir: Dir,
    owner: PersonRef,
    max_bytes: u64,
}

impl LocalBlobs {
    /// Opens (and makes, if missing) the store at `root` for `owner`; leftovers of a crashed write in `staging` are removed.
    ///
    /// # Errors
    /// What the disk refuses.
    pub fn open(root: &Path, owner: PersonRef, limits: BlobLimits) -> Result<Self> {
        let io = |e: std::io::Error| Error::BackendFailed(format!("disk: {}", e.kind()));
        std::fs::create_dir_all(root).map_err(io)?;
        let dir = Dir::open_ambient_dir(root, ambient_authority()).map_err(io)?;
        dir.create_dir_all(BLOBS).map_err(io)?;
        dir.create_dir_all(STAGING).map_err(io)?;
        claim(&dir, &owner)?;
        for left in dir.read_dir(STAGING).map_err(io)?.flatten() {
            let _ = dir.remove_file(format!("{STAGING}/{}", left.file_name().to_string_lossy()));
        }
        Ok(Self {
            dir,
            owner,
            max_bytes: limits.max_bytes.get().min(CEILING),
        })
    }
}

/// One root serves ONE owner (the contract: a multi-person root answers `Unsupported` to the by-reference words): the first open writes
/// the owner's id into the root, every later open by another owner is refused (Advisor1 M-a: no cross-owner dedupe, no shared root).
fn claim(dir: &Dir, owner: &PersonRef) -> Result<()> {
    let io = |e: std::io::Error| Error::BackendFailed(format!("disk: {}", e.kind()));
    let me = owner.id.canonical();
    match dir.read_to_string(OWNER) {
        Ok(had) if had == me => Ok(()),
        Ok(_) => Err(Error::Forbidden {
            capability: "storage.blobs.root-of-another-owner".to_owned(),
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => dir.write(OWNER, me).map_err(io),
        Err(e) => Err(io(e)),
    }
}

#[async_trait]
impl StorageProvider for LocalBlobs {
    fn capabilities(&self) -> StorageCaps {
        StorageCaps::none().with_range(true)
    }
    async fn roots(&self) -> Result<Vec<Root>> {
        not_possible("storage.roots")
    }
    async fn list(&self, _at: &EntryId, _page: PageReq) -> Result<fs_kernel_types::Page<Entry>> {
        not_possible("storage.list")
    }
    async fn stat(&self, _id: &EntryId) -> Result<Entry> {
        not_possible("storage.stat")
    }
    async fn open(&self, _id: &EntryId, _ctl: &Ctl) -> Result<Box<dyn Blob>> {
        not_possible("storage.open")
    }
    async fn stat_by_ref(&self, file: &FileRef) -> Result<StorageFacts> {
        read::facts_of(&self.dir, &self.owner, Digest::from_ref(file)?)
    }
    async fn open_by_ref(&self, file: &FileRef, _ctl: &Ctl) -> Result<Box<dyn Blob>> {
        Ok(Box::new(read::open(
            &self.dir,
            &self.owner,
            Digest::from_ref(file)?,
        )?))
    }
    async fn store_blob(
        &self,
        src: &mut dyn ByteSource,
        opts: &BlobOpts,
        ctl: &Ctl,
    ) -> Result<StorageFacts> {
        store::store(&self.dir, &self.owner, self.max_bytes, src, opts, ctl).await
    }
}
