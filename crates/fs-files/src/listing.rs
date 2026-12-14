//! One page of a place: its entries and where the next page starts.
//!
//! Pattern: Value object – what `Files::list` answers; it turns itself into rows, each dressed with what it offers.

use fs_kernel_interfaces::module::RecordView;
use fs_kernel_storage::Entry;

use crate::offer::Offer;
use crate::rows::{Standing, entry_row};

/// The page of a place: its entries, and where the next page starts.
#[derive(Debug)]
pub struct Listing {
    /// The entries of the page.
    pub entries: Vec<Entry>,
    /// The cursor of the next page, `None` = the last page.
    pub next: Option<String>,
    /// Where the entries stand.
    pub standing: Standing,
}

impl Listing {
    /// The rows of the page, each with what it offers.
    #[must_use]
    pub fn records(&self, offer: &Offer) -> Vec<RecordView> {
        self.entries
            .iter()
            .map(|e| {
                let mut row = entry_row(e, self.standing);
                row.may = offer.row(self.standing, e.kind);
                row
            })
            .collect()
    }
}
