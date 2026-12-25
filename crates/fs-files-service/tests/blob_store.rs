//! The blob store of the module: it lives in the data folder of the module (never in the shown folder), and a store that belongs to
//! another person stops the start.
//!
//! Pattern: Scenario tests on a temporary folder.

use fs_files_service::{FilesRoot, build};
use fs_rpc::{AllBots, PrivateDataDir, Start};
use tokio::task::LocalSet;

fn start(data: &std::path::Path, owner: fs_kernel_storage::PersonRef) -> Start {
    Start::new(PrivateDataDir::prepare(data).unwrap(), AllBots).with_owner(owner)
}

#[test]
fn the_blob_store_sits_in_the_data_folder_and_not_in_the_shown_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (data, shown) = (dir.path().join("data"), dir.path().join("files"));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    LocalSet::new().block_on(&runtime, async {
        let start = start(&data, fs_kernel_storage::sample().anna);
        build(&start, &FilesRoot::at(&shown)).expect("the start opens");
    });
    assert!(
        data.join("blobs").is_dir(),
        "the store is made in the data folder"
    );
    let shown_names: Vec<String> = std::fs::read_dir(&shown)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        !shown_names.iter().any(|n| n.contains("blob")),
        "no blob store in the shown folder: {shown_names:?}"
    );
}

#[test]
fn a_store_of_another_person_stops_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let (data, shown) = (dir.path().join("data"), dir.path().join("files"));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    LocalSet::new().block_on(&runtime, async {
        // the first start makes the store for Anna ...
        build(
            &start(&data, fs_kernel_storage::sample().anna),
            &FilesRoot::at(&shown),
        )
        .expect("the first start opens");
        // ... a start for another person on the same data folder is refused
        let why = build(
            &start(&data, fs_kernel_storage::sample().fremd),
            &FilesRoot::at(&shown),
        )
        .err()
        .expect("must not open")
        .to_string();
        assert!(why.contains("blob store"), "{why}");
    });
}
