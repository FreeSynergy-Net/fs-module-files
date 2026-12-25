//! Push of changes: who listens below which folder.
//!
//! Pattern: Observer – a listener is told every change made through this provider that lies below the folder it watches.
//! The pull side (`changes(since)`) stays the truth; a push is only a hint that lets the receiver ask sooner.

use crate::relpath::RelPath;
use crate::store::{LocalFolder, MINE_ID, State};
use fs_kernel_storage::{Change, ChangeKind, EntryId, Listener, Result, Subscription};
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, MutexGuard};

/// One listener and where it listens.
pub struct Watcher {
    /// The watched folder by id, so a move of the folder moves the watch with it.
    at: EntryId,
    listener: Listener,
    sub: Subscription,
}

impl std::fmt::Debug for Watcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Watcher")
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

impl State {
    /// Note one change in the log and queue it for every listener below whose folder it lies; the calls are made after the
    /// lock is released (see `Locked`). A listener whose subscription ended is dropped here.
    pub(crate) fn note(&mut self, id: &EntryId, kind: ChangeKind) {
        self.log.note(id, kind);
        self.watchers.retain(|w| !w.sub.has_ended());
        let places: Vec<RelPath> = self.index.get(id).map_or_else(Vec::new, |r| {
            std::iter::once(r.path.clone())
                .chain(r.trash.iter().map(|t| t.from.clone()))
                .collect()
        });
        for w in &self.watchers {
            let base = if w.at.as_str() == MINE_ID {
                Some(RelPath::root())
            } else {
                self.index.get(&w.at).map(|r| r.path.clone())
            };
            if base.is_some_and(|b| places.iter().any(|p| p.is_within(&b))) {
                let change = Change {
                    id: id.clone(),
                    kind,
                };
                self.pending.push((Arc::clone(&w.listener), change));
            }
        }
    }
}

impl LocalFolder {
    /// Listen below `at` (a live folder, or "My files").
    pub(crate) fn do_watch(&self, at: &EntryId, listener: Listener) -> Result<Subscription> {
        let mut st = self.lock();
        self.live_folder(&st, at)?;
        let sub = Subscription::new();
        st.watchers.push(Watcher {
            at: at.clone(),
            listener,
            sub: sub.clone(),
        });
        Ok(sub)
    }
}

/// The state under its lock. Dropping it releases the lock FIRST, then calls the queued listeners, so a listener may call
/// the provider again and a slow listener blocks no write.
pub struct Locked<'a> {
    guard: Option<MutexGuard<'a, State>>,
}

impl<'a> Locked<'a> {
    pub(crate) fn new(guard: MutexGuard<'a, State>) -> Self {
        Self { guard: Some(guard) }
    }
}

impl Deref for Locked<'_> {
    type Target = State;
    fn deref(&self) -> &State {
        self.guard
            .as_deref()
            .unwrap_or_else(|| unreachable!("held until drop"))
    }
}

impl DerefMut for Locked<'_> {
    fn deref_mut(&mut self) -> &mut State {
        self.guard
            .as_deref_mut()
            .unwrap_or_else(|| unreachable!("held until drop"))
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        let Some(mut guard) = self.guard.take() else {
            return;
        };
        let calls = std::mem::take(&mut guard.pending);
        drop(guard);
        // A listener that panics while this thread already unwinds would abort the process: the calls are only hints.
        if std::thread::panicking() {
            return;
        }
        for (listener, change) in calls {
            listener(change);
        }
    }
}
