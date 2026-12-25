//! Writing a file: stream into a staging file, then put it in place in one rename.
//!
//! Pattern: Unit of work (stage, then commit) – a failed or cancelled write leaves nothing behind, and a name is never
//! replaced.

use crate::checksum::file_ref;
use crate::error::{backend, from_io};
use crate::relpath::RelPath;
use crate::store::LocalFolder;
use fs_kernel_storage::{
    ByteSource, ChangeKind, Ctl, Entry, EntryId, EntryName, Result, WriteOpts,
};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::sync::atomic::Ordering;

/// Size of one chunk asked from the source.
const CHUNK: usize = 64 * 1024;

impl LocalFolder {
    pub(crate) async fn do_write(
        &self,
        at: &EntryId,
        name: &EntryName,
        src: &mut dyn ByteSource,
        o: WriteOpts,
        ctl: &Ctl,
    ) -> Result<Entry> {
        ctl.check()?;
        self.live_folder(&self.lock(), at)?;
        let stage = self.stage_dir.join(&format!(
            "w{}-{}",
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
        let done = self.commit_stage(&stage, at, name, &o, sha);
        if done.is_err() {
            let _ = self.disk.remove_tree(&stage);
        }
        done
    }

    pub(crate) async fn fill_stage(
        &self,
        stage: &RelPath,
        src: &mut dyn ByteSource,
        ctl: &Ctl,
    ) -> Result<[u8; 32]> {
        let mut file = self.disk.create_new(stage).map_err(|e| backend(&e))?;
        let mut hash = Sha256::new();
        loop {
            ctl.check()?;
            let chunk = src.next(CHUNK).await?;
            if chunk.is_empty() {
                break;
            }
            hash.update(&chunk);
            file.write_all(&chunk).map_err(|e| backend(&e))?;
        }
        file.sync_all().map_err(|e| backend(&e))?;
        Ok(hash.finalize().into())
    }

    fn commit_stage(
        &self,
        stage: &RelPath,
        at: &EntryId,
        name: &EntryName,
        o: &WriteOpts,
        sha: [u8; 32],
    ) -> Result<Entry> {
        let mut st = self.lock();
        let dir = self.live_folder(&st, at)?;
        let name = self.free_name(&dir, name.as_str(), o.on_conflict)?;
        let path = dir.join(&name);
        self.disk
            .rename(stage, &path)
            .map_err(|e| from_io(&e, at))?;
        let id = st.index.id_for(&path);
        if let Some(r) = st.index.get_mut(&id) {
            r.generator = o.generator.as_ref().map(ToString::to_string);
        }
        let meta = self.disk.meta(&path).map_err(|e| from_io(&e, &id))?;
        st.sums.put(id.as_str(), (meta.len, meta.modified_ms), sha);
        let mut entry = self.build(&mut st, &id, meta);
        // A file over the checksum limit still has the checksum we just made while writing it.
        entry.file_ref = entry.file_ref.or_else(|| {
            file_ref(
                sha,
                entry
                    .media_type
                    .as_ref()
                    .map_or("application/octet-stream", |m| &m.0),
            )
        });
        st.note(&id, ChangeKind::Created);
        let _ = self.persist(&st);
        Ok(entry)
    }
}
