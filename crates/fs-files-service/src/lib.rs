//! `fs-files-service`: the files module as a service (one process per person) over fs-rpc. It serves the form source of the module
//! `files` as `Guarded<FilesCore<P>>` (rights: `FilesRules`): the form `rows@1.0.0` (the entries of a folder, the root or the trash)
//! and the commands `files.list`, `files.get`, `files.folder.create`, `files.rename`, `files.move`, `files.trash`, `files.restore`
//! and `files.delete`. The files are the trait `StorageProvider` of `fs-kernel-storage` (here `LocalFolder` of `fs-module-files-storage-local`, the real
//! folder `~/FreeSynergy/Files` or the one `--root` names). The logic (rows, offers, commands) is in `fs-files`.
//!
//! Nobody names the actor: the connection only decides who may call (fs-rpc admits the same user, read from the system), the owner is
//! the person "me" of the module person (the service does not start without it), and the provider is asked per request as the person
//! of the request, never through an actor shared between requests. The socket is `files.sock`.
//!
//! A program that links the module in gets it through `maker()` (feature `maker`) and [`build`]; asking the module `person` for the
//! owner is the work of the service binary (feature `service`).
//!
//! Pattern: Facade – this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// The generated `Server` trait is async for every method, also those that never wait.
#![allow(clippy::unused_async_trait_impl)]

mod build;
mod catalog_file;
mod core;
#[cfg(feature = "maker")]
mod maker;
mod pages;
#[cfg(feature = "service")]
mod person_owner;
mod root;
mod rules;
mod serve;
mod service;
mod start_words;
mod wait_me;

pub use build::{build, build_over};
pub use catalog_file::{read_type_catalog, type_catalog_bytes, type_registry};
pub use core::FilesCore;
#[cfg(feature = "maker")]
pub use maker::{FilesMaker, maker};
#[cfg(feature = "service")]
pub use person_owner::person_owner;
pub use root::{FilesRoot, ROOT_OPTION};
pub use rules::{FilesRules, NO_CONNECTION, NO_RULE, NOT_A_PERSON, NOT_THE_OWNER};
pub use serve::{PROGRAM, serve_command, serve_waiting, serve_with};
pub use service::FilesService;
pub use start_words::{INDEX_UNREADABLE, open_problem};
pub use wait_me::{OWNER_RETRY_EVERY, OWNER_RETRY_FOR, no_me_message, wait_for_owner};
