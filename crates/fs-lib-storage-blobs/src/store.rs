//! The write path: stream into staging, hash while writing, count against the limits, fsync, rename atomically.
//!
//! Pattern: Template Method (the steps are fixed: stage, hash, verify, publish; a failure at any step removes the staging file).

use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use cap_std::fs::Dir;
use fs_kernel_storage::{BlobOpts, ByteSource, Ctl, Error, PersonRef, Result, StorageFacts};
use sha2::{Digest as _, Sha256};

use crate::layout::{Digest, STAGING};

const CHUNK: usize = 64 * 1024;
static COUNTER: AtomicU64 = AtomicU64::new(0);

fn io(e: &std::io::Error) -> Error {
    Error::BackendFailed(format!("disk: {}", e.kind()))
}

pub(crate) async fn store(
    dir: &Dir,
    owner: &PersonRef,
    ceiling: u64,
    src: &mut dyn ByteSource,
    opts: &BlobOpts,
    ctl: &Ctl,
) -> Result<StorageFacts> {
    let max = opts.max_bytes.get().min(ceiling);
    if opts.declared.is_some_and(|d| d.get() > max) {
        return Err(Error::TooLarge);
    }
    let name = format!(
        "{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let staged = format!("{STAGING}/{name}");
    let made = stage(dir, &staged, max, src, opts, ctl).await;
    let digest = match made {
        Ok(done) => done,
        Err(e) => {
            let _ = dir.remove_file(&staged);
            return Err(e);
        }
    };
    let publish = publish(dir, &staged, digest);
    if publish.is_err() {
        let _ = dir.remove_file(&staged);
    }
    publish?;
    crate::read::facts_of(dir, owner, digest)
}

async fn stage(
    dir: &Dir,
    staged: &str,
    max: u64,
    src: &mut dyn ByteSource,
    opts: &BlobOpts,
    ctl: &Ctl,
) -> Result<Digest> {
    let mut file = dir
        .open_with(
            staged,
            cap_std::fs::OpenOptions::new().write(true).create_new(true),
        )
        .map_err(|e| io(&e))?;
    let (mut hasher, mut size) = (Sha256::new(), 0_u64);
    let started = Instant::now();
    loop {
        if ctl.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if started.elapsed() > opts.total {
            return Err(Error::Timeout);
        }
        let chunk = src.next(CHUNK).await?;
        if chunk.is_empty() {
            break;
        }
        size += chunk.len() as u64;
        if size > max || opts.declared.is_some_and(|d| size > d.get()) {
            return Err(Error::TooLarge);
        }
        hasher.update(&chunk);
        file.write_all(&chunk).map_err(|e| io(&e))?;
    }
    file.sync_all().map_err(|e| io(&e))?;
    Ok(Digest::of(hasher.finalize().into()))
}

fn publish(dir: &Dir, staged: &str, digest: Digest) -> Result<()> {
    let hex = digest.hex();
    let parent = format!("{}/{}", crate::layout::BLOBS, &hex[..2]);
    dir.create_dir_all(&parent).map_err(|e| io(&e))?;
    let target = digest.path();
    if dir.exists(&target) {
        if crate::read::holds(dir, digest) {
            // the same bytes of the same owner: keep the first, drop the staged copy
            return dir.remove_file(staged).map_err(|e| io(&e));
        }
        // a damaged file under this name never stays: the verified staged copy replaces it (remove first: a Windows rename refuses to
        // replace)
        dir.remove_file(&target).map_err(|e| io(&e))?;
    }
    dir.rename(staged, dir, &target).map_err(|e| io(&e))?;
    // make the rename durable: sync the folder (best effort: a platform that cannot open a folder skips it)
    if let Ok(folder) = dir.open(&parent) {
        let _ = folder.sync_all();
    }
    Ok(())
}
