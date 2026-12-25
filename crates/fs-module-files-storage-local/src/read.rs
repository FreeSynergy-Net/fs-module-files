//! Reading: roots, list, stat, open and the scope of a generator.
//!
//! Pattern: Template method (one flow: resolve, read the disk, build entries, sort and page).
//!
//! `list` reads the disk every time, so a file put in from outside shows up at once and gets its id the first time it
//! is seen: there is no separate rescan step.

use crate::blob::FileBlob;
use crate::error::from_io;
use crate::paging::{check_size, page_of};
use crate::place::Place;
use crate::relpath::RelPath;
use crate::store::{LocalFolder, MINE_ID, TRASH_ID};
use fs_kernel_storage::{
    Blob, Ctl, Entry, EntryId, Error, GeneratorName, Kind, PageReq, Result, Root, Sort,
};
use fs_kernel_types::Page;

impl LocalFolder {
    pub(crate) fn do_roots(&self) -> Vec<Root> {
        self.roots_of()
    }

    pub(crate) fn do_list(&self, at: &EntryId, req: &PageReq) -> Result<Page<Entry>> {
        check_size(req)?;
        let mut st = self.lock();
        let dir = match self.place(&st, at)? {
            Place::Trash => {
                let mut items = Vec::new();
                for id in st.index.trashed() {
                    if let Some(rec) = st.index.get(&id).cloned()
                        && let Ok(meta) = self.disk.meta(&rec.path)
                    {
                        items.push(self.build(&mut st, &id, meta));
                    }
                }
                return Ok(page_of(items, req));
            }
            Place::Mine => RelPath::root(),
            Place::Entry(r) => self.folder_path(at, &r.path)?,
        };
        let mut items = Vec::new();
        for (name, meta) in self.disk.children(&dir).map_err(|e| from_io(&e, at))? {
            if dir.as_str().is_empty() && name == self.cfg.hidden_dir {
                continue;
            }
            let id = st.index.id_for(&dir.join(&name));
            items.push(self.build(&mut st, &id, meta));
        }
        // Ids made for files put in from outside are saved; if that fails the ids last until the next start.
        let _ = self.persist(&st);
        Ok(page_of(items, req))
    }

    pub(crate) fn do_stat(&self, id: &EntryId) -> Result<Entry> {
        let mut st = self.lock();
        match self.place(&st, id)? {
            Place::Mine => Ok(self.root_entry(MINE_ID, &self.cfg.mine_name)),
            Place::Trash => Ok(self.root_entry(TRASH_ID, &self.cfg.trash_name)),
            Place::Entry(r) => {
                let meta = self.disk.meta(&r.path).map_err(|e| from_io(&e, id))?;
                Ok(self.build(&mut st, id, meta))
            }
        }
    }

    pub(crate) fn do_open(&self, id: &EntryId, ctl: &Ctl) -> Result<Box<dyn Blob>> {
        ctl.check()?;
        let mut st = self.lock();
        let Place::Entry(r) = self.place(&st, id)? else {
            return Err(Error::NotFound(id.clone()));
        };
        let meta = self.disk.meta(&r.path).map_err(|e| from_io(&e, id))?;
        match meta.kind {
            Kind::File => {}
            Kind::Link => return Err(Error::LinkNotFollowed(id.clone())),
            _ => return Err(Error::NotFound(id.clone())),
        }
        let entry = self.build(&mut st, id, meta);
        let file = self
            .disk
            .open_file(&r.path)
            .map_err(|e| crate::disk::open_error(&e, id))?;
        Ok(Box::new(FileBlob::new(entry, file)))
    }

    pub(crate) fn do_scope(&self, g: &GeneratorName, req: &PageReq) -> Result<Page<Entry>> {
        check_size(req)?;
        let mut st = self.lock();
        let mut items = Vec::new();
        for (id, path) in st.index.of_generator(&g.to_string()) {
            if !self.is_live(&path) {
                continue;
            }
            if let Ok(meta) = self.disk.meta(&path) {
                items.push(self.build(&mut st, &id, meta));
            }
        }
        // Newest first, as the contract says, whatever the request asked.
        let by_date = PageReq {
            sort: Sort::Modified,
            ..req.clone()
        };
        Ok(page_of(items, &by_date))
    }
}
