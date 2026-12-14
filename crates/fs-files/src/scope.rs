//! The scope of a page or a list: which folder, and in which order.
//!
//! Pattern: Value object with a Guard in its only constructor (parse, don't validate) – the text of a scope is `""` or `root` (the
//! root of the files), `folder?id=<entry id>`, `trash`, each with an optional `&sort=name|modified|size`. A folder is named by the
//! id of its entry, never by a path.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_storage::{EntryId, Sort};

use crate::errors::refuse;

/// The words of the sort orders the storage contract has, in the order of its enum.
const SORTS: [(&str, Sort); 3] = [
    ("name", Sort::Name),
    ("modified", Sort::Modified),
    ("size", Sort::Size),
];

/// A sort order as the word of the scope and of the command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortWord(Sort);

impl SortWord {
    /// The order a word names; empty = by name. A sort by type is not in the contract (an order must run over pages).
    ///
    /// # Errors
    /// `bad-arguments` for any other word.
    pub fn parse(word: &str) -> Result<Self, Refusal> {
        if word.is_empty() {
            return Ok(Self(Sort::Name));
        }
        SORTS
            .iter()
            .find(|(w, _)| *w == word)
            .map(|(_, s)| Self(*s))
            .ok_or_else(|| refuse("bad-arguments", 400, "sort is name, modified or size"))
    }

    /// The order for the contract.
    #[must_use]
    pub fn order(self) -> Sort {
        self.0
    }

    fn word(self) -> &'static str {
        SORTS
            .iter()
            .find(|(_, s)| *s == self.0)
            .map_or("name", |(w, _)| w)
    }
}

/// Which place of the files a scope names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The root of the files (the "My files" root of the provider).
    Root,
    /// One folder, by the id of its entry.
    Folder(EntryId),
    /// The trash (the top level of what was trashed).
    Trash,
}

/// A place and an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    /// The place.
    pub place: Place,
    /// The order.
    pub sort: SortWord,
}

impl Scope {
    /// A scope of `place` by name.
    #[must_use]
    pub fn of(place: Place) -> Self {
        Self {
            place,
            sort: SortWord(Sort::Name),
        }
    }

    /// The scope a text names.
    ///
    /// # Errors
    /// `unknown-scope` for a head, a key or a folder id that is not one; `bad-arguments` for a bad sort.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        let (head, query) = text.split_once('?').unwrap_or((text, ""));
        let (mut id, mut sort) = (None, SortWord(Sort::Name));
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            match key.as_ref() {
                "id" => id = Some(value.into_owned()),
                "sort" => sort = SortWord::parse(&value)?,
                other => return Err(unknown(format!("no key {other:?} in a scope of the files"))),
            }
        }
        let place = match (head, id) {
            ("" | "root", None) => Place::Root,
            ("trash", None) => Place::Trash,
            ("folder", Some(id)) if !id.is_empty() => Place::Folder(EntryId(id)),
            _ => {
                return Err(unknown(format!(
                    "the scopes are root, trash and folder?id=..., not {text:?}"
                )));
            }
        };
        Ok(Self { place, sort })
    }

    /// The text of the scope, as the form takes it.
    #[must_use]
    pub fn text(&self) -> String {
        let head = match &self.place {
            Place::Root => "root".to_owned(),
            Place::Trash => "trash".to_owned(),
            Place::Folder(id) => format!(
                "folder?id={}",
                form_urlencoded::byte_serialize(id.as_str().as_bytes()).collect::<String>()
            ),
        };
        let glue = if head.contains('?') { '&' } else { '?' };
        format!("{head}{glue}sort={}", self.sort.word())
    }
}

fn unknown(detail: String) -> Refusal {
    refuse("unknown-scope", 404, detail)
}
