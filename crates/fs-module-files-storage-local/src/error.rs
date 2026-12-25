//! From the disk's errors to the contract's errors.
//!
//! Pattern: Adapter (error translation) – the one place that decides what an `io::Error` means to a caller.

use fs_kernel_storage::{EntryId, Error};
use std::io::{self, ErrorKind};

/// What the confinement says when a path would leave the root.
const CONFINEMENT: &str = "storage.confinement";

/// The contract's error for an I/O error about `id`.
#[must_use]
pub fn from_io(e: &io::Error, id: &EntryId) -> Error {
    match e.kind() {
        ErrorKind::NotFound => Error::NotFound(id.clone()),
        ErrorKind::PermissionDenied => Error::Forbidden {
            capability: CONFINEMENT.to_owned(),
        },
        ErrorKind::Interrupted => Error::Cancelled,
        _ => Error::BackendFailed(e.to_string()),
    }
}

/// An I/O error that belongs to no single entry.
#[must_use]
pub fn backend(e: &io::Error) -> Error {
    Error::BackendFailed(e.to_string())
}
