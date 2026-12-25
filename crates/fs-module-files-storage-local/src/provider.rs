//! The trait impl: every method hands over to the operation of its own file.
//!
//! Pattern: Facade – `StorageProvider` of the contract in front of the operations of this crate. What the local
//! folder cannot do keeps the trait's honest `Unsupported` default.

use crate::store::LocalFolder;
use async_trait::async_trait;
use fs_kernel_storage::{
    Blob, BlobOpts, ByteSource, ChangeSet, Ctl, Delete, Entry, EntryId, EntryName, FileRef,
    GeneratorName, Kind, Listener, OnConflict, PageReq, Result, Revision, Root, StorageCaps,
    StorageFacts, StorageProvider, Subscription, Token, WriteOpts,
};
use fs_kernel_types::Page;

#[async_trait]
impl StorageProvider for LocalFolder {
    fn capabilities(&self) -> StorageCaps {
        StorageCaps::none()
            .with_create(true)
            .with_write(true)
            .with_rename(true)
            .with_move_to(true)
            .with_copy(true)
            .with_trash(true)
            .with_restore(true)
            .with_range(true)
            .with_watch(true)
            .with_delta_since(true)
            .with_scope(true)
            .with_replace(true)
    }
    async fn roots(&self) -> Result<Vec<Root>> {
        Ok(self.do_roots())
    }
    async fn list(&self, at: &EntryId, page: PageReq) -> Result<Page<Entry>> {
        self.do_list(at, &page)
    }
    async fn stat(&self, id: &EntryId) -> Result<Entry> {
        self.do_stat(id)
    }
    async fn open(&self, id: &EntryId, ctl: &Ctl) -> Result<Box<dyn Blob>> {
        self.do_open(id, ctl)
    }
    async fn write(
        &self,
        at: &EntryId,
        name: &EntryName,
        src: &mut dyn ByteSource,
        o: WriteOpts,
        ctl: &Ctl,
    ) -> Result<Entry> {
        self.do_write(at, name, src, o, ctl).await
    }
    async fn replace(
        &self,
        id: &EntryId,
        expect: &Revision,
        src: &mut dyn ByteSource,
        ctl: &Ctl,
    ) -> Result<Entry> {
        self.do_replace(id, expect, src, ctl).await
    }
    async fn create(
        &self,
        at: &EntryId,
        name: &EntryName,
        kind: Kind,
        on: OnConflict,
    ) -> Result<Entry> {
        self.do_create(at, name, kind, on)
    }
    async fn rename(&self, id: &EntryId, name: &EntryName, on: OnConflict) -> Result<Entry> {
        self.do_rename(id, name, on)
    }
    async fn move_to(&self, id: &EntryId, to: &EntryId, on: OnConflict) -> Result<Entry> {
        self.do_move(id, to, on)
    }
    async fn copy_to(
        &self,
        id: &EntryId,
        to: &EntryId,
        on: OnConflict,
        ctl: &Ctl,
    ) -> Result<Entry> {
        self.do_copy(id, to, on, ctl)
    }
    async fn delete(&self, id: &EntryId, how: Delete) -> Result<()> {
        self.do_delete(id, how)
    }
    async fn restore(&self, id: &EntryId, to: Option<&EntryId>, on: OnConflict) -> Result<Entry> {
        self.do_restore(id, to, on)
    }
    async fn scope(&self, generator: &GeneratorName, page: PageReq) -> Result<Page<Entry>> {
        self.do_scope(generator, &page)
    }
    async fn watch(&self, at: &EntryId, l: Listener) -> Result<Subscription> {
        self.do_watch(at, l)
    }
    async fn changes(&self, since: Option<&Token>) -> Result<ChangeSet> {
        self.lock().log.since(since)
    }
    async fn stat_by_ref(&self, file: &FileRef) -> Result<StorageFacts> {
        match &self.blobs {
            Some(blobs) => blobs.stat_by_ref(file).await,
            None => fs_kernel_storage::provider::not_possible("storage.stat_by_ref"),
        }
    }
    async fn open_by_ref(&self, file: &FileRef, ctl: &Ctl) -> Result<Box<dyn Blob>> {
        match &self.blobs {
            Some(blobs) => blobs.open_by_ref(file, ctl).await,
            None => fs_kernel_storage::provider::not_possible("storage.open_by_ref"),
        }
    }
    async fn store_blob(
        &self,
        src: &mut dyn ByteSource,
        opts: &BlobOpts,
        ctl: &Ctl,
    ) -> Result<StorageFacts> {
        match &self.blobs {
            Some(blobs) => blobs.store_blob(src, opts, ctl).await,
            None => fs_kernel_storage::provider::not_possible("storage.store_blob"),
        }
    }
}
