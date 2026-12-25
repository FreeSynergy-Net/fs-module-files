//! The id index: which id belongs to which real file.
//!
//! Pattern: Repository (of records) – the one place that gives out ids and keeps paths and ids in step.
//!
//! Ids are opaque and survive rename and move, so they cannot be the path. The index lives in the hidden folder as a
//! TOML file. A file put in from outside gets its id the first time it is seen.

use crate::record::{Record, TrashInfo};
use crate::relpath::RelPath;
use fs_kernel_storage::EntryId;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Prefix of every id this provider makes.
const ID_PREFIX: &str = "e";

/// All records, by id.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Index {
    next: u64,
    entries: BTreeMap<String, Record>,
    #[serde(skip)]
    by_path: HashMap<RelPath, String>,
}

impl Index {
    /// Read the index from its TOML text. A text that does not parse is an error, never an empty index: ids would
    /// start again and the trash, which is stored by id, would lose what it holds.
    ///
    /// # Errors
    /// The message of the parser.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut index: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        index.reindex();
        Ok(index)
    }

    /// Take in what lies in the trash and the index does not know (a lost or older index): new ids start above every
    /// id found there, and each such file is a trashed entry again. Its old name is unknown: it is called
    /// `recovered-<id>` and restores to the root folder. `true` when the index changed.
    pub fn adopt_trash(&mut self, trash_dir: &RelPath, names: &[String]) -> bool {
        let number = |name: &str| name.strip_prefix(ID_PREFIX)?.parse::<u64>().ok();
        let highest = names.iter().filter_map(|n| number(n)).max().unwrap_or(0);
        self.next = self.next.max(highest);
        let mut changed = false;
        for name in names {
            let path = trash_dir.join(name);
            if self.by_path.contains_key(&path) {
                continue;
            }
            let id = if number(name).is_some() && !self.entries.contains_key(name) {
                name.clone()
            } else {
                self.next += 1;
                format!("{ID_PREFIX}{}", self.next)
            };
            let old_name = format!("recovered-{id}");
            let mut record = Record::at(path.clone());
            record.trash = Some(TrashInfo {
                from: RelPath::root().join(&old_name),
                name: old_name,
            });
            self.entries.insert(id.clone(), record);
            self.by_path.insert(path, id);
            changed = true;
        }
        changed
    }

    /// The TOML text.
    ///
    /// # Errors
    /// The message of the serializer.
    pub fn render(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|e| e.to_string())
    }

    fn reindex(&mut self) {
        self.by_path = self
            .entries
            .iter()
            .map(|(id, r)| (r.path.clone(), id.clone()))
            .collect();
    }

    /// The record of an id.
    #[must_use]
    pub fn get(&self, id: &EntryId) -> Option<&Record> {
        self.entries.get(id.as_str())
    }

    /// Mutable record of an id.
    pub fn get_mut(&mut self, id: &EntryId) -> Option<&mut Record> {
        self.entries.get_mut(id.as_str())
    }

    /// The id of the entry at `path`, if it has one.
    #[must_use]
    pub fn id_of(&self, path: &RelPath) -> Option<EntryId> {
        self.by_path.get(path).map(|id| EntryId(id.clone()))
    }

    /// The id of the entry at `path`, made when it has none yet (a file that was put in from outside).
    pub fn id_for(&mut self, path: &RelPath) -> EntryId {
        if let Some(id) = self.by_path.get(path) {
            return EntryId(id.clone());
        }
        self.next += 1;
        let id = format!("{ID_PREFIX}{}", self.next);
        self.entries.insert(id.clone(), Record::at(path.clone()));
        self.by_path.insert(path.clone(), id.clone());
        EntryId(id)
    }

    /// Everything at `from` or below it now lies below `to`.
    pub fn rebase(&mut self, from: &RelPath, to: &RelPath) {
        for r in self.entries.values_mut() {
            r.path = r.path.rebased(from, to);
        }
        self.reindex();
    }

    /// Forget everything at `base` or below it.
    pub fn forget_tree(&mut self, base: &RelPath) {
        self.entries.retain(|_, r| !r.path.is_within(base));
        self.reindex();
    }

    /// The ids of top entries in the trash.
    #[must_use]
    pub fn trashed(&self) -> Vec<EntryId> {
        self.entries
            .iter()
            .filter(|(_, r)| r.trash.is_some())
            .map(|(id, _)| EntryId(id.clone()))
            .collect()
    }

    /// Ids with this generator.
    #[must_use]
    pub fn of_generator(&self, generator: &str) -> Vec<(EntryId, RelPath)> {
        self.entries
            .iter()
            .filter(|(_, r)| r.generator.as_deref() == Some(generator))
            .map(|(id, r)| (EntryId(id.clone()), r.path.clone()))
            .collect()
    }
}
