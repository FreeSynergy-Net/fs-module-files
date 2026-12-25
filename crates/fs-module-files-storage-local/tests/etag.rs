//! The etag of a listed file is a valid `Revision` (the sha256 of its content as hex), never dropped silently.
//!
//! Pattern: Scenario test on a temporary folder. The adapter builds the revision with `Revision::new(..).ok()`; this row
//! fails when the text stops being a valid revision (so `None` would hide it).

use fs_kernel_storage::{EntryId, PageReq, StorageProvider, sample};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};

#[tokio::test]
async fn a_listed_file_has_its_etag() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), b"abc").unwrap();
    let p = LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open");
    let roots: Vec<EntryId> = p.roots().await.unwrap().into_iter().map(|r| r.id).collect();
    let page = p.list(&roots[0], PageReq::first(100)).await.unwrap();
    let file = page
        .items
        .iter()
        .find(|e| e.name.as_str() == "a.txt")
        .expect("the file is listed");
    let etag = file.etag.as_ref().expect("a file has a revision");
    // sha256("abc")
    assert_eq!(
        etag.as_str(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
