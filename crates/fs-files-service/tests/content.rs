//! The text of a file: read as one record, replaced only against the revision AND the digest that were read (rows c1-c9, the security
//! rows of the card F1: binary, over the cap, a stale revision, an outside edit, a missing revision or digest).
//!
//! Pattern: Scenario tests over the core on a real temporary folder.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

mod common;

use common::{Fx, ctx, id_of, invoke, page, text};
use fs_files::CONTENT_MAX_BYTES;
use fs_kernel_interfaces::module::{ModuleCore as _, ModuleRead as _, PageQuery, Refusal, Value};
use fs_kernel_interfaces::object::Keyed as _;
use fs_kernel_interfaces::object::{Command, CommandKey, KindName};
use fs_kernel_types::CheckedName as _;
use fs_kernel_types::Utc;

/// The record of one file as the form `single-record@1.1.0` gives it: (text, revision, digest).
async fn read(fx: &Fx, id: &str) -> Result<(String, String, String), Refusal> {
    let mut q = PageQuery::default();
    q.form = "single-record@1.1.0".into();
    q.scope = id.into();
    let page = fx.core.page(&ctx(&fx.me), q).await?;
    let one = &page.records[0];
    Ok((
        text(one, "text").unwrap().to_owned(),
        text(one, "revision").unwrap().to_owned(),
        text(one, "digest").unwrap().to_owned(),
    ))
}

/// `files.content.set` with the given arguments and `expect`.
async fn set(
    fx: &Fx,
    id: &str,
    new_text: &str,
    revision: Option<&str>,
    digest: Option<&str>,
) -> Result<(), Refusal> {
    let mut sent = Command::new(
        KindName::parse("Entry").unwrap(),
        "Update",
        &CommandKey::parse("files.content.set").unwrap(),
    );
    sent.what.record = Some(id.to_owned());
    sent.what.args.push(Value::new("text", new_text));
    if let Some(d) = digest {
        sent.what.args.push(Value::new("digest", d));
    }
    sent.what.expect =
        revision.and_then(fs_kernel_interfaces::module::RevisionToken::from_wire_text);
    fx.core
        .apply(&sent.stamped_by_connection(ctx(&fx.me), Utc::from_millis(0)))
        .await
        .map(|_| ())
}

async fn hello(fx: &Fx) -> String {
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    id_of(&root, "hello.txt")
}

#[tokio::test]
async fn c1_a_file_is_read_as_text_with_its_revision_and_digest() {
    let fx = Fx::new();
    let id = hello(&fx).await;
    let (body, revision, digest) = read(&fx, &id).await.unwrap();
    assert_eq!(body, "hello");
    assert_ne!(revision, "");
    assert_eq!(digest, fs_files::digest_of(b"hello"));
}

#[tokio::test]
async fn c2_a_set_with_the_revision_and_digest_read_writes_and_keeps_blanks_and_the_last_newline() {
    let fx = Fx::new();
    let id = hello(&fx).await;
    let (_, revision, digest) = read(&fx, &id).await.unwrap();
    let new_text = "  two lines  \nand a last newline\n";
    set(&fx, &id, new_text, Some(&revision), Some(&digest))
        .await
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(fx.path().join("hello.txt")).unwrap(),
        new_text
    );
    let (again, new_revision, _) = read(&fx, &id).await.unwrap();
    assert_eq!(again, new_text);
    assert_ne!(
        new_revision, revision,
        "the revision moves with the content"
    );
}

#[tokio::test]
async fn c3_a_set_without_a_revision_or_without_a_digest_writes_nothing() {
    let fx = Fx::new();
    let id = hello(&fx).await;
    let (_, revision, digest) = read(&fx, &id).await.unwrap();
    let no_revision = set(&fx, &id, "x", None, Some(&digest)).await.unwrap_err();
    assert_eq!(no_revision.kind().key(), "revision-needed");
    assert_eq!(no_revision.status().code(), 428);
    let no_digest = set(&fx, &id, "x", Some(&revision), None).await.unwrap_err();
    assert_eq!(no_digest.kind().key(), "digest-needed");
    assert_eq!(
        std::fs::read(fx.path().join("hello.txt")).unwrap(),
        b"hello"
    );
}

