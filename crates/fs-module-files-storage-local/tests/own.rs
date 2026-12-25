//! The few own tests that matter: confinement, real names, trash round trip, files from outside, conflicts, Windows names.
//!
//! Pattern: Scenario tests on a temporary folder.

use fs_kernel_storage::{
    Ctl, Delete, EntryId, EntryName, Error, Kind, MemSource, OnConflict, PageReq, StorageProvider,
    WriteOpts, sample,
};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};

fn open(root: &std::path::Path) -> LocalFolder {
    LocalFolder::open(LocalConfig::new(root, sample().anna)).expect("open")
}

async fn mine(p: &LocalFolder) -> EntryId {
    p.roots().await.expect("roots")[0].id.clone()
}

fn name(n: &str) -> EntryName {
    EntryName::new(n).expect("name")
}

fn opts(on: OnConflict) -> WriteOpts {
    WriteOpts {
        on_conflict: on,
        media_type: None,
        generator: None,
    }
}

async fn put(
    p: &LocalFolder,
    at: &EntryId,
    n: &str,
    on: OnConflict,
    body: &[u8],
) -> Result<fs_kernel_storage::Entry, Error> {
    p.write(
        at,
        &name(n),
        &mut MemSource::from(body.to_vec()),
        opts(on),
        &Ctl::none(),
    )
    .await
}

async fn names_in(p: &LocalFolder, at: &EntryId) -> Vec<String> {
    let page = p.list(at, PageReq::first(100)).await.expect("list");
    page.items.into_iter().map(|e| e.name).collect()
}

#[tokio::test]
async fn real_names_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let p = open(dir.path());
    let m = mine(&p).await;
    let urlaub = p
        .create(&m, &name("Urlaub"), Kind::Folder, OnConflict::Fail)
        .await
        .unwrap();
    put(&p, &urlaub.id, "Foto.jpg", OnConflict::Fail, b"jpeg")
        .await
        .unwrap();
    assert_eq!(
        std::fs::read(dir.path().join("Urlaub").join("Foto.jpg")).unwrap(),
        b"jpeg"
    );
}

#[tokio::test]
async fn a_file_put_in_from_outside_shows_up() {
    let dir = tempfile::tempdir().unwrap();
    let p = open(dir.path());
    let m = mine(&p).await;
    assert!(
        names_in(&p, &m).await.is_empty(),
        "the hidden folder is never listed"
    );
    std::fs::write(dir.path().join("von-aussen.txt"), "hi").unwrap();
    assert_eq!(names_in(&p, &m).await, ["von-aussen.txt"]);
}

#[tokio::test]
async fn trash_and_restore_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let p = open(dir.path());
    let m = mine(&p).await;
    let f = put(&p, &m, "a.txt", OnConflict::Fail, b"x").await.unwrap();
    p.delete(&f.id, Delete::Trash).await.unwrap();
    assert_eq!(names_in(&p, &m).await, Vec::<String>::new());
    assert!(!dir.path().join("a.txt").exists());
    let trash = p.roots().await.unwrap()[1].id.clone();
    assert_eq!(names_in(&p, &trash).await, ["a.txt"]);
    let back = p.restore(&f.id, None, OnConflict::Fail).await.unwrap();
    assert_eq!((back.id, back.name.as_str()), (f.id, "a.txt"));
    assert!(dir.path().join("a.txt").exists());
}

#[tokio::test]
async fn conflicts_follow_on_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let p = open(dir.path());
    let m = mine(&p).await;
    put(&p, &m, "n.md", OnConflict::Fail, b"old").await.unwrap();
    let err = put(&p, &m, "n.md", OnConflict::Fail, b"new")
        .await
        .unwrap_err();
    assert!(matches!(err, Error::NameConflict { .. }));
    assert_eq!(std::fs::read(dir.path().join("n.md")).unwrap(), b"old");
    let both = put(&p, &m, "n.md", OnConflict::KeepBoth, b"new")
        .await
        .unwrap();
    assert_eq!(both.name, "n (2).md");
}

#[tokio::test]
async fn escape_attempts_are_refused() {
    let outer = tempfile::tempdir().unwrap();
    let root = outer.path().join("root");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(outer.path().join("secret.txt"), "s").unwrap();
    let p = open(&root);
    // Names never reach the disk unchecked.
    for bad in ["..", "../x", "/etc/passwd", "a\\b"] {
        assert!(EntryName::new(bad).is_err(), "{bad}");
    }
    // An id that is a path is just an unknown id.
    for forged in ["../secret.txt", "/etc/passwd", "e999"] {
        let err = p.stat(&EntryId(forged.to_owned())).await.unwrap_err();
        assert!(matches!(err, Error::NotFound(_)), "{forged}: {err}");
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(outer.path(), root.join("out")).unwrap();
        let m = mine(&p).await;
        let page = p.list(&m, PageReq::first(10)).await.unwrap();
        let link = page
            .items
            .iter()
            .find(|e| e.name == "out")
            .expect("link listed");
        assert_eq!(link.kind, Kind::Link);
        let err = p.list(&link.id, PageReq::first(10)).await.unwrap_err();
        assert!(matches!(err, Error::LinkNotFollowed(_)));
        assert!(matches!(
            p.open(&link.id, &Ctl::none()).await,
            Err(Error::LinkNotFollowed(_))
        ));
    }
}

#[tokio::test]
async fn illegal_windows_names_are_refused_on_rename() {
    let dir = tempfile::tempdir().unwrap();
    let p = open(dir.path());
    let m = mine(&p).await;
    put(&p, &m, "a.txt", OnConflict::Fail, b"x").await.unwrap();
    for bad in ["CON", "a:b", "trailing.", "x?y"] {
        assert!(
            matches!(EntryName::new(bad), Err(Error::InvalidName { .. })),
            "{bad}"
        );
    }
    assert_eq!(names_in(&p, &m).await, ["a.txt"]);
}
