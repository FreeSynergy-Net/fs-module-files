//! The module over a real folder: what a list shows, the trash round trip through the commands, what a page offers and where, and
//! that no name or id can leave the folder.
//!
//! Pattern: Scenario tests over the core `FilesCore<LocalFolder>` on a temporary directory.

mod common;

use common::{Fx, id_of, invoke, names, page, text};
use fs_kernel_interfaces::object::Keyed as _;
use fs_kernel_storage::sample;

#[tokio::test]
async fn the_list_shows_the_real_names_with_their_fields() {
    let fx = Fx::new();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    assert_eq!(names(&root), ["Trips", "hello.txt"]);
    let file = root
        .records
        .iter()
        .find(|r| r.id == id_of(&root, "hello.txt"))
        .unwrap();
    assert_eq!(text(file, "kind"), Some("file"));
    assert_eq!(text(file, "size"), Some("5"));
    assert_eq!(text(file, "type"), Some("text/plain"));
    assert_eq!(text(file, "id"), Some(file.id.as_str()));
    assert!(text(file, "modified").is_some_and(|t| t.ends_with('Z')));
    let trips = root
        .records
        .iter()
        .find(|r| text(r, "name") == Some("Trips"))
        .unwrap();
    assert_eq!(text(trips, "kind"), Some("folder"));
    assert_eq!(text(trips, "size"), None, "a folder has no size");
    // the hidden folder of the provider is never listed
    assert!(!names(&root).iter().any(|n| n.starts_with(".fs")));
}

#[tokio::test]
async fn a_folder_made_by_the_command_is_a_real_folder_in_the_listing_of_its_parent() {
    let fx = Fx::new();
    let made = invoke(
        &fx.core,
        &fx.me,
        "files.folder.create",
        "",
        &[("name", "Photos")],
    )
    .await
    .unwrap();
    assert!(fx.path().join("Photos").is_dir());
    let inner = invoke(
        &fx.core,
        &fx.me,
        "files.folder.create",
        &made.record,
        &[("name", "2026")],
    )
    .await
    .unwrap();
    assert!(fx.path().join("Photos/2026").is_dir());
    let inside = page(&fx.core, &fx.me, &format!("folder?id={}", made.record))
        .await
        .unwrap();
    assert_eq!(names(&inside), ["2026"]);
    assert_eq!(inside.records[0].id, inner.record);
    // a name that is taken is refused, nothing is replaced
    let again = invoke(
        &fx.core,
        &fx.me,
        "files.folder.create",
        "",
        &[("name", "Photos")],
    )
    .await;
    assert_eq!(again.unwrap_err().status().code(), 409);
}

#[tokio::test]
async fn trash_and_restore_go_through_the_commands_and_delete_takes_only_the_trash() {
    let fx = Fx::new();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    let id = id_of(&root, "hello.txt");
    // delete for good is refused for an entry that is not in the trash
    let early = invoke(&fx.core, &fx.me, "files.delete", &id, &[]).await;
    assert_eq!(early.unwrap_err().kind().key(), "not-in-trash");
    assert!(fx.path().join("hello.txt").exists());

    let done = invoke(&fx.core, &fx.me, "files.trash", &id, &[])
        .await
        .unwrap();
    assert_eq!(done.text, "entry-trashed");
    assert!(!fx.path().join("hello.txt").exists());
    assert_eq!(names(&page(&fx.core, &fx.me, "").await.unwrap()), ["Trips"]);

    let bin = page(&fx.core, &fx.me, "trash").await.unwrap();
    assert_eq!(names(&bin), ["hello.txt"]);
    assert_eq!(text(&bin.records[0], "state"), Some("trash"));

    invoke(&fx.core, &fx.me, "files.restore", &id, &[])
        .await
        .unwrap();
    assert!(fx.path().join("hello.txt").exists());
    assert_eq!(
        names(&page(&fx.core, &fx.me, "trash").await.unwrap()),
        Vec::<String>::new()
    );

    // and now for good
    invoke(&fx.core, &fx.me, "files.trash", &id, &[])
        .await
        .unwrap();
    invoke(&fx.core, &fx.me, "files.delete", &id, &[])
        .await
        .unwrap();
    assert_eq!(
        names(&page(&fx.core, &fx.me, "trash").await.unwrap()),
        Vec::<String>::new()
    );
    assert!(!fx.path().join("hello.txt").exists());
    let gone = invoke(&fx.core, &fx.me, "files.get", &id, &[]).await;
    assert_eq!(gone.unwrap_err().kind().key(), "unknown-record");
}

