//! Anagram grouping primitives for the `anagram` command line tool.

use std::collections::{BTreeMap, BTreeSet};

/// One anagram class: the sorted-letter key plus the words that share it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub key: String,
    pub words: Vec<String>,
}

/// Lowercase the word and sort its characters so anagrams share one key.
pub fn signature(word: &str) -> String {
    let mut chars: Vec<char> = word.chars().flat_map(char::to_lowercase).collect();
    chars.sort_unstable();
    chars.into_iter().collect()
}

/// Trim a raw line, drop anything that is not a letter, and lowercase it.
pub fn clean_word(raw: &str) -> Option<String> {
    let filtered: String = raw
        .trim()
        .chars()
        .filter(|ch| ch.is_alphabetic())
        .collect();
    if filtered.is_empty() {
        None
    } else {
        Some(filtered.to_lowercase())
    }
}

/// Bucket words into anagram classes, dropping repeated spellings.
pub fn group_words<I, S>(words: I) -> Vec<Group>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut buckets: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for raw in words {
        let Some(word) = clean_word(raw.as_ref()) else {
            continue;
        };
        if !seen.insert(word.clone()) {
            continue;
        }
        buckets.entry(signature(&word)).or_default().push(word);
    }
    buckets
        .into_iter()
        .map(|(key, mut words)| {
            words.sort();
            Group { key, words }
        })
        .collect()
}

/// Keep the classes that reach `min_group` members.
pub fn filter_min_group(groups: Vec<Group>, min_group: usize) -> Vec<Group> {
    groups
        .into_iter()
        .filter(|group| group.words.len() >= min_group)
        .collect()
}

/// Render classes as `key: word, word` lines in key order.
pub fn render(groups: &[Group]) -> String {
    let mut out = String::new();
    for group in groups {
        out.push_str(&group.key);
        out.push_str(": ");
        out.push_str(&group.words.join(", "));
        out.push('\n');
    }
    out
}
