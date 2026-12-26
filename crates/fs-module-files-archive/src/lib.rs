//! `fs-module-files-archive`: how a program names the files it writes and bundles them, without any I/O.
//!
//! Pattern: Value Object (the name); pure, so what is written and where stays with the caller (`create_new_private` of
//! `fs-module-files-storage-local` makes the file).

pub mod naming;

pub use naming::{MAX_SLUG_LEN, compact_stamp, file_name, is_safe_name, slug};