#[tokio::test]
async fn what_a_page_and_a_row_offer_depends_on_where_they_are() {
    let fx = Fx::new();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    assert_eq!(root.may, ["files.folder.create"]);
    let trips = id_of(&root, "Trips");
    for row in &root.records {
        // only a folder can be listed (opened)
        let opens: &[&str] = if row.id == trips {
            &["files.list"]
        } else {
            &[]
        };
        let all = [opens, &["files.rename", "files.move", "files.trash"]].concat();
        assert_eq!(row.may, all);
    }
    let inside = page(&fx.core, &fx.me, &format!("folder?id={trips}"))
        .await
        .unwrap();
    assert_eq!(
        inside.may,
        ["files.folder.create"],
        "a folder takes a new folder"
    );
    invoke(&fx.core, &fx.me, "files.trash", &trips, &[])
        .await
        .unwrap();
    let bin = page(&fx.core, &fx.me, "trash").await.unwrap();
    assert!(bin.may.is_empty(), "nothing is created in the trash");
    assert_eq!(bin.records[0].may, ["files.restore", "files.delete"]);
    // another person sees nothing, whatever she asks
    let stranger = page(&fx.core, &sample().fremd, "").await.unwrap();
    assert!(stranger.records.is_empty() && stranger.may.is_empty());
}

#[tokio::test]
async fn no_name_and_no_id_leaves_the_folder() {
    let fx = Fx::new();
    let outside = fx.path().parent().unwrap().join("outside.txt");
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    let id = id_of(&root, "hello.txt");
    for bad in ["../outside.txt", "a/b", "..", "/etc/passwd", "a\\b"] {
        let said = invoke(&fx.core, &fx.me, "files.rename", &id, &[("name", bad)]).await;
        assert_eq!(said.unwrap_err().status().code(), 422, "{bad}");
        let made = invoke(
            &fx.core,
            &fx.me,
            "files.folder.create",
            "",
            &[("name", bad)],
        )
        .await;
        assert_eq!(made.unwrap_err().status().code(), 422, "{bad}");
    }
    for bad in ["../..", "/etc", "../outside.txt"] {
        let get = invoke(&fx.core, &fx.me, "files.get", bad, &[]).await;
        assert_eq!(get.unwrap_err().status().code(), 404, "{bad}");
        let moved = invoke(&fx.core, &fx.me, "files.move", &id, &[("to", bad)]).await;
        assert_eq!(moved.unwrap_err().status().code(), 404, "{bad}");
        assert!(
            page(&fx.core, &fx.me, &format!("folder?id={bad}"))
                .await
                .is_err()
        );
    }
    assert!(!outside.exists());
    assert!(fx.path().join("hello.txt").exists());
}

#[tokio::test]
async fn the_list_command_names_the_scope_and_pages_and_sorts() {
    let fx = Fx::new();
    for n in ["b.txt", "c.txt"] {
        std::fs::write(fx.path().join(n), n).unwrap();
    }
    let first = invoke(
        &fx.core,
        &fx.me,
        "files.list",
        "",
        &[("limit", "2"), ("sort", "size")],
    )
    .await
    .unwrap();
    assert_eq!(first.record, "root?sort=size");
    assert_eq!(first.text, "files-list:2:more");
    let sorted = invoke(&fx.core, &fx.me, "files.list", "", &[("sort", "type")]).await;
    assert_eq!(
        sorted.unwrap_err().status().code(),
        400,
        "a sort by type is not in this version"
    );
    let trash = invoke(&fx.core, &fx.me, "files.list", "", &[("trash", "true")])
        .await
        .unwrap();
    assert_eq!(trash.record, "trash?sort=name");
}
