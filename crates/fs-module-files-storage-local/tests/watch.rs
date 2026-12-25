//! Push of changes: told below the watched folder only, nothing after the subscription ended.
//!
//! Pattern: Scenario tests on a temporary folder.

use fs_kernel_storage::{
    Change, ChangeKind, Ctl, EntryName, Kind, Listener, MemSource, OnConflict, StorageProvider,
    WriteOpts, sample,
};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};
use std::sync::{Arc, Mutex};

fn collector() -> (Listener, Arc<Mutex<Vec<Change>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    (Arc::new(move |c| sink.lock().expect("lock").push(c)), seen)
}

fn name(n: &str) -> EntryName {
    EntryName::new(n).expect("name")
}

async fn put(p: &LocalFolder, at: &fs_kernel_storage::EntryId, n: &str) {
    let opts = WriteOpts {
        on_conflict: OnConflict::Fail,
        media_type: None,
        generator: None,
    };
    p.write(
        at,
        &name(n),
        &mut MemSource::from(b"x".to_vec()),
        opts,
        &Ctl::none(),
    )
    .await
    .expect("write");
}

#[tokio::test]
async fn a_listener_is_told_below_its_folder_only_and_not_after_it_ended() {
    let dir = tempfile::tempdir().expect("dir");
    let p = LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open");
    let root = p.roots().await.expect("roots")[0].id.clone();
    let a = p
        .create(&root, &name("a"), Kind::Folder, OnConflict::Fail)
        .await
        .expect("a")
        .id;
    let b = p
        .create(&root, &name("b"), Kind::Folder, OnConflict::Fail)
        .await
        .expect("b")
        .id;
    let (listener, seen) = collector();
    let sub = p.watch(&a, listener).await.expect("watch");

    put(&p, &b, "outside.txt").await;
    assert!(
        seen.lock().expect("lock").is_empty(),
        "a change below b is not told to a listener of a"
    );
    put(&p, &a, "inside.txt").await;
    {
        let told = seen.lock().expect("lock");
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].kind, ChangeKind::Created);
    }
    sub.end();
    put(&p, &a, "later.txt").await;
    assert_eq!(
        seen.lock().expect("lock").len(),
        1,
        "nothing after the subscription ended"
    );
}

#[tokio::test]
async fn a_listener_may_call_the_provider_and_a_slow_one_blocks_no_write() {
    let dir = tempfile::tempdir().expect("dir");
    let p = Arc::new(LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open"));
    let root = p.roots().await.expect("roots")[0].id.clone();
    let reads = Arc::new(Mutex::new(0_usize));
    let (inner, count) = (Arc::clone(&p), Arc::clone(&reads));
    // The callback asks the same provider (needs the lock) and is slow: it must neither deadlock nor hold the lock.
    let listener: Listener = Arc::new(move |_| {
        let provider = Arc::clone(&inner);
        let count = Arc::clone(&count);
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("rt");
            rt.block_on(async {
                provider
                    .changes(None)
                    .await
                    .expect("changes inside the callback")
            });
            *count.lock().expect("lock") += 1;
        })
        .join()
        .expect("thread");
        std::thread::sleep(std::time::Duration::from_millis(200));
    });
    let _sub = p.watch(&root, listener).await.expect("watch");
    let started = std::time::Instant::now();
    put(&p, &root, "one.txt").await;
    assert_eq!(
        *reads.lock().expect("lock"),
        1,
        "the listener ran and could ask the provider"
    );
    assert!(started.elapsed() >= std::time::Duration::from_millis(200));
}

#[tokio::test]
async fn a_watch_follows_its_folder_when_it_moves() {
    let dir = tempfile::tempdir().expect("dir");
    let p = LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open");
    let root = p.roots().await.expect("roots")[0].id.clone();
    let a = p
        .create(&root, &name("a"), Kind::Folder, OnConflict::Fail)
        .await
        .expect("a")
        .id;
    let b = p
        .create(&root, &name("b"), Kind::Folder, OnConflict::Fail)
        .await
        .expect("b")
        .id;
    let (listener, seen) = collector();
    let _sub = p.watch(&a, listener).await.expect("watch");
    p.move_to(&a, &b, OnConflict::Fail)
        .await
        .expect("move a into b");
    let before = seen.lock().expect("lock").len();
    put(&p, &a, "in-a-now-in-b.txt").await;
    assert_eq!(
        seen.lock().expect("lock").len(),
        before + 1,
        "still told after the move"
    );
}
