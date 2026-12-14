//! The tree of the files as ONE object the commands and the pages talk to.
//!
//! Pattern: Facade (Tell, don't ask) over the `StorageProvider` – a caller says what it wants (list this place, trash this entry) and
//! gets the answer or a `Refusal`; it never fetches roots or ids to decide for the storage. Rights are the provider's, once, per asker.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_interfaces::module::{RecordView, Refusal};
use fs_storage::{
    Delete, Entry, EntryId, EntryName, Kind, OnConflict, PageReq, RootKind, StorageProvider,
};
use fs_types::PageCursor;

use crate::errors::{refusal_of, refuse};
use crate::offer::Offer;
use crate::rows::{Standing, entry_row};
use crate::scope::{Place, Scope};

/// The page of a place: its entries, and where the next page starts.
#[derive(Debug)]
pub struct Listing {
    /// The entries of the page.
    pub entries: Vec<Entry>,
    /// The cursor of the next page, `None` = the last page.
    pub next: Option<String>,
    /// Where the entries stand.
    pub standing: Standing,
}

impl Listing {
    /// The rows of the page, each with what it offers.
    #[must_use]
    pub fn records(&self, offer: &Offer) -> Vec<RecordView> {
        self.entries
            .iter()
            .map(|e| {
                let mut row = entry_row(e, self.standing);
                row.may = offer.row(self.standing, e.kind);
                row
            })
            .collect()
    }
}

/// The files of one provider as asked by one person.
pub struct Files<'a> {
    provider: &'a dyn StorageProvider,
}

impl<'a> Files<'a> {
    /// The files behind `provider` (already the provider of the asking person).
    #[must_use]
    pub fn over(provider: &'a dyn StorageProvider) -> Self {
        Self { provider }
    }

    /// What the provider can do, as the offers of pages and rows.
    #[must_use]
    pub fn offer(&self) -> Offer {
        Offer::of(self.provider.capabilities())
    }

    /// The id of the root of `kind`; the provider says which one it is, no id is known here.
    async fn root_of(&self, kind: RootKind) -> Result<EntryId, Refusal> {
        let roots = self.provider.roots().await.map_err(|e| refusal_of(&e))?;
        roots
            .into_iter()
            .find(|r| r.kind == kind)
            .map(|r| r.id)
            .ok_or_else(|| refuse("unavailable", 503, "the storage has no such root"))
    }

    /// `to`, or the root of the files where none is named.
    async fn folder_or_root(&self, to: Option<EntryId>) -> Result<EntryId, Refusal> {
        match to {
            Some(id) => Ok(id),
            None => self.root_of(RootKind::Mine).await,
        }
    }

    /// One page of `scope`, from `cursor` (empty = the first page), `limit` entries at most.
    ///
    /// # Errors
    /// What the provider refuses (no such folder, no right ...).
    pub async fn list(&self, scope: &Scope, cursor: &str, limit: usize) -> Result<Listing, Refusal> {
        let (at, standing) = match &scope.place {
            Place::Root => (self.root_of(RootKind::Mine).await?, Standing::Living),
            Place::Trash => (self.root_of(RootKind::Trash).await?, Standing::Trashed),
            Place::Folder(id) => (id.clone(), Standing::Living),
        };
        let mut req = PageReq::first(limit);
        req.sort = scope.sort.order();
        req.cursor = Some(cursor).filter(|c| !c.is_empty()).map(|c| PageCursor(c.to_owned()));
        let page = self.provider.list(&at, req).await.map_err(|e| refusal_of(&e))?;
        Ok(Listing {
            entries: page.items,
            next: page.next.map(|c| c.0),
            standing,
        })
    }

    /// One entry.
    ///
    /// # Errors
    /// `unknown-record` when there is none.
    pub async fn get(&self, id: &EntryId) -> Result<Entry, Refusal> {
        self.provider.stat(id).await.map_err(|e| refusal_of(&e))
    }

    /// A new folder `name` in `at` (the root where none is named); a name that is taken is refused, never replaced.
    ///
    /// # Errors
    /// What the provider refuses.
    pub async fn create_folder(&self, at: Option<EntryId>, name: &EntryName) -> Result<Entry, Refusal> {
        let at = self.folder_or_root(at).await?;
        self.provider
            .create(&at, name, Kind::Folder, OnConflict::Fail)
            .await
            .map_err(|e| refusal_of(&e))
    }

    /// A new name in the same folder.
    ///
    /// # Errors
    /// What the provider refuses.
    pub async fn rename(&self, id: &EntryId, name: &EntryName) -> Result<Entry, Refusal> {
        self.provider.rename(id, name, OnConflict::Fail).await.map_err(|e| refusal_of(&e))
    }

    /// Into the folder `to` (the root where none is named).
    ///
    /// # Errors
    /// What the provider refuses (a name taken, a move into itself ...).
    pub async fn move_to(&self, id: &EntryId, to: Option<EntryId>) -> Result<Entry, Refusal> {
        let to = self.folder_or_root(to).await?;
        self.provider.move_to(id, &to, OnConflict::Fail).await.map_err(|e| refusal_of(&e))
    }

    /// Into the trash.
    ///
    /// # Errors
    /// What the provider refuses.
    pub async fn trash(&self, id: &EntryId) -> Result<(), Refusal> {
        self.provider.delete(id, Delete::Trash).await.map_err(|e| refusal_of(&e))
    }

    /// Out of the trash, to its old place or into the folder `to`.
    ///
    /// # Errors
    /// `not-in-trash` when it is not there; what the provider refuses.
    pub async fn restore(&self, id: &EntryId, to: Option<&EntryId>) -> Result<Entry, Refusal> {
        self.in_trash(id).await?;
        self.provider.restore(id, to, OnConflict::Fail).await.map_err(|e| refusal_of(&e))
    }

    /// Gone for good: only what stands in the trash.
    ///
    /// # Errors
    /// `not-in-trash` when it is not there; what the provider refuses.
    pub async fn purge(&self, id: &EntryId) -> Result<(), Refusal> {
        self.in_trash(id).await?;
        self.provider.delete(id, Delete::Purge).await.map_err(|e| refusal_of(&e))
    }

    /// Whether `id` is on the top level of the trash; the pages of the trash are walked until it is found.
    async fn in_trash(&self, id: &EntryId) -> Result<(), Refusal> {
        let trash = self.root_of(RootKind::Trash).await?;
        let mut req = PageReq::first(1000);
        loop {
            let page = self.provider.list(&trash, req.clone()).await.map_err(|e| refusal_of(&e))?;
            if page.items.iter().any(|e| e.id == *id) {
                return Ok(());
            }
            match page.next {
                Some(next) => req.cursor = Some(next),
                None => {
                    return Err(refuse("not-in-trash", 409, "that entry is not in the trash"));
                }
            }
        }
    }
}
