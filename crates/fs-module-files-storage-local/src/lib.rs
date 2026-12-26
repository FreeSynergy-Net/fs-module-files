//! `fs-module-files-storage-local`: the local-folder provider of the storage contract.
//!
//! Pattern: Adapter – the real files of one folder, under their real names, behind `StorageProvider` of `fs-kernel-storage`.
//!
//! Open a [`LocalFolder`] with a [`LocalConfig`] and hand it to whatever speaks the contract (the files module).
//! Every disk access goes through `cap-std`, so nothing can leave the root. The id index, the trash and staged writes
//! live in a hidden folder inside the root; see DESIGN.md.

mod blob;
mod checksum;
mod config;
mod delta;
mod disk;
mod error;
mod index;
mod mutate;
mod names;
mod outside;
mod paging;
mod place;
mod private_file;
mod provider;
mod read;
mod record;
mod relpath;
mod replace;
mod store;
mod trash;
mod view;
mod watch;
mod write;

pub use config::{
    DEFAULT_CHECKSUM_LIMIT, DEFAULT_HIDDEN_DIR, DEFAULT_MINE_NAME, DEFAULT_ROOT_BELOW_HOME,
    DEFAULT_TRASH_NAME, LocalConfig,
};
pub use outside::OutsideWatch;
pub use private_file::create_new_private;
pub use store::{LocalFolder, MINE_ID, TRASH_ID};
