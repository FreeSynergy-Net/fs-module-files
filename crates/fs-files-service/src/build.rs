//! The ONE way the files module comes into being, for both composition roots: the service binary (`serve.rs`) and the maker of a
//! linked program (`maker.rs`).
//!
//! Pattern: Factory Method – the owner (ready, never asked for here), the folder and the connection ports come from the composition
//! root; no owner, no home directory or a folder that cannot be opened make no module. Deviation from the module group: the module
//! keeps no store of its own in its data folder (the index of ids and the trash live in the hidden folder of the shown folder, see
//! `fs-module-files-storage-local`), so nothing is written into the data folder (the service creates it if it is missing and makes it private at its start, `PrivateDataDir`; a link, a foreign folder or an ancestor others can change stops the start).

use std::io;
use std::sync::Arc;

use fs_components_words::ProcessEnv;
use fs_kernel_storage::ByteCount;
use fs_module_files_storage_blobs::{BlobLimits, LocalBlobs};
use fs_module_files_storage_local::LocalFolder;
use fs_rpc::{Ports, Start};

use crate::core::FilesCore;
use crate::root::FilesRoot;
use crate::rules::FilesRules;
use crate::service::FilesService;
use crate::start_words::open_problem;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-files-service";

/// The most bytes one stored blob may have, until a setting says otherwise (data, with the store's own ceiling above it).
const BLOB_MAX_BYTES: u64 = 1024 * 1024 * 1024;

/// The folder of the blob store inside the data folder of the module.
pub(crate) const BLOBS_DIR: &str = "blobs";

/// The module over the folder `root` as the person the start value names. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is opened then), the system knows no home directory for the default folder, or the folder
/// does not open (an id index that cannot be read is said with its path and the way out, `open_problem`).
pub fn build(start: &Start, root: &FilesRoot) -> io::Result<FilesService<LocalFolder>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let config = root.config(me.clone()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "the system knows no home directory: name a folder with --root",
        )
    })?;
    let shown = config.root.clone();
    let folder = LocalFolder::open(config)
        .map_err(|e| io::Error::other(open_problem(&shown, &e, &ProcessEnv)))?;
    // The blob store lives in the data folder of the module (private, made at the start), never in the shown folder. A store that
    // belongs to another person, or a disk that refuses it, stops the start.
    let blobs_at = start.data().path().join(BLOBS_DIR);
    let blobs = LocalBlobs::open(
        &blobs_at,
        me.clone(),
        BlobLimits {
            max_bytes: ByteCount::new(BLOB_MAX_BYTES),
        },
    )
    .map_err(|e| {
        io::Error::other(format!(
            "the blob store {} does not open: {e}",
            blobs_at.display()
        ))
    })?;
    let folder = folder.with_blobs(blobs);
    let core = FilesCore::over(Arc::new(folder), Box::new(FilesRules::new(me)));
    Ok(build_over(core, ports))
}

/// A core (over any provider) behind the door.
///
/// # Panics
/// Outside a `LocalSet`.
#[must_use]
pub fn build_over<P: fs_kernel_storage::StorageProvider + 'static>(
    core: FilesCore<P>,
    ports: Ports,
) -> FilesService<P> {
    FilesService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
