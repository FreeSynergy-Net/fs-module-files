//! The kind `storage-place` (object `Collection`; a granted location) is DATA in the sheet of the module (`catalog/commands.json`, a `[[kinds]]` entry).
//!
//! Pattern: Contract test – the typed reader of `fs-kernel-module` reads the kind as the host will; the rules of the paper (a place is a
//! reference to a granted folder, never a path text; save is required) are read from the data.

use fs_kernel_module::ModuleCatalog;

const SHEET: &str = include_str!("../data/commands.json");

fn place() -> serde_json::Value {
    let root: serde_json::Value = serde_json::from_str(SHEET).expect("the sheet is JSON");
    root["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .find(|k| k["kind"] == "storage-place")
        .expect("the kind storage-place is declared")
        .clone()
}

fn field(kind: &serde_json::Value, name: &str) -> serde_json::Value {
    kind["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["name"] == name)
        .unwrap_or_else(|| panic!("the field {name}"))
        .clone()
}

#[test]
fn the_typed_reader_reads_the_kind_beside_the_others() {
    let kinds = ModuleCatalog::parse(SHEET)
        .expect("the sheet reads")
        .declared_kinds();
    let names: Vec<String> = kinds.iter().map(|k| k.kind.to_string()).collect();
    for want in ["entry", "publication", "storage-place"] {
        assert!(names.contains(&want.to_owned()), "{names:?}");
    }
}

#[test]
fn the_anchor_is_made_by_the_dialog_only_and_no_field_holds_a_path() {
    let kind = place();
    let anchor = field(&kind, "anchor");
    assert_eq!(
        anchor["read_only"], true,
        "a plain update never moves a place"
    );
    assert_eq!(anchor["required"], true);
    assert_eq!(
        anchor["basic"], "reference",
        "a checked shape: a path text is refused by the type"
    );
    assert_eq!(field(&kind, "mediaKind")["basic"], "mediaType");
    assert_eq!(
        kind["object"], "Collection",
        "Place is the AS2 type of a physical location"
    );
    for f in kind["fields"].as_array().expect("fields") {
        let name = f["name"].as_str().expect("name").to_lowercase();
        assert!(
            !name.contains("path"),
            "{name}: a place is a reference to a granted folder, never a path text"
        );
    }
}

#[test]
fn saving_asks_or_is_silent_and_a_place_is_closed_to_an_ai_unless_opened() {
    let kind = place();
    let save = field(&kind, "save");
    assert_eq!(save["choices"], serde_json::json!(["ask", "silent"]));
    assert_eq!(save["required"], true);
    let open_for_ai = field(&kind, "openForAi");
    assert_eq!(open_for_ai["basic"], "flag");
    assert!(
        open_for_ai.get("required").is_none(),
        "a missing flag reads as no"
    );
}

#[test]
fn it_extends_object_and_joins_no_word_until_the_host_serves_it() {
    let kind = place();
    assert_eq!(kind["extends"], serde_json::json!(["Object"]));
    assert_eq!(kind["sets"], serde_json::json!([]));
}
