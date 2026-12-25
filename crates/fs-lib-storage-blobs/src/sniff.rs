//! What the bytes are: the media type and a picture's size, read from the first bytes. The caller's claim is never used.
//!
//! Pattern: Chain of Responsibility (one small sniffer per format, the first that knows the header answers; no match is `application/octet-stream`).

use fs_kernel_storage::{ImageSize, MediaType};

/// How much of a blob's start the sniffers look at.
pub(crate) const HEAD: usize = 64 * 1024;

const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// The media type of the bytes and, for a picture whose header says it, its size.
pub(crate) fn sniff(head: &[u8]) -> (MediaType, Option<ImageSize>) {
    let (name, size) = png(head)
        .or_else(|| jpeg(head))
        .or_else(|| {
            head.starts_with(b"glTF")
                .then_some(("model/gltf-binary", None))
        })
        .unwrap_or(("application/octet-stream", None));
    (
        MediaType::new(name).unwrap_or_else(|| MediaType(name.to_owned())),
        size,
    )
}

fn be32(b: &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(..4)?.try_into().ok()?))
}

fn be16(b: &[u8]) -> Option<u32> {
    Some(u32::from(u16::from_be_bytes(b.get(..2)?.try_into().ok()?)))
}

fn png(head: &[u8]) -> Option<(&'static str, Option<ImageSize>)> {
    head.starts_with(PNG).then(|| {
        let size = (head.get(12..16) == Some(b"IHDR"))
            .then(|| ImageSize::new(be32(head.get(16..)?)?, be32(head.get(20..)?)?))
            .flatten();
        ("image/png", size)
    })
}

fn jpeg(head: &[u8]) -> Option<(&'static str, Option<ImageSize>)> {
    if !head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return None;
    }
    // A JPEG whose head ends inside a marker is still a JPEG, only without a size (never a wrong one, never "unknown bytes").
    Some(("image/jpeg", jpeg_size(head)))
}

fn jpeg_size(head: &[u8]) -> Option<ImageSize> {
    let mut at = 2;
    while let (Some(0xFF), Some(&marker)) = (head.get(at), head.get(at + 1)) {
        let len = usize::try_from(be16(head.get(at + 2..)?)?).ok()?;
        if (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker) {
            return ImageSize::new(be16(head.get(at + 7..)?)?, be16(head.get(at + 5..)?)?);
        }
        at += 2 + len;
    }
    None
}
