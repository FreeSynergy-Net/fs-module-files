//! The media type and the picture size of a blob come from its BYTES, never from the caller's claim (C5's rows B-5, R-4).
//!
//! Pattern: Conformance kit (rows over `store_blob` + `stat_by_ref`, the sniffers of `LocalBlobs`).

use std::time::Duration;

use fs_kernel_storage::{BlobOpts, ByteCount, Ctl, MediaType, MemSource, StorageProvider, sample};
use fs_module_files_storage_blobs::{BlobLimits, LocalBlobs};

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut b = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&width.to_be_bytes());
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    b
}

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00];
    b.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 8]);
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&width.to_be_bytes());
    b.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    b
}

async fn facts_of(bytes: Vec<u8>, claimed: Option<&str>) -> fs_kernel_storage::StorageFacts {
    let dir = tempfile::tempdir().unwrap();
    let b = LocalBlobs::open(
        dir.path(),
        sample().anna,
        BlobLimits {
            max_bytes: ByteCount::new(4096),
        },
    )
    .unwrap();
    let mut opts = BlobOpts::new(
        ByteCount::new(4096),
        Duration::from_secs(5),
        Duration::from_secs(30),
    );
    if let Some(c) = claimed {
        opts = opts.claiming(MediaType::new(c).unwrap());
    }
    let stored = b
        .store_blob(&mut MemSource::from(bytes), &opts, &Ctl::none())
        .await
        .unwrap();
    assert_eq!(
        b.stat_by_ref(stored.file_ref()).await.unwrap(),
        stored,
        "stat answers the same facts as the store"
    );
    stored
}

#[tokio::test]
async fn a_png_is_a_png_with_its_size_whatever_the_caller_claims() {
    let facts = facts_of(png(640, 480), Some("image/jpeg")).await;
    assert_eq!(facts.media_type().as_str(), "image/png");
    let image = facts.image().expect("the size comes from the header");
    assert_eq!((image.width(), image.height()), (640, 480));
}

#[tokio::test]
async fn a_jpeg_is_a_jpeg_with_its_size() {
    let facts = facts_of(jpeg(300, 200), None).await;
    assert_eq!(facts.media_type().as_str(), "image/jpeg");
    let image = facts.image().unwrap();
    assert_eq!((image.width(), image.height()), (300, 200));
}

#[tokio::test]
async fn a_glb_is_a_model_and_an_elf_is_not_an_image() {
    let glb = facts_of(b"glTF\x02\x00\x00\x00rest".to_vec(), Some("image/png")).await;
    assert_eq!(glb.media_type().as_str(), "model/gltf-binary");
    assert!(glb.image().is_none());
    let elf = facts_of(b"\x7fELF\x02\x01\x01\x00more".to_vec(), Some("image/png")).await;
    assert_eq!(
        elf.media_type().as_str(),
        "application/octet-stream",
        "the claim is never used"
    );
    assert!(elf.image().is_none());
}

#[tokio::test]
async fn a_cut_header_is_a_picture_without_a_size_never_a_wrong_one() {
    let mut cut = png(10, 10);
    cut.truncate(14);
    let facts = facts_of(cut, None).await;
    assert_eq!(facts.media_type().as_str(), "image/png");
    assert!(facts.image().is_none());
}

#[tokio::test]
async fn a_jpeg_cut_inside_a_marker_is_a_jpeg_without_a_size() {
    let facts = facts_of(vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00], None).await;
    assert_eq!(
        facts.media_type().as_str(),
        "image/jpeg",
        "never labelled as unknown bytes"
    );
    assert!(facts.image().is_none());
}

#[tokio::test]
async fn a_jpeg_with_fill_bytes_or_a_marker_without_a_length_is_a_jpeg_without_a_size() {
    for head in [
        vec![0xFF, 0xD8, 0xFF, 0xFF, 0xFF, 0xFF],
        vec![0xFF, 0xD8, 0xFF, 0xE0],
        vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x00, 0x00],
    ] {
        let facts = facts_of(head, None).await;
        assert_eq!(facts.media_type().as_str(), "image/jpeg");
        assert!(facts.image().is_none());
    }
}
