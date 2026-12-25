//! The kit rows of the blob store (written RED first, 23.12.2026): what `LocalBlobs` must do before anything is built.
//!
//! Pattern: Conformance kit (rows over the `StorageProvider` words `store_blob`, `open_by_ref`, `stat_by_ref`; Advisor1's musts M-a to M-d).
//! Layout the rows pin: final blobs below `<root>/blobs/`, staging below `<root>/staging/` (nothing stays there after a call).

use std::path::Path;
use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_storage::{
    BlobOpts, ByteCount, ByteSource, Ctl, Error, MemSource, PersonRef, StorageProvider, sample,
};
use fs_module_files_storage_blobs::{BlobLimits, LocalBlobs};
use sha2::{Digest, Sha256};

const MAX: u64 = 1024;

fn store(root: &Path, owner: PersonRef) -> LocalBlobs {
    LocalBlobs::open(
        root,
        owner,
        BlobLimits {
            max_bytes: ByteCount::new(MAX),
        },
    )
    .expect("the store opens")
}

fn opts() -> BlobOpts {
    BlobOpts::new(
        ByteCount::new(MAX),
        Duration::from_secs(5),
        Duration::from_secs(30),
    )
}

async fn put(b: &LocalBlobs, bytes: &[u8]) -> Result<fs_kernel_storage::StorageFacts, Error> {
    b.store_blob(&mut MemSource::from(bytes.to_vec()), &opts(), &Ctl::none())
        .await
}

fn files_below(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |it| {
        it.flatten()
            .map(|e| {
                if e.path().is_dir() {
                    files_below(&e.path())
                } else {
                    1
                }
            })
            .sum()
    })
}

fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// A source that gives one chunk and then fails.
struct Breaks(bool);

#[async_trait]
impl ByteSource for Breaks {
    async fn next(&mut self, _max: usize) -> Result<Vec<u8>, Error> {
        if self.0 {
            return Err(Error::BackendFailed("the peer went away".to_owned()));
        }
        self.0 = true;
        Ok(vec![7; 100])
    }
}

/// A source that must never be read (a declared size over the limit is refused BEFORE the first read).
struct NeverRead;

#[async_trait]
impl ByteSource for NeverRead {
    async fn next(&mut self, _max: usize) -> Result<Vec<u8>, Error> {
        panic!("the source was read");
    }
}

#[tokio::test]
async fn a_stored_blob_is_found_by_its_reference_with_the_facts_of_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let facts = put(&b, b"hello blobs").await.expect("stored");
    assert_eq!(facts.size().get(), 11);
    assert_eq!(
        facts.file_ref().sha256,
        sha(b"hello blobs"),
        "the hash is the provider's, never the caller's"
    );
    assert_eq!(
        &b.stat_by_ref(facts.file_ref()).await.expect("stat"),
        &facts
    );
    let blob = b
        .open_by_ref(facts.file_ref(), &Ctl::none())
        .await
        .expect("open");
    assert_eq!(blob.read(0, 11).await.unwrap(), b"hello blobs");
    assert_eq!(blob.read(6, 5).await.unwrap(), b"blobs", "ranged read");
}

#[tokio::test]
async fn the_same_bytes_twice_are_one_file_and_the_same_answer() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let first = put(&b, b"same").await.unwrap();
    let second = put(&b, b"same").await.unwrap();
    assert_eq!(first, second, "no `already had` signal");
    assert_eq!(files_below(&dir.path().join("blobs")), 1);
}

#[tokio::test]
async fn two_owners_with_equal_bytes_get_two_blobs_in_two_roots_and_never_see_each_other() {
    let dir = tempfile::tempdir().unwrap();
    let s = sample();
    let (anna, ben) = (
        store(&dir.path().join("anna"), s.anna),
        store(&dir.path().join("ben"), s.ben),
    );
    let a = put(&anna, b"equal bytes").await.unwrap();
    assert!(
        matches!(ben.stat_by_ref(a.file_ref()).await, Err(Error::NotFound(_))),
        "a stranger's blob is NotFound, never Forbidden (M-a)"
    );
    assert!(matches!(
        ben.open_by_ref(a.file_ref(), &Ctl::none()).await,
        Err(Error::NotFound(_))
    ));
    put(&ben, b"equal bytes").await.unwrap();
    assert_eq!(files_below(&dir.path().join("anna").join("blobs")), 1);
    assert_eq!(
        files_below(&dir.path().join("ben").join("blobs")),
        1,
        "no dedupe across owners"
    );
}

