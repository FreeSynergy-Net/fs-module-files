//! Changes made outside the provider reach the change log; its own changes are not counted twice.
//!
//! Pattern: Scenario tests on a temporary folder.

use fs_kernel_storage::{
    ChangeKind, Ctl, EntryName, MemSource, OnConflict, StorageProvider, WriteOpts, sample,
};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};
use std::sync::Arc;
use std::time::{Duration, Instant};

async fn wait_for(
    p: &LocalFolder,
    since: &fs_kernel_storage::Token,
    kind: ChangeKind,
    n: usize,
) -> usize {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let got = p
            .changes(Some(since))
            .await
            .expect("changes")
            .changes
            .iter()
            .filter(|c| c.kind == kind)
            .count();
        if got >= n || Instant::now() > end {
            return got;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test]
async fn an_outside_file_is_created_then_purged_and_own_writes_count_once() {
    let dir = tempfile::tempdir().expect("dir");
    let p = Arc::new(LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open"));
    let _watch = p.watch_outside().expect("watch");
    let since = p.changes(None).await.expect("token").token;
    let root = p.roots().await.expect("roots")[0].id.clone();

    let opts = WriteOpts {
        on_conflict: OnConflict::Fail,
        media_type: None,
        generator: None,
    };
    p.write(
        &root,
        &EntryName::new("own.txt").expect("name"),
        &mut MemSource::from(b"x".to_vec()),
        opts,
        &Ctl::none(),
    )
    .await
    .expect("write");
    std::fs::write(dir.path().join("outside.txt"), b"y").expect("outside write");
    assert_eq!(
        wait_for(&p, &since, ChangeKind::Created, 2).await,
        2,
        "own + outside, each once"
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    let created = p
        .changes(Some(&since))
        .await
        .expect("changes")
        .changes
        .iter()
        .filter(|c| c.kind == ChangeKind::Created)
        .count();
    assert_eq!(created, 2, "no duplicate for the own write");

    std::fs::remove_file(dir.path().join("outside.txt")).expect("remove");
    assert_eq!(wait_for(&p, &since, ChangeKind::Purged, 1).await, 1);
}
