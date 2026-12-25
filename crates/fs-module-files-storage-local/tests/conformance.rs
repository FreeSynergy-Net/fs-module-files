//! The conformance kit of `fs-kernel-storage`, run against a local folder.
//!
//! Pattern: Template method (the kit's `run`) with a table of named skips: a rule either passes or is listed in
//! `SKIPS` with the reason; a failing rule that is not listed fails this test.

use fs_kernel_storage::conformance::{Fixture, run};
use fs_kernel_storage::{
    Ctl, Delete, EntryId, EntryName, Kind, MemSource, OnConflict, StorageProvider, WriteOpts,
    sample,
};
use fs_kernel_types::PersonRef;
use fs_module_files_storage_local::{LocalConfig, LocalFolder};

/// Rules a single-person local folder cannot meet, each with the reason. Matching is by rule-name prefix.
const SKIPS: &[(&str, &str)] = &[
    (
        "rights.",
        "no rights model: one folder belongs to one person, the OS decides who may open it",
    ),
    (
        "local.import-only",
        "a local folder is the writable files root here, not a foreign import source",
    ),
    (
        "roots.shape",
        "no group roots: groups are the module's business, not the folder's",
    ),
    (
        "stat.by-ref.own-first",
        "needs a group root next to the person's own: groups are the module's business, not the folder's",
    ),
    (
        "owner.kinds",
        "no group owners: every entry belongs to the one configured person",
    ),
    (
        "tree.files",
        "needs the group folder and a link of the sample world",
    ),
    (
        "replace.only-files",
        "needs the sample's link entry; the refusal of a link is covered by the own test in replace.rs",
    ),
    (
        "link.never-followed",
        "needs the sample's link entry; symlinks are covered by the own tests",
    ),
    ("changes.", "sweeps over other persons' and group entries"),
    (
        "scope.generator",
        "the sample's third capture lies in the group folder",
    ),
    ("operator.log", "needs an operator and group content"),
    (
        "matrix:",
        "the rights matrix is built on the sample's group root, persons and links",
    ),
];

fn names(root: &std::path::Path, who: &PersonRef) -> LocalFolder {
    let mut cfg = LocalConfig::new(root, who.clone());
    // The kit finds its sample by these display names.
    "Meine Dateien".clone_into(&mut cfg.mine_name);
    "Papierkorb".clone_into(&mut cfg.trash_name);
    LocalFolder::open(cfg).expect("open")
}

async fn put(p: &LocalFolder, at: &EntryId, name: &str, generator: Option<&str>) -> EntryId {
    let o = WriteOpts {
        on_conflict: OnConflict::Fail,
        media_type: None,
        generator: generator.map(|g| g.try_into().expect("generator")),
    };
    let body = format!("sample content of {name}\n").repeat(3).into_bytes();
    let n = EntryName::new(name).expect("name");
    p.write(at, &n, &mut MemSource::from(body), o, &Ctl::none())
        .await
        .expect("write")
        .id
}

async fn dir(p: &LocalFolder, at: &EntryId, name: &str) -> EntryId {
    let n = EntryName::new(name).expect("name");
    p.create(at, &n, Kind::Folder, OnConflict::Fail)
        .await
        .expect("create")
        .id
}

/// The sample of the kit, as far as one person's folder can hold it.
async fn anna_world(root: &std::path::Path, who: &PersonRef) -> LocalFolder {
    let p = names(root, who);
    let mine = p.roots().await.expect("roots")[0].id.clone();
    let dok = dir(&p, &mine, "Dokumente").await;
    let bild = dir(&p, &mine, "Bilder").await;
    let musik = dir(&p, &mine, "Musik").await;
    put(&p, &mine, "Aufnahme-1.png", Some("capture")).await;
    put(&p, &bild, "Aufnahme-2.png", Some("capture")).await;
    for n in ["Lebenslauf.pdf", "Notizen.md", "Budget.ods"] {
        put(&p, &dok, n, None).await;
    }
    for n in ["Urlaub.jpg", "Logo.svg"] {
        put(&p, &bild, n, None).await;
    }
    put(&p, &musik, "Lied.ogg", None).await;
    let alt = put(&p, &dok, "Alt.txt", None).await;
    p.delete(&alt, Delete::Trash).await.expect("trash");
    p
}

#[tokio::test]
async fn the_kit_passes_or_is_skipped_by_name() {
    let s = sample();
    let report = run(&|| {
        let dirs: Vec<_> = (0..7).map(|_| tempfile::tempdir().expect("dir")).collect();
        // The kit's closure runs inside a runtime: build the world on a thread of its own.
        let anna = std::thread::scope(|sc| {
            sc.spawn(|| {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .build()
                    .expect("rt");
                rt.block_on(anna_world(dirs[0].path(), &s.anna))
            })
            .join()
            .expect("world")
        });
        let other = |i: usize, who: &PersonRef| {
            Box::new(names(dirs[i].path(), who)) as Box<dyn StorageProvider>
        };
        // The temp dirs live as long as the process: the kit runs while the test runs.
        let fx = Fixture {
            anna: Box::new(anna),
            ben: other(1, &s.ben),
            fremd: other(2, &s.fremd),
            admin: other(3, &s.admin),
            operator: other(4, &s.operator),
            bot: other(5, &s.bot),
            local: other(6, &s.anna),
            bot_ref: s.bot.clone(),
        };
        std::mem::forget(dirs);
        fx
    })
    .await;
    let unexplained: Vec<_> = report
        .failures()
        .iter()
        .filter(|r| !SKIPS.iter().any(|(prefix, _)| r.starts_with(prefix)))
        .collect();
    println!(
        "passed {}, failed {}",
        report.passed().len(),
        report.failures().len()
    );
    for f in report.failures() {
        println!("FAILED {f}");
    }
    assert!(
        unexplained.is_empty(),
        "failed without a named skip: {unexplained:?}"
    );
}
