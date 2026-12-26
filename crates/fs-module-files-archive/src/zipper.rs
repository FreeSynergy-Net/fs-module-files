//! ZIP bundling: only the parts named in the list, relative plain names, fixed timestamps.
//!
//! Pattern: Adapter – the `zip` crate behind one function over a list; the same list gives the same bytes.

use std::collections::BTreeSet;
use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::naming::is_safe_name;

/// One file of the bundle: its name inside the archive and its bytes.
#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Why a bundle was not made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleError {
    /// A name is not one safe plain component (a path, an absolute path, `..`, a hidden or odd name).
    UnsafeName(String),
    /// Two parts have the same name, or names that differ only in case (they collide on a case-insensitive disk).
    Duplicate(String),
    /// The list is empty.
    Empty,
    /// The `zip` crate said no (the text it gave).
    Zip(String),
}

impl std::fmt::Display for BundleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsafeName(n) => write!(f, "unsafe name in the list: {n:?}"),
            Self::Duplicate(n) => write!(f, "the name is in the list twice: {n:?}"),
            Self::Empty => write!(f, "nothing to bundle"),
            Self::Zip(e) => write!(f, "zip: {e}"),
        }
    }
}

impl std::error::Error for BundleError {}

fn zip_error(e: &zip::result::ZipError) -> BundleError {
    BundleError::Zip(e.to_string())
}

/// Builds the ZIP in memory. The parts are written sorted by name, every entry has the timestamp 1980-01-01 and mode 0644, so the same
/// list gives identical bytes. Every name must pass [`is_safe_name`]; a duplicate or an empty list is refused. Nothing outside the list goes in.
///
/// # Errors
/// [`BundleError`]: the first unsafe name, the first duplicate, an empty list, or what the `zip` crate says.
pub fn bundle(parts: &[Part]) -> Result<Vec<u8>, BundleError> {
    if parts.is_empty() {
        return Err(BundleError::Empty);
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for p in parts {
        if !is_safe_name(&p.name) {
            return Err(BundleError::UnsafeName(p.name.clone()));
        }
        if !seen.insert(p.name.to_ascii_lowercase()) {
            return Err(BundleError::Duplicate(p.name.clone()));
        }
    }
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default())
        .unix_permissions(0o644);
    let mut sorted: Vec<&Part> = parts.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for p in sorted {
        zip.start_file(p.name.as_str(), options)
            .map_err(|e| zip_error(&e))?;
        zip.write_all(&p.bytes)
            .map_err(|e| BundleError::Zip(e.to_string()))?;
    }
    Ok(zip.finish().map_err(|e| zip_error(&e))?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read as _;

    fn part(name: &str, bytes: &[u8]) -> Part {
        Part {
            name: name.to_owned(),
            bytes: bytes.to_vec(),
        }
    }

    #[test]
    fn the_same_list_gives_the_same_bytes_in_any_order() {
        let a = bundle(&[part("b.png", b"2"), part("a.png", b"1")]).expect("zip");
        let b = bundle(&[part("a.png", b"1"), part("b.png", b"2")]).expect("zip");
        assert_eq!(a, b);
    }

    #[test]
    fn the_entries_hold_the_bytes_under_their_names() {
        let bytes = bundle(&[part("a.png", b"one"), part("b.png", b"two")]).expect("zip");
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("read");
        assert_eq!(archive.len(), 2);
        let mut text = String::new();
        archive
            .by_name("b.png")
            .expect("entry")
            .read_to_string(&mut text)
            .expect("read");
        assert_eq!(text, "two");
    }

    #[test]
    fn a_duplicate_name_is_refused() {
        let e = bundle(&[part("a.png", b"1"), part("a.png", b"2")]).expect_err("duplicate");
        assert_eq!(e, BundleError::Duplicate("a.png".to_owned()));
    }

    #[test]
    fn an_absolute_path_a_parent_path_and_a_nested_path_are_refused() {
        for bad in [
            "/etc/passwd",
            "../a.png",
            "dir/a.png",
            "..",
            "C:\\a.png",
            ".hidden",
        ] {
            let e = bundle(&[part(bad, b"x")]).expect_err(bad);
            assert_eq!(e, BundleError::UnsafeName(bad.to_owned()), "{bad:?}");
        }
    }

    #[test]
    fn names_that_differ_only_in_case_are_a_duplicate() {
        let e = bundle(&[part("A.png", b"1"), part("a.PNG", b"2")]).expect_err("case");
        assert_eq!(e, BundleError::Duplicate("a.PNG".to_owned()));
    }

    #[test]
    fn an_empty_list_is_refused() {
        assert_eq!(bundle(&[]).expect_err("empty"), BundleError::Empty);
    }
}
