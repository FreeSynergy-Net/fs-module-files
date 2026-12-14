//! Shared by the tests: a core over a real local folder in a temporary directory, a context per person, one `page`, one `apply`.
//!
//! Pattern: Test fixture – one core over a real folder, and the helpers to ask it as a person.
#![allow(dead_code)]
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::path::Path;
use std::sync::Arc;

use fs_files_service::{FilesCore, FilesRules};
use fs_kernel_interfaces::module::{
    Actor, Applied, Caller, Context, ModuleCore, ModuleRead, Page, PageQuery, RecordView, Refusal,
    Value,
};
use fs_kernel_interfaces::object::{Command, CommandKey, KindName};
use fs_kernel_storage::{PersonRef, sample};
use fs_lib_storage_local::{LocalConfig, LocalFolder};
use fs_types::CheckedName as _;
use fs_types::Utc;

pub struct Fx {
    pub dir: tempfile::TempDir,
    pub core: FilesCore<LocalFolder>,
    pub me: PersonRef,
}

impl Fx {
    /// A folder with `hello.txt` and the folder `Trips`, shown by a core whose rules know `anna` as the owner.
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("hello.txt"), b"hello").unwrap();
        std::fs::create_dir(dir.path().join("Trips")).unwrap();
        let me = sample().anna;
        let folder = LocalFolder::open(LocalConfig::new(dir.path(), me.clone())).unwrap();
        let core = FilesCore::over(Arc::new(folder), Box::new(FilesRules::new(me.clone())));
        Self { dir, core, me }
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }
}

pub fn ctx(who: &PersonRef) -> Context {
    Context::from_connection(
        Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        },
        Actor::Person,
        who.clone(),
    )
}

pub async fn page(
    core: &FilesCore<LocalFolder>,
    who: &PersonRef,
    scope: &str,
) -> Result<Page, Refusal> {
    let mut q = PageQuery::default();
    q.form = "rows@1.0.0".into();
    q.scope = scope.into();
    core.page(&ctx(who), q).await
}

pub async fn invoke(
    core: &FilesCore<LocalFolder>,
    who: &PersonRef,
    command: &str,
    record: &str,
    args: &[(&str, &str)],
) -> Result<Applied, Refusal> {
    // What the wrapper would hand the core; the kind and activity play no part below the door.
    let mut sent = Command::new(
        KindName::parse("Entry").unwrap(),
        "Update",
        &CommandKey::parse(command).unwrap(),
    );
    sent.what.record = (!record.is_empty()).then(|| record.to_owned());
    sent.what.args = args.iter().map(|(k, v)| Value::new(k, v)).collect();
    core.apply(&sent.stamped_by_connection(ctx(who), Utc::from_millis(0)))
        .await
}

pub fn text<'a>(r: &'a RecordView, path: &str) -> Option<&'a str> {
    r.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
}

pub fn names(page: &Page) -> Vec<String> {
    page.records
        .iter()
        .map(|r| text(r, "name").unwrap().to_owned())
        .collect()
}

/// The id of the row named `name`.
pub fn id_of(page: &Page, name: &str) -> String {
    page.records
        .iter()
        .find(|r| text(r, "name") == Some(name))
        .unwrap_or_else(|| panic!("no row {name}"))
        .id
        .clone()
}
