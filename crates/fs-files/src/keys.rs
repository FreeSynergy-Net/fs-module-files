//! What the module says about itself: the names of `catalog/forms.json` and `catalog/commands.json` as constants.
//!
//! Pattern: Registry of names (constants only) – the one place of every key the module serves; the catalog files repeat them and a
//! test holds the two equal.

/// Who the service says it is in `hello`; the module name, the contract and the socket name (`files.sock`).
pub const PROVIDER: &str = "files";
/// The level of `FormSource` this module says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The entries of a folder as rows; `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// The most rows of one page (and the page when the caller names no limit); the storage contract allows 1000.
pub const PAGE_MAX: u32 = 500;
/// The word `state` of an entry in the trash.
pub const STATE_TRASH: &str = "trash";

/// The refusal word of an entry that stands where a folder is wanted; the host says the text of this name (`texts/`).
pub const NOT_A_FOLDER: &str = "files-not-a-folder";

/// `files.list`: one page of a folder, the root or the trash (read).
pub const COMMAND_LIST: &str = "files.list";
/// `files.get`: one entry by id (read).
pub const COMMAND_GET: &str = "files.get";
/// `files.folder.create`: a new folder (write).
pub const COMMAND_FOLDER_CREATE: &str = "files.folder.create";
/// `files.rename`: a new name in the same folder (write).
pub const COMMAND_RENAME: &str = "files.rename";
/// `files.move`: into another folder (write).
pub const COMMAND_MOVE: &str = "files.move";
/// `files.trash`: into the trash (delete).
pub const COMMAND_TRASH: &str = "files.trash";
/// `files.restore`: out of the trash (write).
pub const COMMAND_RESTORE: &str = "files.restore";
/// `files.delete`: gone for good, from the trash only (delete).
pub const COMMAND_DELETE: &str = "files.delete";

/// `files.content.set`: replace the TEXT of a file, only if its revision is the one the caller read (write, human only).
pub const COMMAND_CONTENT_SET: &str = "files.content.set";
/// The form that shows ONE file as text (`id`, `name`, `type`, `text`, `revision`); the code editor reads it as a single record.
pub const FORM_CONTENT: &str = "single-record@1.1.0";
/// The most bytes of text the module reads or writes (a file above it is refused, never cut); data of the module, 1 MiB.
pub const CONTENT_MAX_BYTES: u64 = 1_048_576;
