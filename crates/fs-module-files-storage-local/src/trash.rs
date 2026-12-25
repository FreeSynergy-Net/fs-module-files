//! The trash: delete into it, delete for good, restore.
//!
//! Pattern: Memento (the trash keeps the old name and place) – a trashed tree is moved whole into the hidden folder
//! under its id, so nothing is copied and restore is one rename.

use crate::error::from_io;
use crate::record::TrashInfo;
use crate::store::LocalFolder;
use fs_kernel_storage::{ChangeKind, Delete, Entry, EntryId, Error, Kind, OnConflict, Result};

impl LocalFolder {
    pub(crate) fn do_delete(&self, id: &EntryId, how: Delete) -> Result<()> {
        let mut st = self.lock();
        let rec = self.record(&st, id)?;
        match how {
            Delete::Trash => {
                if !self.is_live(&rec.path) {
                    return Err(Error::Unsupported {
                        capability: "storage.trash-trashed".to_owned(),
                    });
                }
                let info = TrashInfo {
                    name: rec.path.name().to_owned(),
                    from: rec.path.clone(),
                };
                let to = self.trash_dir.join(id.as_str());
                let key = id.clone();
                self.relocate(&mut st, &rec.path, &to, move |index| {
                    if let Some(r) = index.get_mut(&key) {
                        r.trash = Some(info);
                    }
                })?;
                st.note(id, ChangeKind::Trashed);
            }
            Delete::Purge => {
                self.disk
                    .remove_tree(&rec.path)
                    .map_err(|e| from_io(&e, id))?;
                st.index.forget_tree(&rec.path);
                let _ = self.persist(&st);
                st.note(id, ChangeKind::Purged);
            }
        }
        Ok(())
    }

    pub(crate) fn do_restore(
        &self,
        id: &EntryId,
        to: Option<&EntryId>,
        on: OnConflict,
    ) -> Result<Entry> {
        let mut st = self.lock();
        let rec = self.record(&st, id)?;
        let Some(info) = rec.trash.clone() else {
            return Err(Error::NotFound(id.clone()));
        };
        let dir = if let Some(t) = to {
            self.live_folder(&st, t)?
        } else {
            // Back to the old place; when that folder is gone, to "My files".
            let old = info.from.parent();
            if self.disk.meta(&old).is_ok_and(|m| m.kind == Kind::Folder) {
                old
            } else {
                crate::relpath::RelPath::root()
            }
        };
        let name = self.free_name(&dir, &info.name, on)?;
        let target = dir.join(&name);
        let key = id.clone();
        self.relocate(&mut st, &rec.path, &target, move |index| {
            if let Some(r) = index.get_mut(&key) {
                r.trash = None;
            }
        })?;
        st.note(id, ChangeKind::Restored);
        self.entry_at(&mut st, &target)
    }
}
