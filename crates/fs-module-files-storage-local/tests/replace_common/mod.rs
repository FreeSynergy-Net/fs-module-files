//! Helpers of the `replace` scenario tests (shared by the test files that include this module).
#![allow(dead_code)]

use fs_kernel_storage::{
    Ctl, Entry, EntryName, MemSource, OnConflict, Revision, StorageProvider, WriteOpts, sample,
};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

pub fn revision_of(bytes: &[u8]) -> Revision {
    let hex = Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        });
    Revision::new(&hex).expect("revision")
}

pub async fn file_with(p: &LocalFolder, name: &str, bytes: &[u8]) -> Entry {
    let root = p.roots().await.expect("roots")[0].id.clone();
    p.write(
        &root,
        &EntryName::new(name).expect("name"),
        &mut MemSource::from(bytes.to_vec()),
        WriteOpts {
            on_conflict: OnConflict::Fail,
            media_type: None,
            generator: None,
        },
        &Ctl::none(),
    )
    .await
    .expect("write")
}

pub fn open(dir: &std::path::Path) -> LocalFolder {
    LocalFolder::open(LocalConfig::new(dir, sample().anna)).expect("open")
}

pub fn on_disk(dir: &std::path::Path, name: &str) -> Vec<u8> {
    std::fs::read(dir.join(name)).expect("read")
}
