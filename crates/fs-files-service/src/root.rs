//! Which folder of the disk the module shows, as data.
//!
//! Pattern: Parameter object – the root is named data with ONE default (`~/FreeSynergy/Files`, `LocalConfig::in_home` of the
//! provider, which also holds the display names of the root and of the trash); an installation names another folder with the option
//! `--root DIR` of the service. Nothing here is a path literal.

use std::ffi::OsString;
use std::path::PathBuf;

use fs_kernel_types::PersonRef;
use fs_module_files_storage_local::LocalConfig;

/// The option of the service that names the folder.
pub const ROOT_OPTION: &str = "--root";

/// The folder the module shows: named, or the default below the home directory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilesRoot(Option<PathBuf>);

impl FilesRoot {
    /// The default folder of the provider (`~/FreeSynergy/Files`).
    #[must_use]
    pub fn standard() -> Self {
        Self(None)
    }

    /// The folder `path`.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self(Some(path.into()))
    }

    /// The settings of the provider for `owner`; `None` when the default is wanted and the system knows no home directory.
    #[must_use]
    pub fn config(&self, owner: PersonRef) -> Option<LocalConfig> {
        match &self.0 {
            Some(path) => Some(LocalConfig::new(path, owner)),
            None => LocalConfig::in_home(owner),
        }
    }

    /// Take `--root DIR` out of `args`: the root it names, and the words that are left. A `--root` without a folder is left in
    /// the words, so the option parser says it is a mistake.
    #[must_use]
    pub fn take(args: Vec<OsString>) -> (Self, Vec<OsString>) {
        let mut rest = Vec::with_capacity(args.len());
        let mut root = Self::standard();
        let mut words = args.into_iter();
        while let Some(word) = words.next() {
            if word == ROOT_OPTION {
                match words.next() {
                    Some(dir) => root = Self::at(dir),
                    None => rest.push(word),
                }
            } else {
                rest.push(word);
            }
        }
        (root, rest)
    }
}
