//! The bytes of an opened file.
//!
//! Pattern: Port (implementation) – range reads of one open file; a read never answers more than `MAX_READ`.

use async_trait::async_trait;
use cap_std::fs::File;
use fs_kernel_storage::{Blob, Entry, Error, MAX_READ, Result};
use std::io::{Read, Seek, SeekFrom};
use std::sync::{Mutex, PoisonError};

/// An open file with the entry it was opened as.
#[derive(Debug)]
pub struct FileBlob {
    entry: Entry,
    file: Mutex<File>,
}

impl FileBlob {
    /// Wrap an open file.
    #[must_use]
    pub fn new(entry: Entry, file: File) -> Self {
        Self {
            entry,
            file: Mutex::new(file),
        }
    }
}

#[async_trait]
impl Blob for FileBlob {
    fn entry(&self) -> &Entry {
        &self.entry
    }

    async fn read(&self, offset: u64, length: u64) -> Result<Vec<u8>> {
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        let backend = |e: std::io::Error| Error::BackendFailed(e.to_string());
        // Behind the end (or at it) the answer is empty; a seek to a huge offset would fail instead.
        if offset >= file.metadata().map_err(backend)?.len() {
            return Ok(Vec::new());
        }
        file.seek(SeekFrom::Start(offset)).map_err(backend)?;
        let mut out = Vec::new();
        file.by_ref()
            .take(length.min(MAX_READ))
            .read_to_end(&mut out)
            .map_err(backend)?;
        Ok(out)
    }
}
