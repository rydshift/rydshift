//! References inside what a crate that reads no address of one takes, gives and holds, each the
//! value it refers to, where a crate that links it may hold the place.

use std::borrow::Cow;
use std::collections::BTreeMap;

/// Every word, with `between` them.
pub fn joined(words: &[&str], between: &str) -> String {
    words.join(between)
}

pub fn longest<'text>(words: Vec<&'text str>) -> Option<&'text str> {
    words.into_iter().max_by_key(|word| word.len())
}

pub fn parted(text: &str, at: char) -> Result<(&str, &str), &str> {
    text.split_once(at).ok_or(text)
}

pub fn counted<'text>(words: &[&'text str]) -> BTreeMap<&'text str, usize> {
    let mut counts = BTreeMap::new();
    for word in words {
        *counts.entry(*word).or_insert(0) += 1;
    }
    counts
}

/// The words in order, each once, in the vector they were lent in.
pub fn settled(words: &mut Vec<&str>) {
    words.sort_unstable();
    words.dedup();
}

pub fn loudly(text: &str) -> Cow<'_, str> {
    if text.chars().any(char::is_lowercase) {
        Cow::Owned(text.to_uppercase())
    } else {
        Cow::Borrowed(text)
    }
}

pub fn measured(text: Cow<'_, str>) -> (bool, usize) {
    (matches!(text, Cow::Borrowed(_)), text.len())
}

/// The first of `counts` that is over `least`.
pub fn first_over<'count>(counts: &[&'count u32], least: u32) -> Option<&'count u32> {
    counts.iter().copied().find(|count| **count > least)
}
