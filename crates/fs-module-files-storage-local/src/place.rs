//! What an id points at.
//!
//! Pattern: Resolver – the one place that turns an opaque id into a root or a record that really exists on disk.

use crate::record::Record;
use crate::relpath::RelPath;
use crate::store::{LocalFolder, MINE_ID, State, TRASH_ID};
use fs_kernel_storage::{EntryId, Error, Kind, Result};

/// The thing an id names.
#[derive(Debug)]
pub enum Place {
    /// "My files": the root folder.
    Mine,
    /// The trash.
    Trash,
    /// An entry that exists.
    Entry(Record),
}

impl LocalFolder {
    /// Resolve `id`; an id the index does not know, or whose file is gone, is `NotFound`.
    pub(crate) fn place(&self, st: &State, id: &EntryId) -> Result<Place> {
        match id.as_str() {
            MINE_ID => Ok(Place::Mine),
            TRASH_ID => Ok(Place::Trash),
            _ => {
                let rec = st
                    .index
                    .get(id)
                    .ok_or_else(|| Error::NotFound(id.clone()))?;
                if self.disk.exists(&rec.path) {
                    Ok(Place::Entry(rec.clone()))
                } else {
                    Err(Error::NotFound(id.clone()))
                }
            }
        }
    }

    /// The entry's record; a root is not an entry.
    pub(crate) fn record(&self, st: &State, id: &EntryId) -> Result<Record> {
        match self.place(st, id)? {
            Place::Entry(r) => Ok(r),
            _ => Err(Error::Unsupported {
                capability: "storage.change-root".to_owned(),
            }),
        }
    }

    /// Like [`Self::record`], and the entry must be in the tree a person sees, not in the trash.
    pub(crate) fn live_record(&self, st: &State, id: &EntryId) -> Result<Record> {
        let r = self.record(st, id)?;
        if self.is_live(&r.path) {
            Ok(r)
        } else {
            Err(Error::Unsupported {
                capability: "storage.change-trashed".to_owned(),
            })
        }
    }

    /// The folder something goes below: "My files" or a live folder; never the trash, a file or a link.
    pub(crate) fn live_folder(&self, st: &State, id: &EntryId) -> Result<RelPath> {
        match self.place(st, id)? {
            Place::Mine => Ok(RelPath::root()),
            Place::Trash => Err(Error::Unsupported {
                capability: "storage.into-trash".to_owned(),
            }),
            Place::Entry(r) => {
                if !self.is_live(&r.path) {
                    return Err(Error::Unsupported {
                        capability: "storage.into-trash".to_owned(),
                    });
                }
                self.folder_path(id, &r.path)
            }
        }
    }

    /// `path` must be a folder (a link is never followed).
    pub(crate) fn folder_path(&self, id: &EntryId, path: &RelPath) -> Result<RelPath> {
        let meta = self
            .disk
            .meta(path)
            .map_err(|e| crate::error::from_io(&e, id))?;
        match meta.kind {
            Kind::Folder => Ok(path.clone()),
            Kind::Link => Err(Error::LinkNotFollowed(id.clone())),
            _ => Err(Error::NotAFolder(id.clone())),
        }
    }
}
