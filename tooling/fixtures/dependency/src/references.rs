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

/// Each word `made` makes of one.
pub fn remade<'text>(words: &[&'text str], made: fn(&'text str) -> &'text str) -> Vec<&'text str> {
    words.iter().map(|word| made(word)).collect()
}

/// How many words `taken` takes before it refuses one.
pub fn taken(words: &[&str], taken: &mut dyn FnMut(&str) -> bool) -> usize {
    words.iter().take_while(|word| taken(word)).count()
}

/// How many `kept` keeps, whatever it is.
pub fn kept_by<'text>(words: &[&'text str], kept: impl Fn(Option<&'text str>) -> bool) -> usize {
    words.iter().filter(|word| kept(Some(word))).count()
}

/// A title and the words under it, borrowed from what was read.
#[derive(Clone, Debug)]
pub struct Passage<'text> {
    pub title: &'text str,
    pub words: Vec<&'text str>,
    pub note: Option<&'text str>,
}

impl<'text> Passage<'text> {
    pub fn read(text: &'text str) -> Self {
        let mut words = text.split(' ');
        Passage {
            title: words.next().unwrap_or(text),
            words: words.collect(),
            note: None,
        }
    }

    pub fn last(&self) -> Option<&'text str> {
        self.words.last().copied()
    }

    pub fn shown(&self) -> String {
        format!("{}: {} ({:?})", self.title, self.words.join(","), self.note)
    }
}

/// What has names, whichever crate's it is.
pub trait Named {
    fn names(&self) -> Vec<&str>;
    fn nickname(&self) -> Option<&str> {
        self.names().first().copied()
    }
    fn rename(&mut self, names: &[&str]);
}

pub fn every_name(named: &dyn Named) -> String {
    format!("{} aka {:?}", named.names().join(" "), named.nickname())
}

pub fn renamed<Naming: Named>(mut named: Naming, names: &[&str]) -> Naming {
    named.rename(names);
    named
}

/// One this crate declares.
#[derive(Default)]
pub struct Tagged {
    tags: Vec<String>,
}

impl Named for Tagged {
    fn names(&self) -> Vec<&str> {
        self.tags.iter().map(String::as_str).collect()
    }

    fn rename(&mut self, names: &[&str]) {
        self.tags = names.iter().map(|name| (*name).to_owned()).collect();
    }
}
