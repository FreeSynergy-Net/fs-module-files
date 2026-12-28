//! One command of the module as an object, and the ONE place where the commands are registered.
//!
//! Pattern: Command (handler) in a Registry, "Replace Conditional with Polymorphism" – `apply` of the door is a lookup by key, a new
//! command is a new object and one line of [`handlers`]. A command never checks rights (the door and the provider do) and never
//! reads a sender from the arguments.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::future::Future;
use std::pin::Pin;

use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};
use fs_kernel_registry::{Keyed, Registry};

use crate::tree::Files;
use crate::{bin_cmds, edit_cmds, read_cmds};

/// The answer of a command: a boxed local future (modules run in a `LocalSet`).
pub type Reply<'a> = Pin<Box<dyn Future<Output = Result<Applied, Refusal>> + 'a>>;

/// Pattern: Command (handler) – runs ONE command key ([`Keyed::key`] = the contract key) on the files.
pub trait FilesCommand: Keyed {
    /// Run the call `what` on `files`.
    fn run<'a>(&'a self, files: &'a Files<'a>, what: &'a Invocation) -> Reply<'a>;
}

/// The commands of the module, by key.
pub type Handlers = Registry<dyn FilesCommand>;

/// The answer of a command that made or changed an entry: its id and a word.
pub(crate) fn done(record: &str, word: &str) -> Applied {
    let mut done = Applied::default();
    record.clone_into(&mut done.record);
    word.clone_into(&mut done.text);
    done
}

/// Every command of the module: the ONE place of registration.
///
/// # Panics
/// Never in practice: the keys are different, non-empty constants.
#[must_use]
pub fn handlers() -> Handlers {
    let all: [Box<dyn FilesCommand>; 9] = [
        Box::new(read_cmds::List),
        Box::new(read_cmds::Get),
        Box::new(edit_cmds::FolderCreate),
        Box::new(edit_cmds::Rename),
        Box::new(edit_cmds::Move),
        Box::new(edit_cmds::ContentSet),
        Box::new(bin_cmds::Trash),
        Box::new(bin_cmds::Restore),
        Box::new(bin_cmds::Delete),
    ];
    let mut handlers = Handlers::new();
    for one in all {
        handlers
            .register(one)
            .expect("the command keys are different, non-empty constants");
    }
    handlers
}
