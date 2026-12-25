//! `replace`: an edit of a file by its id against the revision that was read.
//!
//! Pattern: Scenario tests on a temporary folder (the shared rows `replace.*` of the conformance kit run in `conformance.rs`).

use async_trait::async_trait;
use fs_kernel_storage::{
    ByteSource, Ctl, EntryId, EntryName, Error, MemSource, OnConflict, Result, StorageProvider,
};
mod replace_common;

use replace_common::{file_with, on_disk, open, revision_of};
use std::sync::Arc;

/// How many files are left in the staging folder (hidden folder of the root).
fn staged(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir)
        .expect("root")
        .flatten()
        .filter(|e| e.path().is_dir())
        .flat_map(|hidden| {
            std::fs::read_dir(hidden.path().join("stage"))
                .into_iter()
                .flatten()
        })
        .flatten()
        .filter(|e| e.file_name() != "replace.lock")
        .count()
}

#[tokio::test]
async fn a_replace_with_the_revision_that_was_read_changes_the_bytes_and_gives_the_next_revision() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let file = file_with(&p, "a.txt", b"one").await;
    let expect = file.etag.clone().expect("revision");
    let done = p
        .replace(
            &file.id,
            &expect,
            &mut MemSource::from(b"two".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect("replace");
    assert_eq!(on_disk(dir.path(), "a.txt"), b"two");
    assert_eq!(done.etag, Some(revision_of(b"two")));
    assert_eq!(done.id, file.id, "the id and the name stay");
    assert_eq!(staged(dir.path()), 0);
    // the revision the answer gave is the expect of the next replace
    let next = done.etag.expect("revision");
    p.replace(
        &file.id,
        &next,
        &mut MemSource::from(b"three".to_vec()),
        &Ctl::none(),
    )
    .await
    .expect("second replace");
    assert_eq!(on_disk(dir.path(), "a.txt"), b"three");
}

#[tokio::test]
async fn a_wrong_revision_writes_nothing_and_names_the_current_one() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let file = file_with(&p, "a.txt", b"one").await;
    let old = revision_of(b"something else");
    let err = p
        .replace(
            &file.id,
            &old,
            &mut MemSource::from(b"two".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect_err("conflict");
    assert!(
        matches!(&err, Error::RevisionConflict { current } if *current == revision_of(b"one")),
        "{err:?}"
    );
    assert_eq!(on_disk(dir.path(), "a.txt"), b"one");
    assert_eq!(staged(dir.path()), 0);
}

#[tokio::test]
async fn an_edit_outside_makes_the_revision_that_was_read_stale() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let file = file_with(&p, "a.txt", b"one").await;
    let expect = file.etag.clone().expect("revision");
    // same size, written outside right away: the size-and-time cache could not tell, the disk digest can
    std::fs::write(dir.path().join("a.txt"), b"uno").expect("outside");
    let err = p
        .replace(
            &file.id,
            &expect,
            &mut MemSource::from(b"two".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect_err("stale");
    assert!(matches!(err, Error::RevisionConflict { .. }), "{err:?}");
    assert_eq!(on_disk(dir.path(), "a.txt"), b"uno");
}

#[tokio::test]
async fn two_replaces_with_the_same_revision_have_exactly_one_winner() {
    let dir = tempfile::tempdir().expect("dir");
    let p = Arc::new(open(dir.path()));
    let file = file_with(&p, "a.txt", b"one").await;
    let expect = file.etag.clone().expect("revision");
    let mut tasks = Vec::new();
    for text in ["left", "right"] {
        let (p, id, expect) = (Arc::clone(&p), file.id.clone(), expect.clone());
        tasks.push(tokio::spawn(async move {
            p.replace(
                &id,
                &expect,
                &mut MemSource::from(text.as_bytes().to_vec()),
                &Ctl::none(),
            )
            .await
        }));
    }
    let mut won = 0;
    let mut lost = 0;
    for t in tasks {
        match t.await.expect("task") {
            Ok(_) => won += 1,
            Err(Error::RevisionConflict { .. }) => lost += 1,
            Err(e) => panic!("{e:?}"),
        }
    }
    assert_eq!((won, lost), (1, 1));
    let now = on_disk(dir.path(), "a.txt");
    assert!(now == b"left" || now == b"right");
}

/// A body that fails after the first chunk: the crash between the writing and the swap.
struct Breaks(bool);

#[async_trait]
impl ByteSource for Breaks {
    async fn next(&mut self, _max: usize) -> Result<Vec<u8>> {
        if self.0 {
            Err(Error::Cancelled)
        } else {
            self.0 = true;
            Ok(b"half of the new text".to_vec())
        }
    }
}

#[tokio::test]
async fn a_body_that_breaks_half_way_leaves_the_old_content_and_no_stage_file() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let file = file_with(&p, "a.txt", b"one").await;
    let expect = file.etag.clone().expect("revision");
    let err = p
        .replace(&file.id, &expect, &mut Breaks(false), &Ctl::none())
        .await
        .expect_err("broken body");
    assert!(matches!(err, Error::Cancelled), "{err:?}");
    assert_eq!(on_disk(dir.path(), "a.txt"), b"one");
    assert_eq!(staged(dir.path()), 0);
    // the revision is still the one that was read
    assert_eq!(p.stat(&file.id).await.expect("stat").etag, file.etag);
}

#[tokio::test]
async fn a_folder_and_an_unknown_id_are_refused() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let root = p.roots().await.expect("roots")[0].id.clone();
    let folder = p
        .create(
            &root,
            &EntryName::new("d").expect("name"),
            fs_kernel_storage::Kind::Folder,
            OnConflict::Fail,
        )
        .await
        .expect("folder");
    let any = revision_of(b"x");
    let err = p
        .replace(
            &folder.id,
            &any,
            &mut MemSource::from(b"x".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect_err("folder");
    assert!(matches!(err, Error::Invalid(_)), "{err:?}");
    let err = p
        .replace(
            &EntryId("nope".to_owned()),
            &any,
            &mut MemSource::from(b"x".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect_err("unknown");
    assert!(matches!(err, Error::NotFound(_)), "{err:?}");
}

#[cfg(unix)]
#[tokio::test]
async fn an_edited_file_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let file = file_with(&p, "run.sh", b"#!/bin/sh\n").await;
    std::fs::set_permissions(
        dir.path().join("run.sh"),
        std::fs::Permissions::from_mode(0o750),
    )
    .expect("chmod");
    let expect = p
        .stat(&file.id)
        .await
        .expect("stat")
        .etag
        .expect("revision");
    p.replace(
        &file.id,
        &expect,
        &mut MemSource::from(b"#!/bin/sh\necho hi\n".to_vec()),
        &Ctl::none(),
    )
    .await
    .expect("replace");
    let mode = std::fs::metadata(dir.path().join("run.sh"))
        .expect("meta")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o750);
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_is_never_followed_by_a_replace() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let target = file_with(&p, "target.txt", b"one").await;
    std::os::unix::fs::symlink("target.txt", dir.path().join("link.txt")).expect("symlink");
    let root = p.roots().await.expect("roots")[0].id.clone();
    let page = p
        .list(&root, fs_kernel_storage::PageReq::first(50))
        .await
        .expect("list");
    let link = page
        .items
        .iter()
        .find(|e| e.name == "link.txt")
        .expect("the link is listed");
    let err = p
        .replace(
            &link.id,
            &revision_of(b"one"),
            &mut MemSource::from(b"two".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect_err("link");
    assert!(matches!(err, Error::LinkNotFollowed(_)), "{err:?}");
    assert_eq!(on_disk(dir.path(), "target.txt"), b"one");
    let _ = target;
}
