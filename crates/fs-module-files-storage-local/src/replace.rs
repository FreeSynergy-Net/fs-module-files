//! Replacing the content of a file by its id against an expected revision (ADR 0070, addendum 2026-12-23).
//!
//! Pattern: Unit of work with compare-and-swap – the new bytes are staged and synced first; under one lock the CURRENT revision (the sha256 of the
//! file on the disk, never the size-and-time cache) is compared with the one the asker read; only when they are equal the staged file is renamed
//! over the old one in one step. A failed, refused or cancelled call leaves the old bytes, the old revision and no stage file.
//!
//! Limits, said here on purpose: the whole-file digest is computed while both locks are held, so a very large file blocks the other writes of the
//! root meanwhile (the size cap of the content command bounds it); extended attributes and ACLs of the old file are not copied; a file with more
//! than one hard link is refused (the rename would detach it from its other names); a stage folder on another file system than the file (a
//! separately mounted sub-folder) ends in a clear refusal, never in a half swap; the folder of the file is synced after the rename (a failure of that
//! sync is not reported: the swap is done).

use crate::checksum::digest;
use crate::error::from_io;
use crate::relpath::RelPath;
use crate::store::LocalFolder;
use fs_kernel_storage::{
    ByteSource, ChangeKind, Ctl, Entry, EntryId, Error, Kind, Result, Revision,
};
use fs_kernel_types::Problem;
use std::fmt::Write as _;
use std::sync::atomic::Ordering;

/// The name of the lock file inside the stage folder.
const LOCK_FILE: &str = "replace.lock";

fn hex(sha: [u8; 32]) -> String {
    sha.iter().fold(String::new(), |mut text, b| {
        let _ = write!(text, "{b:02x}");
        text
    })
}

/// What a failed rename of the stage file over the old file is called: a stage on another file system gets its own clear refusal.
fn rename_error(e: &std::io::Error, id: &EntryId) -> Error {
    if e.kind() == std::io::ErrorKind::CrossesDevices {
        Error::BackendFailed(
            "storage.replace.stage-on-another-filesystem: the file lies on another file system than the stage folder".to_owned(),
        )
    } else {
        from_io(e, id)
    }
}

impl LocalFolder {
    /// The file `id` must be a live file: a link is never followed, a folder is no file.
    fn replaceable(&self, id: &EntryId) -> Result<RelPath> {
        let st = self.lock();
        let rec = self.live_record(&st, id)?;
        match self.disk.meta(&rec.path).map_err(|e| from_io(&e, id))?.kind {
            Kind::File => Ok(rec.path),
            Kind::Link => Err(Error::LinkNotFollowed(id.clone())),
            _ => Err(Error::Invalid(vec![Problem {
                field: "id".into(),
                reason: "not-a-file".into(),
            }])),
        }
    }

    pub(crate) async fn do_replace(
        &self,
        id: &EntryId,
        expect: &Revision,
        src: &mut dyn ByteSource,
        ctl: &Ctl,
    ) -> Result<Entry> {
        ctl.check()?;
        self.replaceable(id)?;
        let stage = self.stage_dir.join(&format!(
            "r{}-{}",
            std::process::id(),
            self.stage_seq.fetch_add(1, Ordering::Relaxed)
        ));
        let sha = match self.fill_stage(&stage, src, ctl).await {
            Ok(sha) => sha,
            Err(e) => {
                let _ = self.disk.remove_tree(&stage);
                return Err(e);
            }
        };
        let done = self.swap_stage(&stage, id, expect, sha);
        if done.is_err() {
            let _ = self.disk.remove_tree(&stage);
        }
        done
    }

    fn swap_stage(
        &self,
        stage: &RelPath,
        id: &EntryId,
        expect: &Revision,
        sha: [u8; 32],
    ) -> Result<Entry> {
        // the process lock first, then the state lock; both are held until the rename is done
        let _process = self
            .disk
            .lock_exclusive(&self.stage_dir.join(LOCK_FILE))
            .map_err(|e| crate::error::backend(&e))?;
        let mut st = self.lock();
        let path = {
            let rec = self.live_record(&st, id)?;
            rec.path
        };
        if self.disk.meta(&path).map_err(|e| from_io(&e, id))?.kind != Kind::File {
            return Err(Error::LinkNotFollowed(id.clone()));
        }
        // ONE handle for every question below: open without following a link, the kind judged by fstat on the handle (a path swapped for
        // a link after the check above is refused here, never read)
        let mut handle = self
            .disk
            .open_file(&path)
            .map_err(|e| crate::disk::open_error(&e, id))?;
        // a file of someone else inside the root (copied in, extracted from an archive) is not ours to rewrite
        if !crate::disk::owned_by_this_user(&handle).map_err(|e| from_io(&e, id))? {
            return Err(Error::Forbidden {
                capability: "storage.replace.foreign-owner".to_owned(),
            });
        }
        let current = hex(digest(&mut handle).map_err(|e| crate::error::backend(&e))?);
        if current != expect.as_str() {
            return Err(Error::RevisionConflict {
                current: Revision::new(&current)?,
            });
        }
        // the rename would detach the file from its other names: not ours to do
        if crate::disk::link_count(&handle).map_err(|e| from_io(&e, id))? > 1 {
            return Err(Error::Forbidden {
                capability: "storage.replace.hard-linked".to_owned(),
            });
        }
        self.disk
            .copy_permissions_of(&handle, stage)
            .map_err(|e| from_io(&e, id))?;
        self.disk
            .rename(stage, &path)
            .map_err(|e| rename_error(&e, id))?;
        let _ = self.disk.sync_parent(&path);
        let meta = self.disk.meta(&path).map_err(|e| from_io(&e, id))?;
        st.sums.put(id.as_str(), (meta.len, meta.modified_ms), sha);
        let entry = self.build(&mut st, id, meta);
        st.note(id, ChangeKind::Updated);
        let _ = self.persist(&st);
        Ok(entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_on_another_file_system_is_a_clear_refusal() {
        let id = EntryId("x".to_owned());
        let e = std::io::Error::from(std::io::ErrorKind::CrossesDevices);
        match rename_error(&e, &id) {
            Error::BackendFailed(m) => {
                assert!(m.starts_with("storage.replace.stage-on-another-filesystem"));
            }
            other => panic!("{other:?}"),
        }
    }
}
