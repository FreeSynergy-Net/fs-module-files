//! Bytes by content and by reference: `store_blob`, `stat_by_ref`, `open_by_ref` of a local folder (F5b).
//!
//! Pattern: Scenario tests on a temporary folder. Ported from the first local implementation of the seam (a branch that is not folded):
//! the rows run against the DELEGATING folder, whose blob store is the one crate `fs-module-files-storage-blobs` (its own rows are in that crate).

use fs_kernel_storage::{
    BlobOpts, ByteCount, ByteSource, Ctl, EntryId, Error, MemSource, StorageProvider, sample,
};
use fs_kernel_types::{BasicValue, FileRef, MediaType, Reference};
use fs_module_files_storage_blobs::{BlobLimits, LocalBlobs};
use fs_module_files_storage_local::{LocalConfig, LocalFolder};
use sha2::{Digest, Sha256};
use std::time::Duration;

/// A 2 x 3 PNG header followed by nothing: enough for a type and a size, no decode.
const PNG_2X3: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0, 0,
    2, 0, 0, 0, 3, 8, 6, 0, 0, 0, 0, 0, 0, 0,
];

/// The shown folder is `root/shown`, the blob store of the person is `root/blobs` (a folder of the module's own data, never inside the shown one).
fn open(root: &std::path::Path, anna: bool) -> LocalFolder {
    let s = sample();
    let who = if anna { s.anna } else { s.fremd };
    let blobs = LocalBlobs::open(
        &root.join("blobs"),
        who.clone(),
        BlobLimits {
            max_bytes: ByteCount::new(1 << 20),
        },
    )
    .expect("blobs");
    LocalFolder::open(LocalConfig::new(root.join("shown"), who))
        .expect("open")
        .with_blobs(blobs)
}

fn opts(max: u64) -> BlobOpts {
    BlobOpts::new(
        ByteCount::new(max),
        Duration::from_secs(5),
        Duration::from_secs(30),
    )
}

fn file_ref_of(bytes: &[u8]) -> FileRef {
    let sha: [u8; 32] = Sha256::digest(bytes).into();
    let hex = hex(&sha);
    FileRef {
        iri: Reference::parse(&format!("urn:sha256:{hex}")).expect("iri"),
        sha256: sha,
        media_type: MediaType("application/octet-stream".into()),
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// A source that gives some bytes and then fails.
struct Breaks(Vec<u8>);

#[async_trait::async_trait]
impl ByteSource for Breaks {
    async fn next(&mut self, _max: usize) -> fs_kernel_storage::Result<Vec<u8>> {
        if self.0.is_empty() {
            Err(Error::BackendFailed("the peer went away".into()))
        } else {
            Ok(std::mem::take(&mut self.0))
        }
    }
}

fn blob_files(root: &std::path::Path) -> usize {
    fn walk(p: &std::path::Path, n: &mut usize) {
        for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                walk(&e.path(), n);
            } else {
                *n += 1;
            }
        }
    }
    let mut n = 0;
    walk(root, &mut n);
    n
}

#[tokio::test]
async fn bytes_stored_by_content_come_back_by_reference_with_the_facts_of_the_bytes() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path(), true);
    let facts = p
        .store_blob(
            &mut MemSource::from(PNG_2X3.to_vec()),
            &opts(1024).claiming(MediaType("text/plain".into())),
            &Ctl::none(),
        )
        .await
        .expect("store");
    assert_eq!(
        facts.media_type().0,
        "image/png",
        "the type comes from the bytes, never from the claim"
    );
    let size = facts.image().expect("picture size");
    assert_eq!((size.width(), size.height()), (2, 3));
    assert_eq!(
        facts.file_ref().sha256.as_slice(),
        Sha256::digest(PNG_2X3).as_slice()
    );
    assert_eq!(p.stat_by_ref(facts.file_ref()).await.expect("stat"), facts);
    let blob = p
        .open_by_ref(facts.file_ref(), &Ctl::none())
        .await
        .expect("open");
    assert_eq!(blob.read(0, 4096).await.expect("read"), PNG_2X3);
}

#[tokio::test]
async fn the_same_bytes_again_answer_the_same_facts_and_store_nothing_twice() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path(), true);
    let first = p
        .store_blob(
            &mut MemSource::from(b"same bytes".to_vec()),
            &opts(1024),
            &Ctl::none(),
        )
        .await
        .expect("store");
    let before = blob_files(dir.path());
    let again = p
        .store_blob(
            &mut MemSource::from(b"same bytes".to_vec()),
            &opts(1024),
            &Ctl::none(),
        )
        .await
        .expect("store");
    assert_eq!(again, first);
    assert_eq!(
        blob_files(dir.path()),
        before,
        "no second copy, no staging left"
    );
}

