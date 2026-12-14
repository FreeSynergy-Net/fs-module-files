//! The maker of the files module for a program that links it in.
//!
//! Pattern: Abstract Factory (`fs_rpc::Maker`, key = provider id) over the one [`build`]. It needs the module `person` made first (the
//! root learns the owner there) and reads nothing of it. The root is the default folder (`~/FreeSynergy/Files`). The catalog is
//! compiled in from copies inside the crate (`data/`), each held byte for byte equal to the installed file by a test; the words
//! (`data/texts/`) are packed from `texts/` as the packaging step packs them, held by `tests/packed_texts.rs`.

use std::io;
use std::pin::Pin;

use fs_kernel_registry::Keyed;
use fs_lib_storage_local::LocalFolder;
use fs_rpc::{CatalogFile, Made, Maker, Start};

use crate::build::build;
use crate::root::FilesRoot;
use crate::service::FilesService;

/// The files an installed module has in its folder, with its packed words (installed below `texts/`). The list is generated.
const CATALOG: &[CatalogFile] = &include!("../data/catalog.rs");

/// The maker of the module `files` (always over the local folder).
#[derive(Clone, Copy, Debug, Default)]
pub struct FilesMaker;

/// The entry point every linked module has at its lib root: what a generated program lists.
#[must_use]
pub fn maker() -> Box<dyn Maker> {
    Box::new(FilesMaker)
}

impl Keyed for FilesMaker {
    fn key(&self) -> &str {
        fs_files::PROVIDER
    }
}

impl Maker for FilesMaker {
    fn needs(&self) -> &[&str] {
        &["person"]
    }

    fn catalog(&self) -> &'static [CatalogFile] {
        CATALOG
    }

    fn make(&self, start: Start) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn Made>>> + '_>> {
        Box::pin(async move {
            let made: Box<dyn Made> = Box::new(build(&start, &FilesRoot::standard())?);
            Ok(made)
        })
    }
}

impl Made for FilesService<LocalFolder> {}
