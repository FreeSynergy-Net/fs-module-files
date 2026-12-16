//! The read commands: `files.list`, `files.get`.
//!
//! Pattern: Command (one handler object per command, `commands.rs`) over the `Files` tree. `files.list` answers the scope to open in
//! the form `rows` and `files-list:<n>` (`:more` when another page follows); the rows themselves are `page` of that form.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Invocation;
use fs_kernel_registry::Keyed;

use crate::args::{Args, GET_ARGS, LIST_ARGS, bad};
use crate::commands::{FilesCommand, Reply, done};
use crate::errors::no_expect;
use crate::keys::{COMMAND_GET, COMMAND_LIST};
use crate::scope::{Place, Scope, SortWord};
use crate::tree::Files;

/// `files.list`: a page of a folder or of the trash. Without the argument `folder` the record of the call is the folder (a gesture
/// on a row sends the row there), without both it is the root. The trash takes no folder and reads no record.
pub(crate) struct List;

impl Keyed for List {
    fn key(&self) -> &str {
        COMMAND_LIST
    }
}

impl FilesCommand for List {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &LIST_ARGS)?;
            no_expect(c)?;
            let place = match args.text("trash") {
                "" | "false" => args
                    .folder_or_record("folder")
                    .map_or(Place::Root, Place::Folder),
                "true" if args.folder("folder").is_none() => Place::Trash,
                "true" => return Err(bad("trash", "the trash has no folder")),
                _ => return Err(bad("trash", "is true or false")),
            };
            let mut scope = Scope::of(place);
            scope.sort = SortWord::parse(args.text("sort"))?;
            let page = files
                .list(&scope, args.text("cursor"), args.limit()?)
                .await?;
            let more = if page.next.is_some() { ":more" } else { "" };
            Ok(done(
                &scope.text(),
                &format!("files-list:{}{more}", page.entries.len()),
            ))
        })
    }
}

/// `files.get`: the entry exists and may be read; the answer is its id.
pub(crate) struct Get;

impl Keyed for Get {
    fn key(&self) -> &str {
        COMMAND_GET
    }
}

impl FilesCommand for Get {
    fn run<'a>(&'a self, files: &'a Files<'a>, c: &'a Invocation) -> Reply<'a> {
        Box::pin(async move {
            let args = Args::of(c, &GET_ARGS)?;
            no_expect(c)?;
            let found = files.get(&args.entry("id")?).await?;
            Ok(done(&found.id.0, "entry-found"))
        })
    }
}
