//! The files of `catalog/` agree with the contract and with the code: forms.txt, the capability list, the form source level, the
//! commands as the host reads them, the type catalog (golden file), and every capability is served.
//!
//! Pattern: Contract test + golden file test – the files are the declaration, `fs_kernel_interfaces`/`fs_kernel_module` the contract; `FS_BLESS=1`
//! renews `catalog/types.bin`, nothing else does.

mod common;

use std::path::PathBuf;

use common::{Fx, invoke};
use fs_files::{
    CONTENT_SET_ARGS, CREATE_ARGS, DELETE_ARGS, EntryType, GET_ARGS, LIST_ARGS, MOVE_ARGS,
    RENAME_ARGS, RESTORE_ARGS, TRASH_ARGS,
};
use fs_files_service::{read_type_catalog, type_catalog_bytes};
use fs_kernel_interfaces::capabilities::{is_known, is_well_formed};
use fs_kernel_interfaces::forms::{Art, find_key};
use fs_kernel_interfaces::object::Keyed as _;
use fs_kernel_module::{CommandKind, ModuleCatalog};
use fs_kernel_types::DescribesType as _;
use serde_json::Value;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");
const FORMS: &str = include_str!("../../../catalog/forms.json");

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn commands() -> Vec<Value> {
    json(COMMANDS)["commands"].as_array().unwrap().clone()
}

fn keys() -> Vec<String> {
    commands()
        .iter()
        .map(|c| c["capability"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_forms_agree_with_forms_txt() {
    for f in json(FORMS).as_array().unwrap() {
        let key = format!(
            "{}@{}",
            f["name"].as_str().unwrap(),
            f["version"].as_str().unwrap()
        );
        let form = find_key(&key).unwrap_or_else(|| panic!("{key} is no form of forms.txt"));
        for (name, mapped) in f["map"].as_object().unwrap() {
            let channel = form
                .channel(name)
                .unwrap_or_else(|| panic!("{key}: `{name}` is no channel"));
            let fields: Vec<String> = match mapped {
                Value::String(s) => vec![s.clone()],
                Value::Array(a) => a.iter().map(|s| s.as_str().unwrap().to_owned()).collect(),
                _ => panic!("{key}: `{name}`"),
            };
            assert!(
                channel.count.allows(fields.len()),
                "{key}: `{name}` maps {}",
                fields.len()
            );
            if channel.accepts(Art::Command) {
                assert!(
                    fields.iter().all(|c| keys().contains(c)),
                    "{key}: `{name}` maps {fields:?}, no command of commands.json"
                );
            }
        }
        for c in form.required() {
            assert!(
                f["map"].get(&c.name).is_some(),
                "{key}: required channel `{}` is not mapped",
                c.name
            );
        }
    }
}

/// The topic `files` is on the list of fs-kernel-interfaces; the eight command keys are the additive change of the branch
/// `unreviewed/capabilities-files-keys` of fs-kernel-interfaces. Until a release carries them they are the ONLY keys that are not
/// known (the starter drops a command whose key is unknown); once known, this test stays green.
#[test]
fn the_capability_is_on_the_list_and_only_the_files_keys_are_pending() {
    assert!(
        is_known("files") && is_well_formed("files"),
        "the topic `files` is the capability of this module"
    );
    assert_eq!(json(COMMANDS)["provides"][0], "files");
    let unknown: Vec<String> = keys().into_iter().filter(|k| !is_known(k)).collect();
    assert!(
        unknown
            .iter()
            .all(|k| k.starts_with("files.") && is_well_formed(k)),
        "keys that are neither known nor files keys: {unknown:?}"
    );
    assert_eq!(
        json(COMMANDS)["form_source_level"].as_u64(),
        Some(u64::from(fs_kernel_interfaces::forms::FORM_SOURCE_LEVEL))
    );
    ModuleCatalog::parse(COMMANDS)
        .expect("the host reads the commands")
        .declared_commands(|_| CommandKind::Record);
}

#[test]
fn the_argument_lists_are_the_parameters_of_the_file() {
    let names = |k: &str| -> Vec<String> {
        let c = commands()
            .into_iter()
            .find(|c| c["capability"] == k)
            .unwrap();
        c["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["path"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names("files.list"), LIST_ARGS);
    assert_eq!(names("files.get"), GET_ARGS);
    assert_eq!(names("files.folder.create"), CREATE_ARGS);
    assert_eq!(names("files.rename"), RENAME_ARGS);
    assert_eq!(names("files.move"), MOVE_ARGS);
    assert_eq!(names("files.content.set"), CONTENT_SET_ARGS);
    assert_eq!(names("files.trash"), TRASH_ARGS);
    assert_eq!(names("files.restore"), RESTORE_ARGS);
    assert_eq!(names("files.delete"), DELETE_ARGS);
}

#[tokio::test]
async fn every_capability_of_the_file_is_served_and_nothing_else_is() {
    let fx = Fx::new();
    assert_eq!(keys().len(), 9);
    for key in keys() {
        let said = invoke(&fx.core, &fx.me, &key, "", &[]).await;
        // An empty call is refused for its arguments or runs (list), never as "no such command".
        let kind = said.err().map(|r| r.kind().key().to_owned());
        assert_ne!(
            kind.as_deref(),
            Some("unknown-command"),
            "{key} is declared but not served"
        );
    }
    let none = invoke(&fx.core, &fx.me, "files.nothing", "", &[]).await;
    assert_eq!(none.unwrap_err().kind().key(), "unknown-command");
}

fn file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../catalog/types.bin")
}

#[test]
fn types_bin_is_what_the_code_writes_and_reads_back() {
    let bytes = type_catalog_bytes();
    if std::env::var_os("FS_BLESS").is_some() {
        std::fs::write(file(), &bytes).unwrap();
        std::fs::write(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/types.bin"),
            &bytes,
        )
        .unwrap();
    }
    assert!(
        std::fs::read(file()).expect("catalog/types.bin is missing: FS_BLESS=1 creates it")
            == bytes,
        "types.bin differs: FS_BLESS=1 renews it"
    );
    let registry = read_type_catalog(&bytes).unwrap();
    let read = registry.get("Entry").expect("the type Entry");
    assert_eq!(read.fields.len(), EntryType::describe().fields.len());
    assert!(read_type_catalog(&bytes[..bytes.len() / 2]).is_err());
}

/// A row may only be asked what the form lists as an action: opening a folder is one of them.
#[test]
fn the_form_lists_files_list_as_an_action_of_a_row() {
    let forms: serde_json::Value = serde_json::from_str(FORMS).unwrap();
    let actions = forms[0]["map"]["actions"].as_array().unwrap();
    assert!(actions.iter().any(|a| a == "files.list"), "{actions:?}");
}
