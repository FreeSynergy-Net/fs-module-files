//! What the module offers on a page and on a row.
//!
//! Pattern: Strategy by place (data tables, no `if` chain) – the module LISTS what it offers; it checks no right (the provider and
//! the door do). Creating a folder belongs to the page of a folder or the root, never of the trash; listing (opening) to a living folder row; rename, move and trash to a living
//! row; restore and delete only to a row that stands in the trash. A command the storage cannot do (`StorageCaps`) is not offered.

use fs_kernel_storage::{Kind, StorageCaps};

use crate::keys::{
    COMMAND_DELETE, COMMAND_FOLDER_CREATE, COMMAND_LIST, COMMAND_MOVE, COMMAND_RENAME,
    COMMAND_RESTORE, COMMAND_TRASH,
};
use crate::rows::Standing;
use crate::scope::Place;

/// What the page of a folder or of the root offers: a new folder.
const ON_FOLDER_PAGE: [&str; 1] = [COMMAND_FOLDER_CREATE];
/// What a living folder offers: it can be listed (opened), and what a file offers.
const ON_LIVING_FOLDER: [&str; 4] = [COMMAND_LIST, COMMAND_RENAME, COMMAND_MOVE, COMMAND_TRASH];
/// What a living file offers.
const ON_LIVING: [&str; 3] = [COMMAND_RENAME, COMMAND_MOVE, COMMAND_TRASH];
/// What a living link or other entry offers: only the way out.
const ON_LIVING_OTHER: [&str; 1] = [COMMAND_TRASH];
/// What an entry in the trash offers.
const ON_TRASHED: [&str; 2] = [COMMAND_RESTORE, COMMAND_DELETE];

/// Whether the storage can do what the command key says.
fn can(caps: &StorageCaps, key: &str) -> bool {
    let table: [(&str, bool); 7] = [
        (COMMAND_LIST, true),
        (COMMAND_FOLDER_CREATE, caps.create),
        (COMMAND_RENAME, caps.rename),
        (COMMAND_MOVE, caps.move_to),
        (COMMAND_TRASH, caps.trash),
        (COMMAND_RESTORE, caps.restore),
        (COMMAND_DELETE, caps.trash),
    ];
    table.iter().any(|(k, ok)| *k == key && *ok)
}

/// The offers of a storage with the capabilities `caps`.
#[derive(Clone, Copy, Debug)]
pub struct Offer {
    caps: StorageCaps,
}

impl Offer {
    /// The offers of a storage that can do `caps`.
    #[must_use]
    pub fn of(caps: StorageCaps) -> Self {
        Self { caps }
    }

    fn served(&self, keys: &[&str]) -> Vec<String> {
        keys.iter()
            .filter(|k| can(&self.caps, k))
            .map(|k| (*k).to_owned())
            .collect()
    }

    /// What the page of `place` offers: a new folder on the root and on a folder, nothing on the trash.
    #[must_use]
    pub fn page(&self, place: &Place) -> Vec<String> {
        match place {
            Place::Trash => Vec::new(),
            Place::Root | Place::Folder(_) => self.served(&ON_FOLDER_PAGE),
        }
    }

    /// What a row of `kind` offers where it `standing`.
    #[must_use]
    pub fn row(&self, standing: Standing, kind: Kind) -> Vec<String> {
        match (standing, kind) {
            (Standing::Trashed, _) => self.served(&ON_TRASHED),
            (Standing::Living, Kind::Folder) => self.served(&ON_LIVING_FOLDER),
            (Standing::Living, Kind::File) => self.served(&ON_LIVING),
            (Standing::Living, _) => self.served(&ON_LIVING_OTHER),
        }
    }
}
