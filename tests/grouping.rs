use anagram_grouper::{clean_word, filter_min_group, group_words, render, signature};

#[test]
fn signature_is_case_insensitive() {
    assert_eq!(signature("Listen"), signature("silent"));
    assert_eq!(signature("Listen"), "eilnst");
}

#[test]
fn clean_word_strips_punctuation() {
    assert_eq!(clean_word("  Team!  ").as_deref(), Some("team"));
    assert_eq!(clean_word("   ").as_deref(), None);
    assert_eq!(clean_word("123").as_deref(), None);
}

#[test]
fn groups_pair_anagrams() {
    let groups = group_words(["listen", "silent", "enlist", "banana"]);
    assert_eq!(groups.len(), 2);
    let class = groups
        .iter()
        .find(|group| group.key == "eilnst")
        .expect("class present");
    assert_eq!(class.words, vec!["enlist", "listen", "silent"]);
}

#[test]
fn duplicate_words_are_dropped() {
    let groups = group_words(["Tea", "tea", "eat"]);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].words, vec!["eat", "tea"]);
}

#[test]
fn min_group_filters_singletons() {
    let groups = group_words(["cat", "act", "dog"]);
    let kept = filter_min_group(groups, 2);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].words, vec!["act", "cat"]);
}

#[test]
fn render_prints_one_line_per_class() {
    let groups = filter_min_group(group_words(["cat", "act"]), 2);
    assert_eq!(render(&groups), "act: act, cat\n");
}
