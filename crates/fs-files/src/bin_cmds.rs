//! The commands of the trash: `files.trash`, `files.restore`, `files.delete`.
//!
//! Pattern: Command (one handler object per command, `commands.rs`) over the `Files` tree – trash is undoable, restore brings an
//! entry back to its old place (or into a named folder), delete is for good and only for what already stands in the trash.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Invocation;
use fs_kernel_registry::Keyed;

use crate::args::{Args, DELETE_ARGS, RESTORE_ARGS, TRASH_ARGS};
use crate::commands::{FilesCommand, Reply, done};
use crate::errors::no_expect;
use crate::keys::{COMMAND_DELETE, COMMAND_RESTORE, COMMAND_TRASH};
use crate::tree::Files;

/// `files.trash`: an entry, with everything in it, into the trash.
pub(crate) struct Trash;

impl Keyed for Trash {
    fn key(&self) -> &str {
        COMMAND_TRASH
    }
}

impl FilesCommand for Trash {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &TRASH_ARGS)?;
            no_expect(c)?;
            let id = args.entry("id")?;
            files.trash(&id).await?;
            Ok(done(&id.0, "entry-trashed"))
        })
    }
}

/// `files.restore`: an entry of the trash is back.
pub(crate) struct Restore;

impl Keyed for Restore {
    fn key(&self) -> &str {
        COMMAND_RESTORE
    }
}

impl FilesCommand for Restore {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &RESTORE_ARGS)?;
            no_expect(c)?;
            let back = files
                .restore(&args.entry("id")?, args.folder("to").as_ref())
                .await?;
            Ok(done(&back.id.0, "entry-restored"))
        })
    }
}

/// `files.delete`: an entry of the trash is gone for good.
pub(crate) struct Delete;

impl Keyed for Delete {
    fn key(&self) -> &str {
        COMMAND_DELETE
    }
}

impl FilesCommand for Delete {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &DELETE_ARGS)?;
            no_expect(c)?;
            let id = args.entry("id")?;
            files.purge(&id).await?;
            Ok(done(&id.0, "entry-deleted"))
        })
    }
}
