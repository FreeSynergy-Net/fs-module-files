//! `files.list` asked on a row: the record of the call is the folder; what is no folder is refused with a word that has a sentence.
//!
//! Pattern: Scenario tests over the core on a temporary directory, and one over the real socket of the built service.

mod common;

use common::{Fx, id_of, invoke, page};
use fs_files::NOT_A_FOLDER;
use fs_kernel_interfaces::object::Keyed as _;

#[tokio::test]
async fn without_the_argument_the_record_is_the_folder() {
    let fx = Fx::new();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    let trips = id_of(&root, "Trips");
    let on_row = invoke(&fx.core, &fx.me, "files.list", &trips, &[])
        .await
        .unwrap();
    assert!(on_row.record.starts_with("folder?id="), "{}", on_row.record);
    assert_eq!(on_row.text, "files-list:0");
    let by_argument = invoke(&fx.core, &fx.me, "files.list", "", &[("folder", &trips)])
        .await
        .unwrap();
    assert_eq!(on_row.record, by_argument.record);
    let neither = invoke(&fx.core, &fx.me, "files.list", "", &[])
        .await
        .unwrap();
    assert_eq!(neither.record, "root?sort=name");
    // the argument goes first; the trash reads no record
    let file = id_of(&root, "hello.txt");
    let named = invoke(&fx.core, &fx.me, "files.list", &file, &[("folder", &trips)])
        .await
        .unwrap();
    assert_eq!(named.record, by_argument.record);
    let trash = invoke(&fx.core, &fx.me, "files.list", &file, &[("trash", "true")])
        .await
        .unwrap();
    assert_eq!(trash.record, "trash?sort=name");
}

#[tokio::test]
async fn a_file_instead_of_a_folder_is_refused_with_its_word() {
    let fx = Fx::new();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    let file = id_of(&root, "hello.txt");
    for (record, args) in [
        (file.as_str(), vec![]),
        ("", vec![("folder", file.as_str())]),
    ] {
        let why = invoke(&fx.core, &fx.me, "files.list", record, &args)
            .await
            .unwrap_err();
        assert_eq!(why.kind().key(), NOT_A_FOLDER);
    }
}

#[cfg(unix)]
mod over_the_door {
    use fs_files::NOT_A_FOLDER;
    use fs_files_service::{FilesRoot, build};
    use fs_kernel_interfaces::formsource_capnp::form_source;
    use fs_kernel_service_shell::edge_way;
    use fs_rpc::{OsUserIsPerson, PrivateDataDir, Reach, Start, connect, serve_callers};
    use tokio::task::LocalSet;

    /// (failed, problem type, record, text) of one `invoke` on the row `record`.
    async fn ask(
        door: &form_source::Client,
        command: &str,
        record: &str,
    ) -> (bool, String, String, String) {
        let mut req = door.invoke_request();
        req.get().set_command(command);
        req.get().set_record(record);
        let answer = req.send().promise.await.unwrap();
        let a = answer.get().unwrap();
        let result = a.get_result().unwrap();
        (
            a.get_failed(),
            a.get_problem()
                .unwrap()
                .get_type()
                .unwrap()
                .to_string()
                .unwrap(),
            result.get_record().unwrap().to_string().unwrap(),
            result.get_text().unwrap().to_string().unwrap(),
        )
    }

    /// The entry named `name` in `scope` as the door pages it: its id and what it offers.
    async fn row(door: &form_source::Client, scope: &str, name: &str) -> (String, Vec<String>) {
        let mut req = door.page_request();
        req.get().set_form("rows@1.0.0");
        req.get().set_scope(scope);
        let answer = req.send().promise.await.unwrap();
        let records = answer
            .get()
            .unwrap()
            .get_page()
            .unwrap()
            .get_records()
            .unwrap();
        let found = records.iter().find(|r| {
            r.get_values()
                .unwrap()
                .iter()
                .any(|v| v.get_path().unwrap() == "name" && v.get_text().unwrap() == name)
        });
        let found = found.unwrap_or_else(|| panic!("no row {name}"));
        let may = found.get_may().unwrap().iter();
        (
            found.get_id().unwrap().to_string().unwrap(),
            may.map(|k| k.unwrap().to_string().unwrap()).collect(),
        )
    }

    #[test]
    fn the_row_of_the_call_is_listed_and_a_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("files");
        std::fs::create_dir_all(root.join("Trips")).unwrap();
        std::fs::write(root.join("Trips/inside.txt"), b"x").unwrap();
        std::fs::write(root.join("hello.txt"), b"hello").unwrap();
        let socket = dir.path().join("run/files.sock");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        LocalSet::new().block_on(&runtime, async {
            let start = Start::new(
                PrivateDataDir::prepare(&dir.path().join("data")).unwrap(),
                OsUserIsPerson,
            )
            .with_owner(fs_kernel_storage::sample().anna);
            let service = build(&start, &FilesRoot::at(&root)).unwrap();
            let reach = Reach::named(edge_way(), socket.to_str().expect("a text path"));
            let bound = reach.listen().await.unwrap();
            let serving =
                tokio::task::spawn_local(serve_callers(bound, service, std::future::pending()));
            let door = connect::<form_source::Client>(&reach).await.unwrap();
            let (trips, may) = row(&door.client, "", "Trips").await;
            assert!(may.iter().any(|k| k == "files.list"), "{may:?}");
            let (failed, _, record, text) = ask(&door.client, "files.list", &trips).await;
            assert!(!failed);
            assert!(record.starts_with("folder?id="), "{record}");
            assert_eq!(text, "files-list:1");
            // the answered scope, taken as it is by the form source, is that folder
            row(&door.client, &record, "inside.txt").await;
            let (file, may) = row(&door.client, "", "hello.txt").await;
            assert!(!may.iter().any(|k| k == "files.list"), "{may:?}");
            let (failed, kind, ..) = ask(&door.client, "files.list", &file).await;
            assert!(failed);
            assert!(kind.ends_with(NOT_A_FOLDER), "{kind}");
            serving.abort();
        });
    }
}
