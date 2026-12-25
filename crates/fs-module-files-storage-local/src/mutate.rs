//! Changing the tree: create a folder, rename, move, copy.
//!
//! Pattern: Template method (resolve, pick a free name, change the disk, change the index, log it).

use crate::error::{backend, from_io};
use crate::store::LocalFolder;
use fs_kernel_storage::{
    ChangeKind, Ctl, Entry, EntryId, EntryName, Error, Kind, OnConflict, Result,
};

impl LocalFolder {
    pub(crate) fn do_create(
        &self,
        at: &EntryId,
        name: &EntryName,
        kind: Kind,
        on: OnConflict,
    ) -> Result<Entry> {
        if kind != Kind::Folder {
            return Err(Error::Unsupported {
                capability: "storage.create.kind".to_owned(),
            });
        }
        let mut st = self.lock();
        let dir = self.live_folder(&st, at)?;
        let name = self.free_name(&dir, name.as_str(), on)?;
        let path = dir.join(&name);
        self.disk.mkdir_all(&path).map_err(|e| backend(&e))?;
        let entry = self.entry_at(&mut st, &path)?;
        st.note(&entry.id, ChangeKind::Created);
        let _ = self.persist(&st);
        Ok(entry)
    }

    pub(crate) fn do_rename(
        &self,
        id: &EntryId,
        name: &EntryName,
        on: OnConflict,
    ) -> Result<Entry> {
        let mut st = self.lock();
        let rec = self.live_record(&st, id)?;
        if rec.path.name() == name.as_str() {
            return self.entry_at(&mut st, &rec.path);
        }
        let parent = rec.path.parent();
        let name = self.free_name(&parent, name.as_str(), on)?;
        let to = parent.join(&name);
        self.relocate(&mut st, &rec.path, &to, |_| {})?;
        st.note(id, ChangeKind::Updated);
        self.entry_at(&mut st, &to)
    }

    pub(crate) fn do_move(&self, id: &EntryId, to: &EntryId, on: OnConflict) -> Result<Entry> {
        let mut st = self.lock();
        let rec = self.live_record(&st, id)?;
        let dest = self.live_folder(&st, to)?;
        if dest.is_within(&rec.path) {
            return Err(Error::Cycle(id.clone()));
        }
        if dest == rec.path.parent() {
            return self.entry_at(&mut st, &rec.path);
        }
        let name = self.free_name(&dest, rec.path.name(), on)?;
        let target = dest.join(&name);
        self.relocate(&mut st, &rec.path, &target, |_| {})?;
        st.note(id, ChangeKind::Moved);
        self.entry_at(&mut st, &target)
    }

    pub(crate) fn do_copy(
        &self,
        id: &EntryId,
        to: &EntryId,
        on: OnConflict,
        ctl: &Ctl,
    ) -> Result<Entry> {
        ctl.check()?;
        let mut st = self.lock();
        let rec = self.live_record(&st, id)?;
        let meta = self.disk.meta(&rec.path).map_err(|e| from_io(&e, id))?;
        if meta.kind == Kind::Link {
            return Err(Error::Unsupported {
                capability: "storage.copy.link".to_owned(),
            });
        }
        let dest = self.live_folder(&st, to)?;
        if dest.is_within(&rec.path) {
            return Err(Error::Cycle(id.clone()));
        }
        let name = self.free_name(&dest, rec.path.name(), on)?;
        let target = dest.join(&name);
        if let Err(e) = self.disk.copy_tree(&rec.path, &target, ctl) {
            let _ = self.disk.remove_tree(&target);
            return Err(from_io(&e, id));
        }
        let entry = self.entry_at(&mut st, &target)?;
        st.note(&entry.id, ChangeKind::Created);
        let _ = self.persist(&st);
        Ok(entry)
    }
}
