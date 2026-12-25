//! The description of an entry: what a generated frontend is told.
//!
//! Pattern: Registry entry (trait first) – [`EntryType`] implements `DescribesType` from `fs-types`, so `TypeRegistry::register::<T>()`
//! puts it in the catalog the module serves. The fields are the text values of the rows; labels are `entry.<field>`.

use fs_kernel_types::{BasicType, DescribesType, FieldDescription, TypeDescription};

use crate::keys::STATE_TRASH;

/// The name of the type of an entry in the catalog (AS2: a file is a `Document`, a folder a `Collection`).
pub const ENTRY: &str = "Entry";
/// The module that owns it.
pub const PROGRAM: &str = "fs-files";
/// The words of `kind` in a row.
pub const KIND_WORDS: [&str; 4] = ["file", "folder", "link", "other"];

/// The entry as a data type, as far as this module shows it.
pub struct EntryType;

impl DescribesType for EntryType {
    fn describe() -> TypeDescription {
        let field =
            |name: &str, basic| FieldDescription::new(name, basic).label(&format!("entry.{name}"));
        TypeDescription::new(
            ENTRY,
            PROGRAM,
            "ActivityStreams 2 Document or Collection",
            "entry",
        )
        .field(field("name", BasicType::Text).required())
        .field(
            field("kind", BasicType::Choice)
                .choices(&KIND_WORDS)
                .read_only(),
        )
        .field(field("size", BasicType::Integer).read_only())
        .field(field("modified", BasicType::DateTime).read_only())
        .field(field("type", BasicType::Text).read_only())
        .field(field("id", BasicType::Text).read_only())
        .field(
            field("state", BasicType::Choice)
                .choices(&[STATE_TRASH])
                .read_only(),
        )
    }
}
