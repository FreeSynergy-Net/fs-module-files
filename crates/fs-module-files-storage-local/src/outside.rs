//! Changes made outside the provider (a person copies a file into the folder, a program deletes one).
//!
//! Pattern: Observer over the file system (`notify`) feeding the same change log as every other change. Own writes are
//! not told twice: a path the index already knows is not "new", and a path the index lost is not "gone".

use crate::relpath::RelPath;
use crate::store::LocalFolder;
use fs_kernel_storage::{ChangeKind, Error, Result};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::{Arc, Weak};

/// The running watch of the folder on disk; dropping it ends it.
#[derive(Debug)]
pub struct OutsideWatch {
    _watcher: RecommendedWatcher,
}

impl LocalFolder {
    /// Start watching the root for changes made from outside; they enter the change log (and reach the listeners of
    /// `watch`). Holds the folder weakly: the watch ends with the last owner of the provider.
    ///
    /// # Errors
    /// `BackendFailed` when the system cannot watch the folder.
    pub fn watch_outside(self: &Arc<Self>) -> Result<OutsideWatch> {
        let weak: Weak<Self> = Arc::downgrade(self);
        let root = self.cfg.root.clone();
        let base = root.clone();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let (Ok(event), Some(folder)) = (event, weak.upgrade()) else {
                    return;
                };
                if !matches!(event.kind, EventKind::Access(_)) {
                    for path in &event.paths {
                        folder.outside_path(&base, path);
                    }
                }
            })
            .map_err(|e| Error::BackendFailed(e.to_string()))?;
        watcher
            .watch(&root, RecursiveMode::Recursive)
            .map_err(|e| Error::BackendFailed(e.to_string()))?;
        Ok(OutsideWatch { _watcher: watcher })
    }

    /// One path that something changed: what the disk now says against what the index knows.
    fn outside_path(&self, root: &Path, path: &Path) {
        let Some(rel) = relative(root, path) else {
            return;
        };
        if !self.is_live(&rel) {
            return;
        }
        let mut st = self.lock();
        let known = st.index.id_of(&rel);
        match (self.disk.exists(&rel), known) {
            (true, None) => {
                let id = st.index.id_for(&rel);
                st.note(&id, ChangeKind::Created);
                let _ = self.persist(&st);
            }
            (false, Some(id)) => {
                st.note(&id, ChangeKind::Purged);
                st.index.forget_tree(&rel);
                let _ = self.persist(&st);
            }
            _ => {}
        }
    }
}

/// `path` below `root` as a [`RelPath`]; `None` for the root itself or a path outside it.
fn relative(root: &Path, path: &Path) -> Option<RelPath> {
    let below = path.strip_prefix(root).ok()?;
    let mut rel = RelPath::root();
    for part in below.components() {
        rel = rel.join(part.as_os_str().to_str()?);
    }
    (rel != RelPath::root()).then_some(rel)
}
