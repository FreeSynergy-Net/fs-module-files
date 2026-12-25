//! The settings of a local folder provider.
//!
//! Pattern: Parameter object – everything someone may want differently is named data with a default, read here only.

use fs_kernel_types::PersonRef;
use std::path::PathBuf;

/// Where the files live and how the provider names its own things. Build it with [`LocalConfig::new`] and change
/// the fields you need; the defaults are named below.
#[derive(Clone, Debug)]
pub struct LocalConfig {
    /// The folder whose real files are shown.
    pub root: PathBuf,
    /// Whose files these are (the person on whose behalf the provider answers).
    pub owner: PersonRef,
    /// The hidden folder inside the root that holds the id index, the trash and staged writes.
    pub hidden_dir: String,
    /// Display name of the "My files" root.
    pub mine_name: String,
    /// Display name of the trash root.
    pub trash_name: String,
    /// Files up to this many bytes get a `FileRef` (sha256); larger ones answer `None` (the contract allows it for a
    /// local disk) so that listing a folder never reads a whole video.
    pub checksum_limit: u64,
}

/// Default of [`LocalConfig::hidden_dir`]: the name the contract reserves for the file program's own folder.
pub const DEFAULT_HIDDEN_DIR: &str = fs_kernel_storage::ids::RESERVED_NAME;
/// Default of [`LocalConfig::mine_name`].
pub const DEFAULT_MINE_NAME: &str = "My files";
/// Default of [`LocalConfig::trash_name`].
pub const DEFAULT_TRASH_NAME: &str = "Trash";
/// Default of [`LocalConfig::checksum_limit`]: 64 MiB.
pub const DEFAULT_CHECKSUM_LIMIT: u64 = 64 * 1024 * 1024;
/// Default folder below the home directory.
pub const DEFAULT_ROOT_BELOW_HOME: [&str; 2] = ["FreeSynergy", "Files"];

impl LocalConfig {
    /// Settings for `root` with all defaults.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, owner: PersonRef) -> Self {
        Self {
            root: root.into(),
            owner,
            hidden_dir: DEFAULT_HIDDEN_DIR.to_owned(),
            mine_name: DEFAULT_MINE_NAME.to_owned(),
            trash_name: DEFAULT_TRASH_NAME.to_owned(),
            checksum_limit: DEFAULT_CHECKSUM_LIMIT,
        }
    }

    /// Settings for the default root `~/FreeSynergy/Files`; `None` when the system knows no home directory.
    #[must_use]
    pub fn in_home(owner: PersonRef) -> Option<Self> {
        let mut root = dirs::home_dir()?;
        root.extend(DEFAULT_ROOT_BELOW_HOME);
        Some(Self::new(root, owner))
    }
}
