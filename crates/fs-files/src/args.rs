//! The text arguments of the commands, and the ids, names and limits they name.
//!
//! Pattern: Builder (small checks) – every value is text; nothing is taken that is not allowed, nothing twice; an invalid value is a
//! refusal with its field and its reason. A name becomes an `EntryName` and an id an `EntryId` here, once, at the edge.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_kernel_interfaces::module::{Invocation, Refusal};
use fs_kernel_storage::{EntryId, EntryName};

use crate::errors::{refusal_of, refuse};
use crate::keys::PAGE_MAX;

/// The arguments `files.list` takes: the folder (empty = the record of the call, else the root), the trash switch, the order and paging.
pub const LIST_ARGS: [&str; 5] = ["folder", "trash", "sort", "cursor", "limit"];
/// The arguments `files.get` takes: the entry (`id`, or the record).
pub const GET_ARGS: [&str; 1] = ["id"];
/// The arguments `files.folder.create` takes: the name, and the folder it goes into (empty = the root).
pub const CREATE_ARGS: [&str; 2] = ["name", "folder"];
/// The arguments `files.rename` takes: the entry and the new name.
pub const RENAME_ARGS: [&str; 2] = ["id", "name"];
/// The arguments `files.move` takes: the entry and the folder it goes into (empty = the root).
pub const MOVE_ARGS: [&str; 2] = ["id", "to"];
/// The arguments `files.trash` takes: the entry.
pub const TRASH_ARGS: [&str; 1] = ["id"];
/// The arguments `files.restore` takes: the entry, and optionally a folder to put it into (empty = its old place).
pub const RESTORE_ARGS: [&str; 2] = ["id", "to"];
/// The arguments `files.content.set` takes: the entry, the new text and the sha256 digest of the bytes read; the revision the caller read is the `expect` of the call.
pub const CONTENT_SET_ARGS: [&str; 3] = ["id", "text", "digest"];
/// The arguments `files.delete` takes: the entry.
pub const DELETE_ARGS: [&str; 1] = ["id"];

pub(crate) fn bad(field: &str, why: impl std::fmt::Display) -> Refusal {
    refuse("bad-arguments", 400, format!("{field}: {why}"))
}

/// The arguments of one call, checked against the list the command allows.
#[derive(Debug)]
pub struct Args<'a> {
    got: BTreeMap<String, String>,
    call: &'a Invocation,
}

impl<'a> Args<'a> {
    /// The arguments of `call`; one that is not in `allowed`, or that comes twice, is refused.
    ///
    /// # Errors
    /// `bad-arguments`.
    pub fn of(call: &'a Invocation, allowed: &[&str]) -> Result<Self, Refusal> {
        let mut got = BTreeMap::new();
        for a in &call.args {
            if !allowed.contains(&a.path.as_str()) {
                return Err(bad(
                    &a.path,
                    format!("unknown argument (allowed: {})", allowed.join(", ")),
                ));
            }
            if got.insert(a.path.clone(), a.text.clone()).is_some() {
                return Err(bad(&a.path, "given twice"));
            }
        }
        Ok(Self { got, call })
    }

    /// The text of an argument, `""` when it was not given.
    #[must_use]
    pub fn text(&self, name: &str) -> &str {
        self.got.get(name).map_or("", |t| t.trim())
    }

    /// The text of an argument EXACTLY as given (no trimming: file content keeps its blanks and its last newline), `None` when absent.
    #[must_use]
    pub fn raw(&self, name: &str) -> Option<&str> {
        self.got.get(name).map(String::as_str)
    }

    /// A name argument as a checked `EntryName`.
    ///
    /// # Errors
    /// `bad-arguments` when it is missing, `rejected` when the name is not allowed.
    pub fn name(&self, field: &str) -> Result<EntryName, Refusal> {
        let text = self.got.get(field).map_or("", String::as_str);
        if text.is_empty() {
            return Err(bad(field, "is missing"));
        }
        EntryName::new(text).map_err(|e| refusal_of(&e))
    }

    /// A folder argument; empty = none (the caller takes the root).
    #[must_use]
    pub fn folder(&self, field: &str) -> Option<EntryId> {
        Some(self.text(field))
            .filter(|t| !t.is_empty())
            .map(|t| EntryId(t.to_owned()))
    }

    /// The entry the record of the call names (a gesture on a row sends the row there).
    #[must_use]
    pub fn record(&self) -> Option<EntryId> {
        self.call
            .record
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(|t| EntryId(t.to_owned()))
    }

    /// The folder of the argument `field`, else the record of the call; neither = none (the caller takes the root).
    #[must_use]
    pub fn folder_or_record(&self, field: &str) -> Option<EntryId> {
        self.folder(field).or_else(|| self.record())
    }

    /// The entry the record or the argument `field` names (the same one).
    ///
    /// # Errors
    /// Both name different entries, or neither is given.
    pub fn entry(&self, field: &str) -> Result<EntryId, Refusal> {
        match (self.record(), self.folder(field)) {
            (Some(r), Some(a)) if r != a => Err(bad(
                field,
                "`record` and the argument name different entries",
            )),
            (Some(r), _) => Ok(r),
            (None, Some(a)) => Ok(a),
            (None, None) => Err(bad(field, "is missing (or the record)")),
        }
    }

    /// The page size: 1 to `PAGE_MAX`; none = `PAGE_MAX`.
    ///
    /// # Errors
    /// `bad-arguments` for anything else.
    pub fn limit(&self) -> Result<usize, Refusal> {
        match self.text("limit") {
            "" => Ok(PAGE_MAX as usize),
            t => t
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=PAGE_MAX).contains(n))
                .map(|n| n as usize)
                .ok_or_else(|| bad("limit", format!("is a number from 1 to {PAGE_MAX}"))),
        }
    }
}
