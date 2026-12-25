//! The rights of the files module, for `fs_rpc::Guarded`.
//!
//! Pattern: Strategy – the `RightsRules` of the entries: reading and writing only the owner (the person "me" of this installation),
//! on a living connection, as a person themselves (`Context::in_person`): a bot, an AI, a run on the person's seat and every actor not
//! proven a person are refused. Honest: the transport admits only the OS user of the service, so these rules are the second lock. The
//! commands the rules know are exactly the ones `catalog/commands.json` declares (the embedded copy): any other is denied (`NO_RULE`,
//! fail closed). What a command needs beyond that (the entry exists, the name is free) is the provider's answer, asked ONCE.

use std::collections::BTreeSet;

use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Allowed, Ask, Caller, Context, Denied, HiddenReason, READ_COMMAND, REVERT_COMMAND, RightsRules,
    START_COMMAND, Verdict, WATCH_COMMAND,
};
use fs_kernel_module::{CommandKind, ModuleCatalog};
use fs_kernel_types::{CheckedName as _, PersonRef};

/// The reason when the caller is not proven a person.
pub const NOT_A_PERSON: Denied = Denied::fixed("not-a-person");
/// The reason when there is no living connection behind the context.
pub const NO_CONNECTION: Denied = Denied::fixed("no-connection");
/// The reason when the command has no rule (it is not declared by the module).
pub const NO_RULE: Denied = Denied::fixed("no-rule");
/// The reason when the context acts for another person than the owner of this installation.
pub const NOT_THE_OWNER: Denied = Denied::fixed("not-the-owner");

/// The rules of the files module: the owner, and only the owner.
#[derive(Clone, Debug)]
pub struct FilesRules {
    owner: PersonRef,
    /// The keys of the commands the module declares: the only ones that have a rule.
    ruled: BTreeSet<String>,
}

impl FilesRules {
    /// The rules for the installation whose person is `owner`, over the embedded `commands.json`.
    ///
    /// Fail closed: if the embedded file cannot be read (a broken build), the rules know no command, so EVERY ask is denied
    /// (`NO_RULE`) and every field is hidden; nothing panics.
    #[must_use]
    pub fn new(owner: PersonRef) -> Self {
        Self::over(owner, include_str!("../data/commands.json"))
    }

    /// The rules for `owner` over the declaration `commands_json`; text that does not read as a declaration gives rules that
    /// deny everything.
    #[must_use]
    pub fn over(owner: PersonRef, commands_json: &str) -> Self {
        let ruled = ModuleCatalog::parse(commands_json)
            .map(|catalog| catalog.declared_commands(|_| CommandKind::Set))
            .map_or_else(
                |_| BTreeSet::new(),
                |commands| {
                    // the words of the door itself (reading a record, watching, taking back, starting a run) are asked too
                    let door = [READ_COMMAND, WATCH_COMMAND, REVERT_COMMAND, START_COMMAND]
                        .map(str::to_owned);
                    commands
                        .into_iter()
                        .map(|c| c.key.as_str().to_owned())
                        .chain(door)
                        .collect()
                },
            );
        Self { owner, ruled }
    }

    /// Why `who` may not, or `None` if `who` is the owner.
    fn refusal(&self, who: &Context) -> Option<Denied> {
        if self.ruled.is_empty() {
            return Some(NO_RULE);
        }
        if !who.in_person() {
            return Some(NOT_A_PERSON);
        }
        if !matches!(who.caller(), Caller::Connection { .. }) {
            return Some(NO_CONNECTION);
        }
        (who.person() != &self.owner).then_some(NOT_THE_OWNER)
    }
}

impl Decide<Ask<'_>> for FilesRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Verdict {
        if !self.ruled.contains(ask.command) {
            return Ruling::No(NO_RULE);
        }
        self.refusal(ask.who)
            .map_or(Ruling::Yes(Allowed::new()), Ruling::No)
    }
}

impl RightsRules for FilesRules {
    fn hidden(&self, who: &Context, _record: &str, _field: &str) -> Option<HiddenReason> {
        self.refusal(who).map(|_| HiddenReason::NoRight)
    }
}
