//! The maker: what a program that links the module in gets of it.
//!
//! Pattern: Scenario test over the Abstract Factory `fs_rpc::Maker`.

use fs_files::PROVIDER;
use fs_files_service::{FilesMaker, FilesRoot, build, maker};
use fs_rpc::{AllBots, Maker as _, Start};
use std::collections::BTreeSet;
use tokio::task::LocalSet;

fn current_thread() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

#[test]
fn the_entry_point_makes_the_module_files_which_needs_person() {
    assert_eq!(maker().key(), PROVIDER);
    assert_eq!(maker().needs(), ["person"]);
}

/// The catalog of the maker is the installed folder byte for byte (the words are held by `packed_texts.rs`).
#[test]
fn the_catalog_of_the_maker_is_the_installed_one() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
    let installed: BTreeSet<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    let own = |name: &str| {
        let end = std::path::Path::new(name).extension();
        !end.is_some_and(|e| e == "mf2m" || e == "mf2b")
    };
    let compiled: BTreeSet<String> = FilesMaker
        .catalog()
        .iter()
        .filter(|f| own(f.name))
        .map(|f| f.name.to_owned())
        .collect();
    assert_eq!(compiled, installed);
    for file in FilesMaker.catalog().iter().filter(|f| own(f.name)) {
        let on_disk = std::fs::read(folder.join(file.name)).unwrap();
        assert!(on_disk == file.bytes, "{} differs", file.name);
    }
}

#[test]
fn without_an_owner_nothing_is_opened() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("files");
    LocalSet::new().block_on(&current_thread(), async {
        let why = build(
            &Start::new(
                fs_rpc::PrivateDataDir::prepare(&dir.path().join("data")).unwrap(),
                AllBots,
            ),
            &FilesRoot::at(&root),
        )
        .err();
        assert_eq!(why.unwrap().kind(), std::io::ErrorKind::NotFound);
    });
    assert!(!root.exists());
}

#[test]
fn with_an_owner_the_folder_is_opened_and_marked() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("files");
    let me = fs_kernel_storage::sample().anna;
    LocalSet::new().block_on(&current_thread(), async {
        let start = Start::new(
            fs_rpc::PrivateDataDir::prepare(&dir.path().join("data")).unwrap(),
            AllBots,
        )
        .with_owner(me);
        assert!(build(&start, &FilesRoot::at(&root)).is_ok());
    });
    // the provider keeps its ids and its trash in the hidden folder of the shown folder
    assert!(root.join(".fs-files").is_dir());
}