#[tokio::test]
async fn another_person_cannot_use_the_store_and_cannot_find_the_blob() {
    let dir = tempfile::tempdir().expect("dir");
    let anna = open(dir.path(), true);
    let facts = anna
        .store_blob(
            &mut MemSource::from(b"private bytes".to_vec()),
            &opts(1024),
            &Ctl::none(),
        )
        .await
        .expect("store");
    // the same store root for another person: the owner file refuses it
    let refused = LocalBlobs::open(
        &dir.path().join("blobs"),
        sample().fremd,
        BlobLimits {
            max_bytes: ByteCount::new(1024),
        },
    );
    assert!(matches!(refused, Err(Error::Forbidden { .. })));
    // another person with a store of their own does not find it
    let other_dir = tempfile::tempdir().expect("dir");
    let other = open(other_dir.path(), false);
    assert!(matches!(
        other.stat_by_ref(facts.file_ref()).await,
        Err(Error::NotFound(_))
    ));
    assert!(matches!(
        other.open_by_ref(facts.file_ref(), &Ctl::none()).await,
        Err(Error::NotFound(_))
    ));
    assert!(matches!(
        anna.stat_by_ref(&file_ref_of(b"never stored")).await,
        Err(Error::NotFound(_))
    ));
}

#[tokio::test]
async fn without_a_blob_store_the_by_reference_words_stay_unsupported() {
    let dir = tempfile::tempdir().expect("dir");
    let plain = LocalFolder::open(LocalConfig::new(dir.path(), sample().anna)).expect("open");
    assert!(matches!(
        plain.stat_by_ref(&file_ref_of(b"x")).await,
        Err(Error::Unsupported { .. })
    ));
}

#[tokio::test]
async fn a_size_over_the_limit_and_a_failing_source_leave_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path(), true);
    let before = blob_files(dir.path());
    let big = p
        .store_blob(
            &mut MemSource::from(vec![7_u8; 100]),
            &opts(10),
            &Ctl::none(),
        )
        .await;
    assert!(matches!(big, Err(Error::TooLarge)));
    let broken = p
        .store_blob(&mut Breaks(b"half".to_vec()), &opts(1024), &Ctl::none())
        .await;
    assert!(matches!(broken, Err(Error::BackendFailed(_))));
    assert_eq!(blob_files(dir.path()), before, "no blob, no staged file");
}

#[tokio::test]
async fn bytes_that_are_no_picture_have_no_size_and_a_damaged_blob_is_refused_before_a_byte_is_read()
 {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path(), true);
    let facts = p
        .store_blob(
            &mut MemSource::from(b"plain words".to_vec()),
            &opts(1024),
            &Ctl::none(),
        )
        .await
        .expect("store");
    assert!(facts.image().is_none());
    // somebody changes the stored bytes on the disk
    let hex = hex(&facts.file_ref().sha256);
    let mut found = None;
    let mut stack = vec![dir.path().join("blobs")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().is_some_and(|n| n.to_string_lossy() == hex) {
                found = Some(path);
            }
        }
    }
    std::fs::write(found.expect("the blob file"), b"swapped").expect("damage");
    assert!(matches!(
        p.open_by_ref(facts.file_ref(), &Ctl::none()).await,
        Err(Error::BackendFailed(_))
    ));
}

#[tokio::test]
async fn the_hidden_space_never_shows_in_a_listing() {
    use fs_kernel_storage::PageReq;
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path(), true);
    p.store_blob(
        &mut MemSource::from(b"secret".to_vec()),
        &opts(1024),
        &Ctl::none(),
    )
    .await
    .expect("store");
    let mine = p.roots().await.expect("roots")[0].id.clone();
    let page = p.list(&mine, PageReq::first(100)).await.expect("list");
    assert!(
        page.items.is_empty(),
        "nothing the files module stored shows as a file: {:?}",
        page.items
    );
}

#[tokio::test]
async fn a_reference_whose_iri_and_hash_disagree_is_not_found() {
    let dir = tempfile::tempdir().expect("dir");
    let p = open(dir.path(), true);
    let facts = p
        .store_blob(
            &mut MemSource::from(b"x".to_vec()),
            &opts(1024),
            &Ctl::none(),
        )
        .await
        .expect("store");
    let mut lie = facts.file_ref().clone();
    lie.iri = Reference::parse(&format!("urn:sha256:{}", "0".repeat(64))).expect("iri");
    assert!(matches!(
        p.stat_by_ref(&lie).await,
        Err(Error::NotFound(EntryId(_)))
    ));
}
