//! References inside what a call to another crate hands and gives, holds in a struct and asks of a
//! trait, where that crate reads no address of one and this one does: each lies where it did
//! before that crate had it.

use std::borrow::Cow;

use fixtures_dependency::references::{
    counted, first_over, joined, longest, loudly, measured, parted, settled,
};
use fixtures_dependency_lent::{
    Named, Passage, Tagged, every_name, kept_by, remade, renamed, taken,
};

/// How far `part` lies into `whole`.
fn offset(whole: &str, part: &str) -> usize {
    part.as_ptr().addr() - whole.as_ptr().addr()
}

fn apart(left: &u32, right: &u32) -> usize {
    std::ptr::from_ref(right).addr() - std::ptr::from_ref(left).addr()
}

/// Names of this crate's own, which the other crate reads through its trait.
struct Listed {
    names: Vec<String>,
    longest: usize,
}

impl Named for Listed {
    fn names(&self) -> Vec<&str> {
        self.names.iter().map(String::as_str).collect()
    }

    fn rename(&mut self, names: &[&str]) {
        self.longest = names.iter().map(|name| name.len()).max().unwrap_or(0);
        self.names = names.iter().map(|name| name.to_lowercase()).collect();
    }
}

/// One that writes its own nickname.
struct Known<'text>(&'text str);

impl Named for Known<'_> {
    fn names(&self) -> Vec<&str> {
        self.0.split('/').collect()
    }

    fn nickname(&self) -> Option<&str> {
        self.0.rsplit('/').next()
    }

    fn rename(&mut self, _names: &[&str]) {}
}

fn handed(text: &str) {
    let mut words: Vec<&str> = text.split(' ').collect();
    println!("{} {:?}", joined(&words, "+"), longest(words.clone()));
    println!(
        "longest at {:?}",
        longest(words.clone()).map(|word| offset(text, word))
    );
    println!("{:?} {:?}", parted(text, ' '), parted("whole", ' '));
    println!(
        "parted at {:?}",
        parted(text, ' ').map(|(before, after)| (offset(text, before), offset(text, after)))
    );
    println!("{:?}", counted(&words));
    let keys: Vec<usize> = counted(&words)
        .keys()
        .map(|word| offset(text, word))
        .collect();
    println!("keys {keys:?}");
    let places: Vec<usize> = words.iter().map(|word| offset(text, word)).collect();
    println!("still {places:?}");
    settled(&mut words);
    let places: Vec<usize> = words.iter().map(|word| offset(text, word)).collect();
    println!("settled {words:?} {places:?}");
    let shouted = loudly(text);
    println!("{shouted} {:?}", measured(shouted.clone()));
    if let Cow::Borrowed(kept) = loudly(&text[..0]) {
        println!("kept at {}", offset(text, kept));
    }
    println!("{:?}", measured(Cow::Borrowed(text)));
    println!("{:?}", measured(loudly("LOUD")));
}

fn counts() {
    let row = [3u32, 14, 15, 92];
    let lent: Vec<&u32> = row.iter().collect();
    println!(
        "{:?} {:?} {:?} {}",
        first_over(&lent, 10),
        first_over(&lent, 100),
        first_over(&lent, 14).map(|count| apart(&row[0], count)),
        apart(lent[0], lent[2]),
    );
}

fn called(text: &str) {
    let words: Vec<&str> = text.split(' ').collect();
    println!("{:?}", remade(&words, |word| &word[1..]));
    let made = remade(&words, |word| &word[1..]);
    println!("made at {:?}", made.last().map(|word| offset(text, word)));
    println!("{:?}", remade(&words, str::trim));
    let mut seen = Vec::new();
    let count = taken(&words, &mut |word| {
        seen.push(word.len());
        word != "of"
    });
    println!("{count} {seen:?}");
    let mut places = Vec::new();
    taken(&words, &mut |word| {
        places.push(offset(text, word));
        true
    });
    println!("taken at {places:?}");
    println!(
        "{}",
        kept_by(&words, |word| word.is_some_and(|word| word.len() > 2))
    );
}

fn held(text: &str) {
    let mut passage = Passage::read(text);
    println!("{} {:?} {:?}", passage.title, passage.words, passage.last());
    let places: Vec<usize> = passage
        .words
        .iter()
        .map(|word| offset(text, word))
        .collect();
    println!(
        "read at {} {places:?} {:?}",
        offset(text, passage.title),
        passage.last().map(|word| offset(text, word)),
    );
    passage.note = Some("noted");
    passage.words.push("more");
    passage.words[0] = "replaced";
    if let Some(word) = passage.words.get_mut(1) {
        *word = "changed";
    }
    println!("{} {passage:?}", passage.shown());
    let Passage { title, words, note } = passage.clone();
    println!("{title} {} {note:?}", words.join("|"));
    let made = Passage {
        title: text,
        words: vec![text, "own"],
        ..passage
    };
    println!("{}", made.shown());
    for word in &made.words {
        println!("word {word}");
    }
}

fn named() {
    let listed = Listed {
        names: vec!["ada".to_owned(), "countess".to_owned()],
        longest: 0,
    };
    println!("{}", every_name(&listed));
    let listed = renamed(listed, &["AUGUSTA", "KING"]);
    println!("{} {}", every_name(&listed), listed.longest);
    let tagged = renamed(Tagged::default(), &["first", "second"]);
    println!("{:?} {:?}", tagged.names(), tagged.nickname());
    let known = Known("one/two/three");
    println!("{}", every_name(&known));
    let naming: &dyn Named = &known;
    println!(
        "named at {:?} {:?}",
        naming.names().last().map(|name| offset(known.0, name)),
        naming.nickname().map(|name| offset(known.0, name)),
    );
    let every: [&dyn Named; 2] = [&tagged, &known];
    for named in every {
        println!("{:?} {:?}", named.names().len(), named.nickname());
    }
}

pub fn main() {
    let text = "the heart of the matter";
    handed(text);
    counts();
    called(text);
    held(text);
    named();
}
