//! Sorting and paging of a list.
//!
//! Pattern: Strategy (the order comes from the request) – the cursor is the offset of the next entry, so a page needs
//! no state on our side.

use fs_kernel_storage::{Entry, Error, Kind, PageReq, Result, Sort};
use fs_kernel_types::{Page, PageCursor, Problem};
use std::cmp::Reverse;

/// Most entries one page may hold (the contract says 1 to 1000).
const MAX_PAGE: usize = 1000;

/// A page holds 1 to 1000 entries.
///
/// # Errors
/// `Invalid` for any other size.
pub fn check_size(req: &PageReq) -> Result<()> {
    if (1..=MAX_PAGE).contains(&req.size) {
        Ok(())
    } else {
        Err(Error::Invalid(vec![Problem {
            field: "size".into(),
            reason: "range".into(),
        }]))
    }
}

/// Sort `items` by the request and cut the page the cursor asks for.
#[must_use]
pub fn page_of(mut items: Vec<Entry>, req: &PageReq) -> Page<Entry> {
    match req.sort {
        Sort::Name => items.sort_by_cached_key(|e| {
            (
                e.kind != Kind::Folder,
                e.name.to_lowercase(),
                e.name.clone(),
            )
        }),
        Sort::Modified => items.sort_by_cached_key(|e| {
            (
                Reverse(e.modified.as_ref().map(fs_kernel_types::Utc::millis)),
                e.name.clone(),
            )
        }),
        Sort::Size => {
            items.sort_by_cached_key(|e| (Reverse(e.size.unwrap_or(0)), e.name.clone()));
        }
    }
    let start = req
        .cursor
        .as_ref()
        .and_then(|c| c.0.parse::<usize>().ok())
        .unwrap_or(0)
        .min(items.len());
    let end = start.saturating_add(req.size).min(items.len());
    let next = (end < items.len()).then(|| PageCursor(end.to_string()));
    Page {
        items: items.drain(start..end).collect(),
        next,
    }
}
