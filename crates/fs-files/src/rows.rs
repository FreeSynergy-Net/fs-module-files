//! The records of the module: an entry as a record of the form `rows`.
//!
//! Pattern: Adapter (Projection) – the `Entry` of the storage contract as a `RecordView` by the field names of
//! `catalog/forms.json` (`name`, `kind`, `size`, `modified`, `type`, `id`, `state`). A time is RFC 3339 (UTC); a folder has no size.

use fs_kernel_interfaces::module::{RecordView, Value};
use fs_kernel_storage::{Entry, Kind};

use crate::keys::STATE_TRASH;

/// Where an entry stands: in the tree, or in the trash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// In the tree.
    Living,
    /// In the trash.
    Trashed,
}

/// The word `kind` of a row.
fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::File => "file",
        Kind::Folder => "folder",
        Kind::Link => "link",
        Kind::App | Kind::Unknown => "other",
    }
}

fn value(path: &str, text: impl AsRef<str>) -> Value {
    Value::new(path, text.as_ref())
}

/// A row of an entry: `name`, `kind`, `size` (files only), `modified`, `type` (the media type, where known), `id`, and `state`
/// (the word `trash`) when it stands in the trash. The record id is the id of the entry.
#[must_use]
pub fn entry_row(e: &Entry, standing: Standing) -> RecordView {
    let mut view = RecordView::default();
    view.id.clone_from(&e.id.0);
    view.values.push(value("name", &e.name));
    view.values.push(value("kind", kind_word(e.kind)));
    if let Some(size) = e.size.filter(|_| e.kind == Kind::File) {
        view.values.push(value("size", size.to_string()));
    }
    if let Some(at) = e.modified.and_then(|t| t.to_rfc3339()) {
        view.values.push(value("modified", at));
    }
    if let Some(media) = &e.media_type {
        view.values.push(value("type", &media.0));
    }
    view.values.push(value("id", &e.id.0));
    if standing == Standing::Trashed {
        view.values.push(value("state", STATE_TRASH));
    }
    view
}
