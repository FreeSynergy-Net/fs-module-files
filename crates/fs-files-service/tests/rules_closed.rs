//! The rules of the files module fail closed: a declaration that cannot be read denies every ask and hides every field.
//!
//! Pattern: Contract test – the one door of `FilesRules`, asked as a person on a living connection.

use fs_files_service::{FilesRules, NO_RULE};
use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Actor, Ask, Caller, Context, HiddenReason, READ_COMMAND, RightsRules,
};
use fs_kernel_storage::sample;
use fs_types::Utc;

fn ctx(who: &fs_kernel_storage::PersonRef) -> Context {
    Context::from_connection(
        Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        },
        Actor::Person,
        who.clone(),
    )
}

#[test]
fn a_broken_declaration_denies_everything_and_does_not_panic() {
    let anna = sample().anna;
    let rules = FilesRules::over(anna.clone(), "this is no declaration");
    let who = ctx(&anna);
    for command in ["files.list", "read", "files.delete", "anything"] {
        let ask = Ask::new(&who, command, None, Utc::from_millis(0));
        assert_eq!(rules.decide(&ask), Ruling::No(NO_RULE), "{command}");
    }
    assert_eq!(
        rules.hidden(&who, "r", "f"),
        Some(HiddenReason::NoRight),
        "the owner sees nothing either"
    );
}

#[test]
fn the_embedded_declaration_lets_the_owner_read() {
    let anna = sample().anna;
    let rules = FilesRules::new(anna.clone());
    let who = ctx(&anna);
    let ask = Ask::new(&who, READ_COMMAND, None, Utc::from_millis(0));
    assert!(matches!(rules.decide(&ask), Ruling::Yes(_)));
    let other = ctx(&sample().ben);
    let ask = Ask::new(&other, READ_COMMAND, None, Utc::from_millis(0));
    assert!(matches!(rules.decide(&ask), Ruling::No(_)));
}
