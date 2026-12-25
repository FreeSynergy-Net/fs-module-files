//! From a real file to an `Entry`.
//!
//! Pattern: Builder – name, kind, size, time, media type, checksum and etag of one path, put together once.

use crate::checksum::{digest, file_ref};
use crate::disk::Meta;
use crate::record::Record;
use crate::relpath::RelPath;
use crate::store::{LocalFolder, MINE_ID, State, TRASH_ID};
use fs_kernel_storage::{Entry, EntryId, GeneratorName, Kind, Revision, Root, RootKind};
use fs_kernel_types::{MediaType, Utc};

/// Media type of a file nobody can name.
const UNKNOWN_MEDIA: &str = "application/octet-stream";

impl LocalFolder {
    /// The entry for the record `id` whose file looks like `meta`.
    pub(crate) fn build(&self, st: &mut State, id: &EntryId, meta: Meta) -> Entry {
        let rec = st
            .index
            .get(id)
            .cloned()
            .unwrap_or_else(|| Record::at(RelPath::root()));
        let name = rec
            .trash
            .as_ref()
            .map_or_else(|| rec.path.name().to_owned(), |t| t.name.clone());
        let is_file = meta.kind == Kind::File;
        let media = is_file
            .then(|| mime_guess::from_path(&name).first())
            .flatten()
            .map(|m| m.essence_str().to_owned());
        let file_ref = if is_file && meta.len <= self.cfg.checksum_limit {
            self.sha_of(st, id, &rec.path, meta)
                .and_then(|sha| file_ref(sha, media.as_deref().unwrap_or(UNKNOWN_MEDIA)))
        } else {
            None
        };
        // the revision of a file is the sha256 of its content (hex); a file over the checksum limit has no digest and falls back to
        // size and modification time (such a file cannot be replaced by revision)
        let etag = file_ref.as_ref().map_or_else(
            || format!("{}-{}", meta.len, meta.modified_ms.unwrap_or(0)),
            |f| {
                f.sha256.iter().fold(String::new(), |mut hex, b| {
                    use std::fmt::Write as _;
                    let _ = write!(hex, "{b:02x}");
                    hex
                })
            },
        );
        Entry {
            id: id.clone(),
            name,
            kind: meta.kind,
            size: is_file.then_some(meta.len),
            modified: meta.modified_ms.map(Utc::from_millis),
            media_type: media.map(MediaType),
            file_ref,
            owner: self.cfg.owner.clone(),
            etag: Revision::new(&etag).ok(),
            link_target: None,
            generator: rec
                .generator
                .as_deref()
                .and_then(|g| GeneratorName::new(g).ok()),
        }
    }

    fn sha_of(&self, st: &mut State, id: &EntryId, path: &RelPath, meta: Meta) -> Option<[u8; 32]> {
        let stamp = (meta.len, meta.modified_ms);
        if let Some(sha) = st.sums.get(id.as_str(), stamp) {
            return Some(sha);
        }
        let sha = digest(&mut self.disk.open_file(path).ok()?).ok()?;
        st.sums.put(id.as_str(), stamp, sha);
        Some(sha)
    }

    /// The entry at `path`, an id made when it has none.
    pub(crate) fn entry_at(
        &self,
        st: &mut State,
        path: &RelPath,
    ) -> fs_kernel_storage::Result<Entry> {
        let id = st.index.id_for(path);
        let meta = self
            .disk
            .meta(path)
            .map_err(|e| crate::error::from_io(&e, &id))?;
        Ok(self.build(st, &id, meta))
    }

    /// A root as an entry (a folder).
    pub(crate) fn root_entry(&self, id: &str, name: &str) -> Entry {
        Entry {
            id: EntryId(id.to_owned()),
            name: name.to_owned(),
            kind: Kind::Folder,
            size: None,
            modified: None,
            media_type: None,
            file_ref: None,
            owner: self.cfg.owner.clone(),
            etag: None,
            link_target: None,
            generator: None,
        }
    }

    /// The two roots: "My files" with its usage, and the trash.
    pub(crate) fn roots_of(&self) -> Vec<Root> {
        let usage = self.disk.usage(&RelPath::root(), &self.cfg.hidden_dir);
        vec![
            Root {
                id: EntryId(MINE_ID.to_owned()),
                name: self.cfg.mine_name.clone(),
                kind: RootKind::Mine,
                owner: self.cfg.owner.clone(),
                usage: Some(usage),
            },
            Root {
                id: EntryId(TRASH_ID.to_owned()),
                name: self.cfg.trash_name.clone(),
                kind: RootKind::Trash,
                owner: self.cfg.owner.clone(),
                usage: None,
            },
        ]
    }
}
