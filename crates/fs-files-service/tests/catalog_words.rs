//! The words of the module: one entry in each language per label of the type catalog and of `catalog/commands.json`, nothing left
//! over, none empty.
//!
//! Pattern: Contract test – the files `texts/*.mf2` are the words, `catalog/commands.json` and the type catalog the labels.

use std::collections::BTreeSet;

use fs_files::EntryType;
use fs_kernel_types::DescribesType as _;
use serde_json::Value;

const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");
const COMMANDS: &str = include_str!("../../../catalog/commands.json");

fn ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t']) && !l.trim().is_empty())
        .filter_map(|l| l.split_once(" = ").map(|(id, _)| id.to_owned()))
        .collect()
}

fn labels() -> BTreeSet<String> {
    // Said by the service itself at its start, and by the host for a refusal word: not declared in the catalog.
    let mut labels = BTreeSet::from([
        fs_files_service::INDEX_UNREADABLE.to_owned(),
        fs_files::NOT_A_FOLDER.to_owned(),
    ]);
    let d = EntryType::describe();
    labels.insert(d.label.clone());
    for f in d.fields {
        labels.extend(f.choices.iter().map(|c| format!("{}.{c}", f.label)));
        labels.insert(f.label);
    }
    let doc: Value = serde_json::from_str(COMMANDS).unwrap();
    for c in doc["commands"].as_array().unwrap() {
        labels.extend(c["label"].as_str().map(str::to_owned));
        labels.extend(c["question"].as_str().map(str::to_owned));
        // the help text of a command is a key of the words (`help.text`), as the typed catalog says
        labels.extend(c["help"]["text"].as_str().map(str::to_owned));
        for p in c["params"].as_array().unwrap() {
            for key in ["group", "hint", "label"] {
                labels.extend(p[key].as_str().map(str::to_owned));
            }
            for ch in p["choices"].as_array().into_iter().flatten() {
                labels.insert(ch["label"].as_str().unwrap().to_owned());
            }
        }
    }
    labels
}

#[test]
fn the_words_pair_up_and_cover_exactly_the_labels() {
    let labels = labels();
    for (language, text) in [("en", EN), ("de", DE)] {
        let words = ids(text);
        assert_eq!(
            labels.difference(&words).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: missing"
        );
        assert_eq!(
            words.difference(&labels).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: left over"
        );
        let empty: Vec<_> = text
            .lines()
            .filter(|l| !l.starts_with(['#', ' ', '\t']) && !l.trim().is_empty())
            .filter_map(|l| l.split_once(" = "))
            .filter(|(_, word)| word.trim().is_empty())
            .map(|(id, _)| id)
            .collect();
        assert!(empty.is_empty(), "{language}: empty text for {empty:?}");
    }
}
