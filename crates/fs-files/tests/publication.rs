//! The sheet of `Publication` resolves against the base kinds and carries exactly the fields of the draft.
//!
//! Pattern: Contract test – the kind as the host reads it.

use fs_files::{PUBLICATION_STATES, PublicationKind};

#[test]
fn the_sheet_resolves_and_extends_object() {
    let sheet = PublicationKind::sheet().expect("the sheet is whole");
    assert_eq!(sheet.parents(), [fs_types::KindName::object()]);
    assert_eq!(sheet.kind(), &PublicationKind::name());
    PublicationKind::registry().expect("it resolves against the base kinds");
}

#[test]
fn the_own_fields_are_the_facts_of_a_publication_and_nothing_else() {
    let sheet = PublicationKind::sheet().unwrap();
    assert!(sheet.own().find_field("targetName").is_some());
    for name in [
        "source",
        "format",
        "owner",
        "targetFolder",
        "targetName",
        "revision",
        "baseDigest",
        "state",
    ] {
        assert!(sheet.own().find_field(name).is_some(), "{name}");
    }
    assert!(sheet.own().find_field("content").is_none());
    assert_eq!(PUBLICATION_STATES, ["current", "rewritten", "stopped"]);
}
