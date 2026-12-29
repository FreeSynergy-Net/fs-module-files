//! The module sheet `commands.toml` (S1 of the members head) is read by the fsp reader, and its member keys are the ones the host takes.

use fs_format_fsp::parse_module;

fn sheet() -> fs_format_fsp::ModuleSheet {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../commands.toml"))
        .expect("the sheet is in the repo root");
    parse_module(&text).expect("the sheet is read by fsp")
}

#[test]
fn the_three_member_kinds_carry_the_member_keys() {
    let sheet = sheet();
    for name in ["directory", "file", "link"] {
        let kind = sheet
            .kinds
            .iter()
            .find(|k| k.kind == name)
            .unwrap_or_else(|| panic!("kind {name}"));
        let member = kind
            .member
            .as_ref()
            .unwrap_or_else(|| panic!("{name} is a member kind"));
        assert_eq!(member.of, "Directory", "{name}");
        assert_eq!(member.parent, "parent", "{name}");
        assert_eq!(member.name_role, "name", "{name}");
        assert_eq!(member.format_role.as_deref(), Some("format"), "{name}");
        assert_eq!(member.name_space.as_deref(), Some("entries"), "{name}");
        assert_eq!(member.unique_in_parent, vec!["name".to_owned()], "{name}");
    }
}

#[test]
fn a_file_extends_the_media_base_and_the_generic_kind_entry_still_exists() {
    let sheet = sheet();
    let file = sheet.kinds.iter().find(|k| k.kind == "file").unwrap();
    assert_eq!(file.extends, vec!["MediaObject".to_owned()]);
    assert!(
        sheet.kinds.iter().any(|k| k.kind == "entry"),
        "entry goes in S2 (musts M2)"
    );
}
