//! The revision of a file is the sha256 of its content (`Entry::etag`), the one revision the contract knows.
//!
//! Pattern: Scenario tests on a temporary folder.

use fs_kernel_storage::{
    EntryName, MemSource, OnConflict, Revision, StorageProvider, WriteOpts, sample,
};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

#[tokio::test]
async fn the_etag_of_a_file_is_the_sha256_of_its_content_and_changes_with_it() {
    let dir = tempfile::tempdir().expect("dir");
    let p = LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open");
    let root = p.roots().await.expect("roots")[0].id.clone();
    let opts = WriteOpts {
        on_conflict: OnConflict::Fail,
        media_type: None,
        generator: None,
    };
    let first = p
        .write(
            &root,
            &EntryName::new("a.txt").expect("name"),
            &mut MemSource::from(b"one".to_vec()),
            opts,
            &fs_kernel_storage::Ctl::none(),
        )
        .await
        .expect("write");
    assert_eq!(
        first.etag.as_ref().map(Revision::as_str),
        Some(hex(b"one").as_str())
    );
    // the same name and size, other bytes, written outside: another revision (the checksum cache is keyed by size and modification time in
    // milliseconds, so the outside write waits for another millisecond; `replace` itself never uses that cache)
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(dir.path().join("a.txt"), b"two").expect("outside");
    let again = p.stat(&first.id).await.expect("stat");
    assert_eq!(
        again.etag.as_ref().map(Revision::as_str),
        Some(hex(b"two").as_str())
    );
    assert_ne!(first.etag, again.etag);
}
