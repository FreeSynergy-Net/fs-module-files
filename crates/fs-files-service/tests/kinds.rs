//! The kit rows for the kind `entry`: what `commands.json` declares as kinds, and that the field that names an entry is a text of its
//! type.
//!
//! Pattern: Contract test (the rows of `fs-module`), like the kind `group` of the module group.

use fs_files_service::type_registry;
use fs_interfaces::function_sets::FunctionSets;
use fs_module::{
    CommandKind, UnsaidField, check_kind_names, check_param_fields, check_sets, read_commands,
    read_kinds,
};

const COMMANDS: &str = include_str!("../../../catalog/commands.json");

#[test]
fn the_kinds_keep_the_kit_rows() {
    let kinds = read_kinds(COMMANDS).unwrap();
    let commands = read_commands(COMMANDS, |_| CommandKind::Record).unwrap();
    assert_eq!(kinds.len(), 1);
    assert_eq!(kinds[0].object.as_deref(), Some("Entry"));
    assert_eq!(kinds[0].names.as_deref(), Some("name"));
    let types = type_registry();
    let field_of = |object: &str, field: &str| {
        let t = types.get(object)?;
        t.fields.iter().find(|f| f.name == field).cloned()
    };
    assert_eq!(check_kind_names(&kinds, field_of), []);
    assert_eq!(check_sets(&kinds, &commands, &FunctionSets::shipped()), []);
    let names_in = |kind: &str| {
        type_registry()
            .get(kind)
            .map(|t| t.fields.iter().map(|f| f.name.clone()).collect())
            .unwrap_or_default()
    };
    assert_eq!(
        check_param_fields(&commands, names_in),
        Vec::<UnsaidField>::new()
    );
}
