//! The commands that change the tree: `files.folder.create`, `files.rename`, `files.move`.
//!
//! Pattern: Command (one handler object per command, `commands.rs`) over the `Files` tree – the names are checked once into
//! `EntryName`; a name that is taken is refused by the provider, nothing is replaced.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Invocation;
use fs_kernel_registry::Keyed;

use crate::args::{Args, CREATE_ARGS, MOVE_ARGS, RENAME_ARGS, bad};
use crate::commands::{FilesCommand, Reply, done};
use crate::errors::no_expect;
use crate::keys::{COMMAND_FOLDER_CREATE, COMMAND_MOVE, COMMAND_RENAME};
use crate::tree::Files;

/// `files.folder.create`: a new folder in the folder the record or `folder` names (none = the root).
pub(crate) struct FolderCreate;

impl Keyed for FolderCreate {
    fn key(&self) -> &str {
        COMMAND_FOLDER_CREATE
    }
}

impl FilesCommand for FolderCreate {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &CREATE_ARGS)?;
            no_expect(c)?;
            let name = args.name("name")?;
            let at = match (
                c.record.as_deref().filter(|r| !r.is_empty()),
                args.folder("folder"),
            ) {
                (Some(r), Some(f)) if r != f.as_str() => {
                    return Err(bad(
                        "folder",
                        "`record` and `folder` name different folders",
                    ));
                }
                (Some(_), Some(f)) => Some(f),
                (Some(r), None) => Some(fs_kernel_storage::EntryId(r.to_owned())),
                (None, f) => f,
            };
            let made = files.create_folder(at, &name).await?;
            Ok(done(&made.id.0, "folder-created"))
        })
    }
}

/// `files.rename`: a new name in the same folder.
pub(crate) struct Rename;

impl Keyed for Rename {
    fn key(&self) -> &str {
        COMMAND_RENAME
    }
}

impl FilesCommand for Rename {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &RENAME_ARGS)?;
            no_expect(c)?;
            let (id, name) = (args.entry("id")?, args.name("name")?);
            let renamed = files.rename(&id, &name).await?;
            Ok(done(&renamed.id.0, "entry-renamed"))
        })
    }
}

/// `files.move`: into another folder (none = the root).
pub(crate) struct Move;

impl Keyed for Move {
    fn key(&self) -> &str {
        COMMAND_MOVE
    }
}

impl FilesCommand for Move {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &MOVE_ARGS)?;
            no_expect(c)?;
            let moved = files.move_to(&args.entry("id")?, args.folder("to")).await?;
            Ok(done(&moved.id.0, "entry-moved"))
        })
    }
}
