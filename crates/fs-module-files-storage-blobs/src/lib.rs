//! `fs-module-files-storage-blobs`: the content-addressed blob store behind the storage contract (`store_blob`, `open_by_ref`, `stat_by_ref`).
//!
//! Pattern: Strategy (one more `StorageProvider` kind beside the path provider `fs-module-files-storage-local`; it answers only the by-reference
//! words, everything path-shaped is `Unsupported`). One root serves ONE owner (the contract: a root that serves several persons answers
//! `Unsupported` to the by-reference words), so the owner scope of Advisor1's M-a is the root itself.
//!
//! Write: stage, hash while streaming, count against the limits, fsync, rename atomically. Read: the blob is verified against its digest at
//! open, then read by range. The media type and a picture's size are sniffed from the first bytes (`sniff.rs`; the claim is never used). Cards: verify lazily for large blobs,
//! `BlobLifecycle` (delete, refcount) when the trait has a head, stalled-read timeout needs the async clock of the host.

mod layout;
mod provider;
mod read;
mod sniff;
mod store;

pub use provider::{BlobLimits, CEILING, LocalBlobs};