#[tokio::test]
async fn c4_an_edit_from_outside_after_the_read_is_a_conflict_and_is_never_overwritten() {
    let fx = Fx::new();
    let id = hello(&fx).await;
    let (_, revision, digest) = read(&fx, &id).await.unwrap();
    // cargo fmt or git changed the file after the editor read it (same length, other bytes)
    std::fs::write(fx.path().join("hello.txt"), b"HELLO").unwrap();
    let refused = set(&fx, &id, "mine", Some(&revision), Some(&digest))
        .await
        .unwrap_err();
    assert_eq!(refused.kind().key(), "conflict");
    assert_eq!(refused.status().code(), 409);
    assert_eq!(
        std::fs::read(fx.path().join("hello.txt")).unwrap(),
        b"HELLO"
    );
}

#[tokio::test]
async fn c5_a_wrong_digest_with_the_right_revision_is_refused() {
    let fx = Fx::new();
    let id = hello(&fx).await;
    let (_, revision, _) = read(&fx, &id).await.unwrap();
    let refused = set(&fx, &id, "x", Some(&revision), Some(&"0".repeat(64)))
        .await
        .unwrap_err();
    assert_eq!(refused.kind().key(), "conflict");
    assert_eq!(
        std::fs::read(fx.path().join("hello.txt")).unwrap(),
        b"hello"
    );
}

#[tokio::test]
async fn c6_a_binary_file_is_not_read_as_text() {
    let fx = Fx::new();
    std::fs::write(fx.path().join("pic.bin"), [0x89, b'P', 0, 1, 2]).unwrap();
    std::fs::write(fx.path().join("latin.txt"), [0xe9, b'a']).unwrap();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    for name in ["pic.bin", "latin.txt"] {
        let refused = read(&fx, &id_of(&root, name)).await.unwrap_err();
        assert_eq!(refused.kind().key(), "not-text", "{name}");
        assert_eq!(refused.status().code(), 415);
    }
}

#[tokio::test]
async fn c7_a_file_above_the_cap_is_refused_and_never_cut() {
    let fx = Fx::new();
    let big = vec![b'a'; usize::try_from(CONTENT_MAX_BYTES).unwrap() + 1];
    std::fs::write(fx.path().join("big.txt"), &big).unwrap();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    let refused = read(&fx, &id_of(&root, "big.txt")).await.unwrap_err();
    assert_eq!(refused.kind().key(), "too-large");
    assert_eq!(refused.status().code(), 413);
}

#[tokio::test]
async fn c8_a_text_above_the_cap_or_with_a_nul_byte_is_not_written() {
    let fx = Fx::new();
    let id = hello(&fx).await;
    let (_, revision, digest) = read(&fx, &id).await.unwrap();
    let big = "a".repeat(usize::try_from(CONTENT_MAX_BYTES).unwrap() + 1);
    let too_large = set(&fx, &id, &big, Some(&revision), Some(&digest))
        .await
        .unwrap_err();
    assert_eq!(too_large.kind().key(), "too-large");
    let nul = set(&fx, &id, "a\0b", Some(&revision), Some(&digest))
        .await
        .unwrap_err();
    assert_eq!(nul.kind().key(), "not-text");
    assert_eq!(
        std::fs::read(fx.path().join("hello.txt")).unwrap(),
        b"hello"
    );
}

#[tokio::test]
async fn c9_a_folder_is_not_text_and_no_id_leaves_the_folder() {
    let fx = Fx::new();
    let root = page(&fx.core, &fx.me, "").await.unwrap();
    let refused = read(&fx, &id_of(&root, "Trips")).await.unwrap_err();
    assert_eq!(refused.kind().key(), "not-text");
    assert!(read(&fx, "../outside").await.is_err());
    // the plain command path still answers for the same file (the wrapper's door is the other wall)
    let found = invoke(&fx.core, &fx.me, "files.get", &hello(&fx).await, &[])
        .await
        .unwrap();
    assert_eq!(found.text, "entry-found");
}
