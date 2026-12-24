//! What holds references where no call passes them: the fields of a struct, what a trait's methods
//! take and give, and what a callable is called with. This crate reads no address of one, and a
//! program that does generates it from its source where it is published.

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
