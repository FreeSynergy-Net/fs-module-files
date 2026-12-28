//! `fs-files`: the files logic of the module `files` over the storage contract: what a folder shows as rows, what a row offers, and
//! the commands as objects that tell the provider what is wanted. No door, no disk, no socket: the service crate carries those.
//!
//! The provider is any `StorageProvider` of `fs-kernel-storage` and decides per asker (the person on whose behalf it is called); nothing
//! here checks a right. Slice 1: list, get, folder create, rename, move, trash, restore, delete (purge, from the trash only).
//!
//! Pattern: Facade – this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod args;
mod bin_cmds;
mod commands;
mod content;
mod describe;
mod edit_cmds;
mod errors;
mod keys;
mod listing;
mod offer;
mod read_cmds;
mod rows;
mod scope;
mod tree;

pub use args::{Args, CREATE_ARGS, DELETE_ARGS, GET_ARGS, LIST_ARGS, MOVE_ARGS, RENAME_ARGS};
pub use args::{CONTENT_SET_ARGS, RESTORE_ARGS, TRASH_ARGS};
pub use commands::{FilesCommand, Handlers, Reply, handlers};
pub use content::{TextContent, digest_of};
pub use describe::{ENTRY, EntryType, PROGRAM as TYPE_PROGRAM};
pub use errors::{no_expect, refusal_of, refuse};
pub use keys::{
    COMMAND_CONTENT_SET, COMMAND_DELETE, COMMAND_FOLDER_CREATE, COMMAND_GET, COMMAND_LIST,
    COMMAND_MOVE, COMMAND_RENAME, COMMAND_RESTORE, COMMAND_TRASH, CONTENT_MAX_BYTES, FORM_CONTENT,
    FORM_ROWS, LEVEL, NOT_A_FOLDER, PAGE_MAX, PROVIDER, STATE_TRASH,
};
pub use listing::Listing;
pub use offer::Offer;
pub use rows::{Standing, entry_row};
pub use scope::{Place, Scope, SortWord};
pub use tree::Files;
