//! References inside what a crate that reads no address of one takes and gives, which a program may
//! import published, as it was generated before.

use std::borrow::Cow;
use std::collections::BTreeMap;

pub fn listed(titles: &[&str]) -> String {
    titles.join(", ")
}

pub fn shortest<'text>(titles: Vec<&'text str>) -> Option<&'text str> {
    titles.into_iter().min_by_key(|title| title.len())
}

pub fn split(text: &str, at: char) -> Result<(&str, &str), &str> {
    text.split_once(at).ok_or(text)
}

pub fn sized<'text>(titles: &[&'text str]) -> BTreeMap<usize, Vec<&'text str>> {
    let mut sizes: BTreeMap<usize, Vec<&'text str>> = BTreeMap::new();
    for title in titles {
        sizes.entry(title.len()).or_default().push(title);
    }
    sizes
}

/// The titles in order, in the vector they were lent in, with `more`.
pub fn ordered<'text>(titles: &mut Vec<&'text str>, more: Option<&'text str>) {
    titles.extend(more);
    titles.sort_unstable();
}

pub fn quietly(text: Cow<'_, str>) -> Cow<'_, str> {
    if text.chars().any(char::is_uppercase) {
        Cow::Owned(text.to_lowercase())
    } else {
        text
    }
}

/// Each title `made` makes of one.
pub fn retitled<'text>(
    titles: &[&'text str],
    made: fn(&'text str) -> &'text str,
) -> Vec<&'text str> {
    titles.iter().map(|title| made(title)).collect()
}

/// How many titles `kept` keeps.
pub fn kept(titles: &[&str], kept: &dyn Fn(Option<&str>) -> bool) -> usize {
    titles.iter().filter(|title| kept(Some(title))).count()
}
