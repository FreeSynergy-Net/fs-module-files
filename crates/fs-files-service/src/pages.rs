//! The page of the module: the entries of a place as `rows`.
//!
//! Pattern: Template Method (steps, the part this module owns) – parse the scope, read one page through the `Files` tree, dress each
//! row with what it offers. The check of rights stays in `Guarded` and the provider.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::field_reassign_with_default)] // `Page` is `#[non_exhaustive]`: built by Default plus assignment

use fs_files::{CONTENT_MAX_BYTES, Files, PAGE_MAX, Scope};
use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{Page, PageQuery, RecordView, Refusal, Value};
use fs_kernel_storage::EntryId;

/// Whether `form` names `rows@1.0` (the patch does not count).
pub(crate) fn rows_form(form: &str) -> bool {
    parse_key(form).is_some_and(|(name, v)| name == "rows" && (v.major, v.minor) == (1, 0))
}

/// One page of the scope of `q`: the rows, the cursor of the next page and what the page offers.
pub(crate) async fn entries_page(files: &Files<'_>, q: &PageQuery) -> Result<Page, Refusal> {
    let scope = Scope::parse(&q.scope)?;
    let limit = if q.limit == 0 {
        PAGE_MAX
    } else {
        q.limit.min(PAGE_MAX)
    } as usize;
    let listing = files.list(&scope, &q.cursor, limit).await?;
    let offer = files.offer();
    let mut page = Page::default();
    page.records = listing.records(&offer);
    page.next = listing.next.unwrap_or_default();
    page.may = offer.page(&scope.place);
    Ok(page)
}

/// Whether `form` names `single-record@1.1` (the patch does not count).
pub(crate) fn content_form(form: &str) -> bool {
    parse_key(form).is_some_and(|(name, v)| name == "single-record" && (v.major, v.minor) == (1, 1))
}

/// ONE file as text: the scope is the id of the entry; the record has `name`, `type`, `text`, `revision` and `digest` (the two things a
/// later `files.content.set` names), and its id is the id of the entry.
pub(crate) async fn content_page(files: &Files<'_>, q: &PageQuery) -> Result<Page, Refusal> {
    let id = q.scope.trim();
    if id.is_empty() {
        return Err(fs_files::refuse(
            "bad-arguments",
            400,
            "scope: the id of the file is missing",
        ));
    }
    let got = files
        .read_text(&EntryId(id.to_owned()), CONTENT_MAX_BYTES)
        .await?;
    let mut view = RecordView::default();
    view.id.clone_from(&got.entry.id.0);
    view.values.push(Value::new("name", &got.entry.name));
    if let Some(media) = &got.entry.media_type {
        view.values.push(Value::new("type", &media.0));
    }
    view.values.push(Value::new("text", &got.text));
    view.values
        .push(Value::new("revision", &got.revision.to_string()));
    view.values.push(Value::new("digest", &got.digest));
    let mut page = Page::default();
    page.records = vec![view];
    Ok(page)
}
