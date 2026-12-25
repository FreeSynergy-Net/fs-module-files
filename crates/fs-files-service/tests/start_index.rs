//! A damaged id index at the start: the person is told the file and the way out, and the file stays as it was.
//!
//! Pattern: Scenario test on a temporary folder.

use std::collections::HashMap;

use fs_files::refusal_of;
use fs_files_service::{FilesRoot, build, open_problem};
use fs_kernel_storage::Error;
use fs_rpc::{AllBots, Start};

fn lang(tag: &str) -> HashMap<String, String> {
    HashMap::from([("LANG".to_owned(), tag.to_owned())])
}

fn refused(file: &str) -> Error {
    Error::BackendFailed(format!(
        "storage.index-unreadable: {file} is left as it is: broken"
    ))
}

#[test]
fn the_start_names_the_damaged_file_and_leaves_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("files");
    let hidden = root.join(fs_kernel_storage::ids::RESERVED_NAME);
    std::fs::create_dir_all(&hidden).unwrap();
    let index = hidden.join("index.toml");
    std::fs::write(&index, "broken = = =").unwrap();
    let start = Start::new(
        fs_rpc::PrivateDataDir::prepare(&dir.path().join("data")).unwrap(),
        AllBots,
    )
    .with_owner(fs_kernel_storage::sample().anna);
    let why = build(&start, &FilesRoot::at(&root))
        .err()
        .expect("must not open")
        .to_string();
    assert!(why.contains(index.to_str().unwrap()), "{why}");
    assert!(!why.contains("the storage failed"), "{why}");
    assert_eq!(std::fs::read_to_string(&index).unwrap(), "broken = = =");
}

#[test]
fn the_start_words_are_said_in_the_language_of_the_person() {
    let root = std::path::Path::new("/r");
    let error = refused(".hidden/index.toml");
    let path = root
        .join(".hidden")
        .join("index.toml")
        .display()
        .to_string();
    let en = open_problem(root, &error, &lang("en_US.UTF-8"));
    assert!(
        en.contains("Nothing was changed") && en.contains(&path),
        "{en}"
    );
    let de = open_problem(root, &error, &lang("de_DE.UTF-8"));
    assert!(
        de.contains("Nichts wurde geändert") && de.contains(&path),
        "{de}"
    );
}

/// The contract keeps nothing of an `internal` refusal: an answer over the door carries neither the path nor the reason.
#[test]
fn over_the_door_no_path_goes_out() {
    let answer = refusal_of(&refused(".hidden/index.toml"));
    assert!(!answer.detail().contains("index"), "{}", answer.detail());
}
