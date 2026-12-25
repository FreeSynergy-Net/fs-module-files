//! `fs-files-service serve`: the options, the folder, the serving.
//!
//! Pattern: Template method over fs-rpc `run_until_signal_serving` – registers the signals, binds the socket (a second server on the
//! same socket does not start: it is served by somebody else, so one service per person), starts the heartbeat, opens the folder,
//! serves until a signal or `Control.stop`. Returns the exit code. Without the person "me" of the module person the service does not
//! start (it waits a while, then says so in one line).

use std::ffi::OsString;
use std::io::{self, Write};
use std::time::Duration;

use fs_kernel_interfaces::owner::LocalOwner;
use fs_kernel_service_shell::edge_way;
use fs_kernel_types::{CheckedName as _, ProviderName};
use fs_rpc::{
    OsUserIsPerson, PrivateDataDir, ServerIdentity, ServerOptions, Serving, Start,
    default_data_dir, run_until_signal_serving,
};

use crate::build::{NAME, build};
use crate::root::{FilesRoot, ROOT_OPTION};
use crate::wait_me::{OWNER_RETRY_EVERY, OWNER_RETRY_FOR, no_me_message, wait_for_owner};

/// The name of the module for the socket (`$XDG_RUNTIME_DIR/freesynergy/files.sock`), for `Control.version` and for the data folder
/// `modules/files`: the module name is the contract name.
pub const PROGRAM: &str = fs_files::PROVIDER;

const USAGE: &str = "fs-files-service [serve] [--socket PATH] [--data DIR] [--instance DOMAIN] [--root DIR]\nDefaults: $XDG_RUNTIME_DIR/freesynergy/files.sock, $XDG_DATA_HOME/freesynergy/modules/files, root ~/FreeSynergy/Files\nServes the form source of the module files (form rows: the entries of a folder, the root or the trash; commands files.list, files.get, files.folder.create, files.rename, files.move, files.trash, files.restore, files.delete); the actor of a request is the person of the connection.\nThe service waits up to 30 s for the person \"me\" of the module person.";

/// The words of `serve` with the data folder of this module where none was given; a leading `serve` is dropped.
fn words(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut args: Vec<OsString> = args.into_iter().collect();
    if args.first().is_some_and(|a| a == "serve") {
        args.remove(0);
    }
    if !args.iter().any(|a| a == "--data")
        && let Some(dir) = default_data_dir(&format!("modules/{PROGRAM}"))
    {
        args.push("--data".into());
        args.push(dir.into_os_string());
    }
    args
}

/// Run the server with `args` for the person `owner` names; the exit code: 0 after a signal or `--help`, 2 for a mistake in the
/// words, 1 when there is no owner or serving failed.
#[must_use]
pub fn serve_command(args: impl IntoIterator<Item = OsString>, owner: &dyn LocalOwner) -> i32 {
    serve_with(args, owner, &mut io::stderr())
}

/// [`serve_command`] with the words for the person written to `err` (a test reads them).
#[must_use]
pub fn serve_with(
    args: impl IntoIterator<Item = OsString>,
    owner: &dyn LocalOwner,
    err: &mut dyn Write,
) -> i32 {
    serve_waiting(args, owner, err, (OWNER_RETRY_EVERY, OWNER_RETRY_FOR))
}

/// [`serve_with`] with the time to wait for the person "me" as `(every, within)`; a test makes it short.
#[must_use]
pub fn serve_waiting(
    args: impl IntoIterator<Item = OsString>,
    owner: &dyn LocalOwner,
    err: &mut dyn Write,
    (every, within): (Duration, Duration),
) -> i32 {
    let (root, args) = FilesRoot::take(words(args));
    let Ok(provider) = ProviderName::parse(PROGRAM) else {
        let _ = writeln!(
            err,
            "{NAME}: the socket name of this module is no provider name"
        );
        return 2;
    };
    let options = match ServerOptions::parse(edge_way(), &provider, args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{USAGE}");
            return 0;
        }
        Err(problem) => {
            let _ = writeln!(
                err,
                "{NAME}: {problem} (the options of this service also take {ROOT_OPTION} DIR)"
            );
            return 2;
        }
    };
    let (socket, data) = (options.socket, options.data);
    // Without a "me" the service does not start: no anonymous owner, no placeholder. The module person makes "me" at its first start.
    let me = match wait_for_owner(owner, every, within) {
        Ok(me) => me,
        Err(why) => {
            let _ = writeln!(err, "{NAME}: {}", no_me_message(&why));
            return 1;
        }
    };
    // The heartbeat starts right after the bind, before the folder is opened (fs-rpc `Serving::with_heartbeat`), on every system.
    let serving =
        Serving::new(ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))).with_heartbeat();
    let data = match PrivateDataDir::prepare(&data) {
        Ok(data) => data,
        Err(why) => {
            let _ = writeln!(err, "{NAME}: {why}");
            return 1;
        }
    };
    let start = Start::new(data, OsUserIsPerson).with_owner(me);
    let served = run_until_signal_serving(&socket, serving, || async move { build(&start, &root) });
    match served {
        Ok(()) => 0,
        Err(e) if e.kind() == io::ErrorKind::Interrupted => {
            let _ = writeln!(err, "{NAME}: {e}");
            0
        }
        Err(e) => {
            let _ = writeln!(err, "{NAME}: {e}");
            1
        }
    }
}