#[tokio::test]
async fn a_root_of_one_owner_is_refused_to_another() {
    let dir = tempfile::tempdir().unwrap();
    let s = sample();
    let _anna = store(dir.path(), s.anna.clone());
    assert!(
        LocalBlobs::open(
            dir.path(),
            s.ben,
            BlobLimits {
                max_bytes: ByteCount::new(MAX)
            }
        )
        .is_err(),
        "one root, one owner (the contract: a multi-person root is Unsupported)"
    );
    assert!(
        LocalBlobs::open(
            dir.path(),
            s.anna,
            BlobLimits {
                max_bytes: ByteCount::new(MAX)
            }
        )
        .is_ok(),
        "the owner opens it again"
    );
}

#[tokio::test]
async fn an_unknown_reference_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let facts = put(&b, b"x").await.unwrap();
    let mut other = facts.file_ref().clone();
    other.sha256 = sha(b"never stored");
    assert!(matches!(
        b.stat_by_ref(&other).await,
        Err(Error::NotFound(_))
    ));
    assert!(matches!(
        b.open_by_ref(&other, &Ctl::none()).await,
        Err(Error::NotFound(_))
    ));
}

#[tokio::test]
async fn bytes_over_the_limit_are_refused_while_streaming_and_leave_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let too_big = vec![1_u8; usize::try_from(MAX).unwrap() + 1];
    assert!(matches!(put(&b, &too_big).await, Err(Error::TooLarge)));
    assert_eq!(files_below(&dir.path().join("blobs")), 0);
    assert_eq!(
        files_below(&dir.path().join("staging")),
        0,
        "no staging file stays (M-c)"
    );
}

#[tokio::test]
async fn a_declared_size_over_the_limit_is_refused_before_the_first_read() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let declared = opts().declaring(ByteCount::new(MAX + 1));
    let got = b.store_blob(&mut NeverRead, &declared, &Ctl::none()).await;
    assert!(matches!(got, Err(Error::TooLarge)));
}

#[tokio::test]
async fn a_source_that_fails_leaves_no_blob_and_no_staging_file() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let got = b
        .store_blob(&mut Breaks(false), &opts(), &Ctl::none())
        .await;
    assert!(matches!(got, Err(Error::BackendFailed(_))));
    assert_eq!(files_below(&dir.path().join("blobs")), 0);
    assert_eq!(files_below(&dir.path().join("staging")), 0);
}

#[tokio::test]
async fn a_source_that_delivers_more_than_it_declared_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let lying = opts().declaring(ByteCount::new(10));
    let got = b
        .store_blob(&mut MemSource::from(vec![9; 50]), &lying, &Ctl::none())
        .await;
    assert!(
        matches!(
            got,
            Err(Error::TooLarge | Error::BackendFailed(_) | Error::Invalid(_))
        ),
        "a lie about the size is refused with a word of its own, not `Unsupported`"
    );
    assert_eq!(files_below(&dir.path().join("blobs")), 0);
}

#[tokio::test]
async fn a_blob_that_was_changed_on_disk_is_never_handed_out() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let facts = put(&b, b"original").await.unwrap();
    let path = find_blob(&dir.path().join("blobs")).expect("one blob file");
    std::fs::write(&path, b"tampered").unwrap();
    let blob = b.open_by_ref(facts.file_ref(), &Ctl::none()).await;
    let read = match blob {
        Ok(blob) => blob.read(0, 8).await,
        Err(e) => Err(e),
    };
    assert!(
        matches!(read, Err(Error::BackendFailed(_))),
        "the sha256 is checked while reading"
    );
}

fn find_blob(dir: &Path) -> Option<std::path::PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_blob(&p) {
                return Some(f);
            }
        } else {
            return Some(p);
        }
    }
    None
}

#[tokio::test]
async fn the_path_words_are_unsupported() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    assert!(
        matches!(b.roots().await, Err(Error::Unsupported { .. })),
        "a blob store has no tree"
    );
}

#[tokio::test]
async fn storing_equal_bytes_again_repairs_a_damaged_file_instead_of_keeping_it() {
    let dir = tempfile::tempdir().unwrap();
    let b = store(dir.path(), sample().anna);
    let facts = put(&b, b"good bytes").await.unwrap();
    let path = find_blob(&dir.path().join("blobs")).expect("one blob file");
    std::fs::write(&path, b"damaged").unwrap();
    put(&b, b"good bytes").await.unwrap();
    let blob = b
        .open_by_ref(facts.file_ref(), &Ctl::none())
        .await
        .expect("the damaged file was replaced");
    assert_eq!(blob.read(0, 10).await.unwrap(), b"good bytes");
}
