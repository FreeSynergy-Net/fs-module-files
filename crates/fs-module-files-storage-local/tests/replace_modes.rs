//! `replace` and the mode and the owner of the file: only the permission bits 0o777 are kept (never setuid, setgid or sticky), and a
//! file of someone else inside the root is not rewritten.
//!
//! Pattern: Scenario tests on a temporary folder (Unix only: the folder rules of the system carry it elsewhere).
#![cfg(unix)]

use fs_kernel_storage::{
    Ctl, Entry, EntryName, Error, MemSource, OnConflict, Revision, StorageProvider, WriteOpts,
    sample,
};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

fn revision_of(bytes: &[u8]) -> Revision {
    let hex = Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        });
    Revision::new(&hex).expect("revision")
}

async fn file_with(p: &LocalFolder, name: &str, bytes: &[u8]) -> Entry {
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

fn open(dir: &std::path::Path) -> LocalFolder {
    LocalFolder::open(LocalConfig::new(dir, sample().anna)).expect("open")
}

async fn replaced_mode(initial: u32) -> u32 {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let file = file_with(&p, "tool.sh", b"one").await;
    let path = dir.path().join("tool.sh");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(initial)).expect("mode");
    p.replace(
        &file.id,
        &revision_of(b"one"),
        &mut MemSource::from(b"two".to_vec()),
        &Ctl::none(),
    )
    .await
    .expect("replace");
    assert_eq!(std::fs::read(&path).expect("read"), b"two");
    std::fs::metadata(&path).expect("meta").permissions().mode() & 0o7777
}

#[tokio::test]
async fn a_setuid_file_is_replaced_without_the_setuid_bit() {
    assert_eq!(replaced_mode(0o4755).await, 0o755);
}

#[tokio::test]
async fn a_setgid_file_is_replaced_without_the_setgid_bit() {
    assert_eq!(replaced_mode(0o2755).await, 0o755);
}

#[tokio::test]
async fn a_sticky_file_is_replaced_without_the_sticky_bit() {
    assert_eq!(replaced_mode(0o1644).await, 0o644);
}

#[tokio::test]
async fn the_permission_bits_of_a_plain_file_stay() {
    assert_eq!(replaced_mode(0o640).await, 0o640);
}

#[tokio::test]
async fn a_file_of_someone_else_is_not_replaced() {
    // changing the owner needs root; the row runs where the test runs as root (CI containers) and says so where it cannot
    if rustix::process::geteuid().as_raw() != 0 {
        eprintln!("skipped: needs root to give a file to another user");
        return;
    }
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let file = file_with(&p, "theirs.txt", b"one").await;
    let path = dir.path().join("theirs.txt");
    std::os::unix::fs::chown(&path, Some(54321), Some(54321)).expect("chown");
    assert_eq!(std::fs::metadata(&path).expect("meta").uid(), 54321);
    let refused = p
        .replace(
            &file.id,
            &revision_of(b"one"),
            &mut MemSource::from(b"two".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect_err("a foreign file is refused");
    assert!(matches!(refused, Error::Forbidden { .. }), "{refused:?}");
    assert_eq!(std::fs::read(&path).expect("read"), b"one");
}

#[tokio::test]
async fn a_file_with_a_second_hard_link_is_not_replaced() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path());
    let entry = file_with(&p, "linked.txt", b"abc").await;
    std::fs::hard_link(
        dir.path().join("linked.txt"),
        dir.path().join("other-name.txt"),
    )
    .expect("link");
    let err = p
        .replace(
            &entry.id,
            &revision_of(b"abc"),
            &mut MemSource::from(b"new".to_vec()),
            &Ctl::none(),
        )
        .await
        .expect_err("a hard-linked file is refused");
    assert!(
        matches!(&err, Error::Forbidden { capability } if capability == "storage.replace.hard-linked"),
        "{err:?}"
    );
    assert_eq!(
        std::fs::read(dir.path().join("linked.txt")).expect("read"),
        b"abc"
    );
    assert_eq!(
        std::fs::read(dir.path().join("other-name.txt")).expect("read"),
        b"abc"
    );
}
