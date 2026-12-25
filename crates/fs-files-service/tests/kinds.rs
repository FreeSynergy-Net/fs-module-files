//! The kit rows for the kind `entry`: what `commands.json` declares as kinds, and that it joins no set yet.
//!
//! Pattern: Contract test (the rows of `fs-kernel-module`), like the kind `group` of the module group.

use fs_files_service::type_registry;
use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_module::{
    CommandKind, ModuleCatalog, UnsaidField, check_kind_names, check_param_fields, check_sets,
};
use fs_kernel_types::CheckedName;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");

#[test]
fn the_kinds_keep_the_kit_rows() {
    let catalog = ModuleCatalog::parse(COMMANDS).unwrap();
    let kinds = catalog.declared_kinds();
    let commands = catalog.declared_commands(|_| CommandKind::Record);
    assert_eq!(kinds.len(), 3, "entry, publication and place");
    assert_eq!(
        kinds[0].object.as_ref().map(CheckedName::as_str),
        Some("Entry")
    );
    // The kind names nothing for other modules yet: naming needs the set `records.read` (get, list AND search), and there is no search
    // in this slice (see CHECKLIST.md).
    assert_eq!(kinds[0].names, None);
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
