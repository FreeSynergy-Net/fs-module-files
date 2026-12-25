//! Every command of the shipped `catalog/commands.json` has the help the starter demands, so the host never refuses the set with
//! `command-help`.
//!
//! Pattern: Contract test – the rule is copied from the host reader (fs-kernel-starter, `registry/read.rs`, `parse`): per command a
//! `help` object with a `topic` and a `text` KEY that the words of both languages say (the starter also reads the old inline shape), none empty.

use serde_json::Value;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");
const EMBEDDED: &str = include_str!("../data/commands.json");
const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");

/// Whether the words file says `key` (`key = text`, the text not empty).
fn says(words: &str, key: &str) -> bool {
    words.lines().any(|l| {
        l.split_once(" = ")
            .is_some_and(|(id, text)| id == key && !text.trim().is_empty())
    })
}

fn help_is_valid(c: &Value) -> bool {
    let text = |v: Option<&Value>| {
        v.and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty())
    };
    let Some(h) = c.get("help") else { return false };
    let key = h.get("text").and_then(Value::as_str);
    text(h.get("topic")) && text(h.get("text")) && key.is_some_and(|k| says(EN, k) && says(DE, k))
}

fn bad_commands(file: &str) -> Vec<String> {
    let doc: Value = serde_json::from_str(file).expect("commands.json is JSON");
    let list = doc["commands"].as_array().expect("commands is a list");
    assert!(!list.is_empty(), "no commands");
    list.iter()
        .filter(|c| !help_is_valid(c))
        .map(|c| c["capability"].as_str().unwrap_or("?").to_owned())
        .collect()
}

#[test]
fn every_shipped_command_has_a_help_the_starter_reads() {
    let bad = bad_commands(COMMANDS);
    assert!(bad.is_empty(), "commands with a bad help: {bad:?}");
}

#[test]
fn the_embedded_copy_is_the_shipped_file() {
    assert_eq!(
        EMBEDDED, COMMANDS,
        "data/commands.json differs from catalog/commands.json: copy the file"
    );
}

#[test]
fn a_missing_german_text_is_found() {
    let one = r#"{"commands":[{"capability":"x.y","help":{"topic":"x-y","text":{"en":"a"}}}]}"#;
    assert_eq!(bad_commands(one), vec!["x.y".to_owned()]);
}
