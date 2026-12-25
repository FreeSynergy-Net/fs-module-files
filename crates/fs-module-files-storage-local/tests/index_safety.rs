//! A damaged or lost id index never costs a trashed file.
//!
//! Pattern: Scenario tests on a temporary folder.

use fs_kernel_storage::{
    Ctl, Delete, EntryId, EntryName, Error, MemSource, OnConflict, PageReq, StorageProvider,
    WriteOpts, sample,
};
use fs_module_files_storage_local::{LocalConfig, LocalFolder, TRASH_ID};
use std::path::{Path, PathBuf};

fn try_open(root: &Path) -> Result<LocalFolder, Error> {
    LocalFolder::open(LocalConfig::new(root, sample().anna))
}

async fn put(p: &LocalFolder, name: &str, body: &[u8]) -> EntryId {
    let mine = p.roots().await.expect("roots")[0].id.clone();
    let opts = WriteOpts {
        on_conflict: OnConflict::Fail,
        media_type: None,
        generator: None,
    };
    p.write(
        &mine,
        &EntryName::new(name).expect("name"),
        &mut MemSource::from(body.to_vec()),
        opts,
        &Ctl::default(),
    )
    .await
    .expect("write")
    .id
}

/// A root with one trashed file holding `precious`; answers the hidden folder.
async fn with_trashed_file(root: &Path) -> (PathBuf, EntryId) {
    let p = try_open(root).expect("open");
    let id = put(&p, "old.txt", b"precious").await;
    p.delete(&id, Delete::Trash).await.expect("trash");
    let hidden = std::fs::read_dir(root)
        .expect("read")
        .next()
        .expect("hidden")
        .expect("entry")
        .path();
    (hidden, id)
}

#[tokio::test]
async fn an_index_that_does_not_parse_is_refused_and_left_alone() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (hidden, id) = with_trashed_file(dir.path()).await;
    let index = hidden.join("index.toml");
    std::fs::write(&index, "broken = = =").expect("write");
    let why = try_open(dir.path()).expect_err("must refuse");
    assert!(why.to_string().contains("index") || format!("{why:?}").contains("index-unreadable"));
    assert_eq!(
        std::fs::read_to_string(&index).expect("read"),
        "broken = = ="
    );
    let kept = std::fs::read(hidden.join("trash").join(id.as_str())).expect("trashed");
    assert_eq!(kept, b"precious");
}

#[tokio::test]
async fn an_index_that_cannot_be_read_is_refused_and_left_alone() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (hidden, _) = with_trashed_file(dir.path()).await;
    let index = hidden.join("index.toml");
    // Not UTF-8: reading fails on every system, also for a privileged user.
    std::fs::write(&index, [0xff, 0xfe, 0x00]).expect("write");
    try_open(dir.path()).expect_err("must refuse");
    assert_eq!(std::fs::read(&index).expect("read"), [0xff, 0xfe, 0x00]);
}

#[tokio::test]
async fn a_lost_index_keeps_the_trash_and_starts_above_its_ids() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (hidden, old) = with_trashed_file(dir.path()).await;
    std::fs::remove_file(hidden.join("index.toml")).expect("remove");
    let p = try_open(dir.path()).expect("open");
    let trash = p
        .list(&EntryId(TRASH_ID.to_owned()), PageReq::first(50))
        .await
        .expect("list");
    assert_eq!(trash.items.len(), 1);
    assert_eq!(trash.items[0].id, old);
    let new = put(&p, "new.txt", b"other").await;
    assert_ne!(new, old);
    p.delete(&new, Delete::Trash).await.expect("trash");
    let kept = std::fs::read(hidden.join("trash").join(old.as_str())).expect("trashed");
    assert_eq!(kept, b"precious");
    p.restore(&old, None, OnConflict::Fail)
        .await
        .expect("restore");
    let back = std::fs::read(dir.path().join(format!("recovered-{}", old.as_str())));
    assert_eq!(back.expect("restored"), b"precious");
}

#[tokio::test]
async fn an_older_index_never_lets_a_trash_file_be_replaced() {
    let dir = tempfile::tempdir().expect("tempdir");
    drop(try_open(dir.path()).expect("open"));
    let (hidden, old) = with_trashed_file(dir.path()).await;
    // The index of before the file existed.
    std::fs::write(hidden.join("index.toml"), "next = 0\n[entries]\n").expect("write");
    let p = try_open(dir.path()).expect("open");
    let new = put(&p, "new.txt", b"other").await;
    p.delete(&new, Delete::Trash).await.expect("trash");
    let kept = std::fs::read(hidden.join("trash").join(old.as_str())).expect("trashed");
    assert_eq!(kept, b"precious");
}

#[tokio::test]
async fn a_move_to_the_trash_never_replaces_a_file_that_lies_there() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = try_open(dir.path()).expect("open");
    let id = put(&p, "a.txt", b"mine").await;
    let hidden = std::fs::read_dir(dir.path())
        .expect("read")
        .map(|e| e.expect("entry").path())
        .find(|p| p.is_dir())
        .expect("hidden");
    // A file that appears under this id while the provider runs.
    let target = hidden.join("trash").join(id.as_str());
    std::fs::write(&target, b"precious").expect("write");
    let why = p.delete(&id, Delete::Trash).await.expect_err("must refuse");
    assert!(matches!(why, Error::NameConflict { .. }), "{why:?}");
    assert_eq!(std::fs::read(&target).expect("read"), b"precious");
    assert_eq!(
        std::fs::read(dir.path().join("a.txt")).expect("live"),
        b"mine"
    );
}
