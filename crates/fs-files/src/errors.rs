//! The refusals the module speaks: a failure of the storage contract as the `Refusal` of the module contract.
//!
//! Pattern: Adapter – each `Error` of `fs-storage` keeps its own status; the kind is the word the host knows (`unknown-record`,
//! `conflict`, `forbidden`, `rejected`). No text of the contract is parsed, only its variants. The one `match` over the error lives
//! here and nowhere else.

#![allow(clippy::field_reassign_with_default)] // `Refusal` is `#[non_exhaustive]`: built by Default plus assignment
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_interfaces::module::{Invocation, Refusal};
use fs_storage::Error;

/// A refusal of `kind` (without the prefix of the wire), with its status and a reason for people.
#[must_use]
pub fn refuse(kind: &str, status: u16, detail: impl Into<String>) -> Refusal {
    let mut r = Refusal::default();
    kind.clone_into(&mut r.kind);
    r.status = status;
    r.detail = detail.into();
    r
}

/// None of the commands knows a compare-and-set yet: an `expect` is refused, never silently dropped.
///
/// # Errors
/// `unsupported` 501 when `expect` is given.
pub fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expect.is_some() {
        return Err(refuse(
            "unsupported",
            501,
            format!(
                "{} has no compare-and-set yet: `expect` is not taken",
                c.command
            ),
        ));
    }
    Ok(())
}

/// The kind word of an error of the storage contract.
fn kind_of(e: &Error) -> &'static str {
    match e {
        Error::NotFound(_) => "unknown-record",
        Error::NameConflict { .. } => "conflict",
        Error::Forbidden { .. } | Error::NeedsLogin => "forbidden",
        Error::Unsupported { .. } => "unsupported",
        Error::Offline | Error::Timeout => "unavailable",
        Error::BackendFailed(_) => "internal",
        _ => "rejected",
    }
}

/// An error of the storage contract as the refusal of the module contract.
#[must_use]
pub fn refusal_of(e: &Error) -> Refusal {
    let detail = match e {
        Error::NotFound(_) => "no such entry".to_owned(),
        Error::NameConflict { name } => format!("the name {name:?} is taken in that folder"),
        Error::InvalidName { name, reason } => {
            format!("the name {name:?} is not allowed: {reason:?}")
        }
        Error::NotAFolder(_) => "that entry is no folder".to_owned(),
        Error::Cycle(_) => {
            "a folder cannot go into itself or into one of its own folders".to_owned()
        }
        Error::Unsupported { capability } => format!("the storage cannot do {capability}"),
        Error::Forbidden { .. } => "not allowed".to_owned(),
        Error::BackendFailed(_) => "the storage failed".to_owned(),
        other => format!("refused: {other}"),
    };
    refuse(kind_of(e), e.status(), detail)
}
