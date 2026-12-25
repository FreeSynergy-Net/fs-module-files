//! The kind `Publication` is DATA in the sheet of the module (`catalog/commands.json`, a `[[kinds]]` entry), read by the host.
//!
//! Pattern: Contract test – the typed reader of `fs-kernel-module` reads the kind as the host will.

use fs_kernel_module::ModuleCatalog;

const SHEET: &str = include_str!("../data/commands.json");

fn publication() -> serde_json::Value {
    let root: serde_json::Value = serde_json::from_str(SHEET).expect("the sheet is JSON");
    root["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .find(|k| k["kind"] == "publication")
        .expect("the kind publication is declared")
        .clone()
}

#[test]
fn the_typed_reader_reads_the_kind_beside_entry() {
    let kinds = ModuleCatalog::parse(SHEET)
        .expect("the sheet reads")
        .declared_kinds();
    let names: Vec<String> = kinds.iter().map(|k| k.kind.to_string()).collect();
    assert!(names.contains(&"entry".to_owned()), "{names:?}");
    assert!(names.contains(&"publication".to_owned()), "{names:?}");
}

#[test]
fn the_facts_that_only_the_workflows_set_are_read_only() {
    let kind = publication();
    let fields = kind["fields"].as_array().expect("fields");
    for name in [
        "source",
        "targetFolder",
        "targetName",
        "state",
        "revision",
        "baseDigest",
    ] {
        let f = fields
            .iter()
            .find(|f| f["name"] == name)
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(
            f["read_only"], true,
            "{name} is set by the workflows, never by a plain update"
        );
    }
    let format = fields
        .iter()
        .find(|f| f["name"] == "format")
        .expect("format");
    assert!(format.get("read_only").is_none());
}

#[test]
fn it_extends_object_and_joins_no_word_until_the_host_serves_it() {
    // The service of this module is hand-written: a set joined here would promise words (`publication.create` ...) it does not
    // serve. The sets (`records`, `records.trash`; no exchange, merge or clone) are joined when the host serves the kind (card).
    let kind = publication();
    assert_eq!(kind["extends"], serde_json::json!(["Object"]));
    assert_eq!(kind["sets"], serde_json::json!([]));
}
