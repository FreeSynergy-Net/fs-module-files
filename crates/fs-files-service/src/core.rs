//! The files module as a `ModuleCore` for `fs_rpc::Guarded`: the form `rows` (the entries of a folder, the root or the trash) and the
//! commands `files.list`, `files.get`, `files.folder.create`, `files.rename`, `files.move`, `files.trash`, `files.restore`,
//! `files.delete`, and nothing else.
//!
//! Pattern: Adapter + Factory – binds `FormSource` (`page`, `invoke`) to the trait `StorageProvider` (generic, so any provider of the
//! contract runs the very same core). The provider is asked FOR EACH REQUEST as the person of the context (`asking`): the core owns
//! no actor that anybody could change meanwhile. Rights are asked by `Guarded` (`rules.rs`) and, once more before any read, by
//! `page`; what a provider says per asker is its own. A command is a handler object (`fs_files::handlers`): `apply` only looks it up.
//! Deviation: nothing can be taken back by a change yet (no log in slice 1): `changes` is empty and `command_of` names nothing, so
//! the door answers `unknown-change` to every revert.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use std::sync::Arc;

use fs_files::{
    COMMAND_CONTENT_SET, FORM_CONTENT, FORM_ROWS, Files, Handlers, LEVEL, PROVIDER, handlers,
    refuse,
};
use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_module::{CommandKind, ModuleCatalog, declaration};
use fs_kernel_storage::StorageProvider;
use fs_kernel_types::{CheckedName as _, PersonRef, Utc};

use crate::pages::{content_form, content_page, rows_form};

/// How the provider is asked for one request: a handle of the person who asks (never shared with another request).
type Asking<P> = Box<dyn Fn(&PersonRef) -> Arc<P> + Send + Sync>;

/// The files module over one provider and the rules of who may.
pub struct FilesCore<P> {
    asking: Asking<P>,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
    commands: Handlers,
}

/// What `catalog/commands.json` declares, from the copy the crate embeds (a test holds the two equal).
fn declared() -> Declaration {
    let commands = ModuleCatalog::parse(include_str!("../data/commands.json"))
        .expect("the embedded commands.json reads")
        .declared_commands(|key| {
            // `expect` is for a command on one record: the text of a file is replaced on its record
            if key.as_str() == COMMAND_CONTENT_SET {
                CommandKind::Record
            } else {
                CommandKind::Set
            }
        });
    declaration(&commands).expect("the embedded commands.json declares every command completely")
}

impl<P: StorageProvider + 'static> FilesCore<P> {
    /// The module over a provider that serves one person (a local folder): every request is served by it; the rules refuse every
    /// other person before it is asked.
    #[must_use]
    pub fn over(provider: Arc<P>, rules: Box<dyn RightsRules>) -> Self {
        Self::asking(Box::new(move |_| Arc::clone(&provider)), rules)
    }

    /// The module over a way to ask the provider as the person of each request (a provider that serves many persons).
    #[must_use]
    pub fn asking(asking: Asking<P>, rules: Box<dyn RightsRules>) -> Self {
        Self {
            asking,
            rules,
            declared: declared(),
            commands: handlers(),
        }
    }

    /// The provider as asked by the person of this request.
    pub(crate) fn asked(&self, cx: &Context) -> Arc<P> {
        (self.asking)(cx.person())
    }
}

impl<P: StorageProvider + 'static> ModuleRead for FilesCore<P> {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let content = content_form(&q.form);
        if !content && !rows_form(&q.form) {
            return Err(refuse(
                "unknown-form",
                404,
                format!(
                    "this module draws {FORM_ROWS} (the entries of a folder) and {FORM_CONTENT} (one file as text)"
                ),
            ));
        }
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        let provider = self.asked(cx);
        if content {
            return content_page(&Files::over(&*provider), &q).await;
        }
        crate::pages::entries_page(&Files::over(&*provider), &q).await
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            "unsupported",
            501,
            "this module has no image or file field in this version",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the entry.
    }
}

impl<P: StorageProvider + 'static> ModuleCore for FilesCore<P> {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let (cx, c) = (sent.who(), &sent.command().what);
        let Some(handler) = self.commands.get(&c.command) else {
            return Err(refuse(
                "unknown-command",
                404,
                format!("no command {:?}", c.command),
            ));
        };
        let provider = self.asked(cx);
        handler.run(&Files::over(&*provider), c).await
    }

    /// No change of this module is recorded yet. The door gets no further than `command_of`, which names nothing.
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            "not-revertible",
            422,
            "taking back comes with the log of the module",
        ))
    }

    /// No change is recorded with its command (`changes` is empty): `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
