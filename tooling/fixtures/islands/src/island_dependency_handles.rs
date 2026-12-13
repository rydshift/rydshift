//! A dependency's types whose values stay in the program's island, and one whose public fields
//! this crate reads, builds and matches in its own code, which is set aside for the island, or
//! which is an island function, as a generic one taken as a value is, its type parameter standing
//! for the program's value by a proxy. A
//! generic method of the dependency's impl for one, called here or reached through generic code
//! that requires its trait, and a type of the dependency that holds one, are reached from this
//! crate's island; so is the dependency's impl of its trait for text, which gives a value the
//! island keeps that borrows the text, called here or through generic code. A list only the
//! dependency can build, generic over what it holds, is lent to this crate's island with such
//! values in it. A failure that boxes such a value, generic over its style by a marker alone, is
//! shown by the style's island function, lent the failure, directly and through the generic
//! method that calls it. Text compared with text stays translated beside impls only an island runs
//! that compare it with a type of the dependency's and one of this crate's.

use std::cell::RefCell;
use std::fmt::Display;
use std::ptr::NonNull;

use fixtures_islands_handle_dependency::{
    Bag, Failure, IslandValue, Lettered, Listed, Marked, Plain, Sack, Style, fill, first_letter,
};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// The labels and totals of a list only the dependency can build, generic over what it lists,
/// lent to this crate's island: a copy of each value the list holds, read where the island keeps
/// it, and let go of without a destructor once the call is over.
fn listing(listed: &Listed<IslandValue, Bag>) -> String {
    set_aside!();
    let labels: Vec<&str> = listed.values().map(IslandValue::label).collect();
    let totals: Vec<u32> = listed.separators().map(Bag::total).collect();
    format!("{labels:?} {totals:?}")
}

/// Builds a value the dependency's island keeps, from this crate's own island code.
fn marked(label: &str, count: u32) -> Marked {
    Marked {
        pointer: NonNull::dangling(),
        label: label.to_owned(),
        count,
    }
}

/// Reads and changes its fields, in this crate's island.
fn marked_label(marked: &mut Marked) -> String {
    marked.count += 1;
    format!("{} {}", marked.label, marked.count)
}

/// Matches it, in this crate's island.
fn counted(marked: &Marked) -> bool {
    let Marked { pointer, count, .. } = marked;
    *pointer == NonNull::dangling() && *count > 2
}

/// Generic, and taken as a value: an island function, its type parameter standing for the
/// program's value by a proxy, reading the fields in this crate's island.
fn suffixed<T: Display>(marked: &Marked, suffix: T) -> String {
    format!("{}{suffix}", marked.label)
}

/// Extends a bag through the dependency's generic method, in this crate's island.
fn extended() -> u32 {
    let mut bag = Bag::new();
    bag.extend([4, 5]);
    bag.total()
}

/// Fills one through generic code that reaches the method by the trait, in the island too.
fn filled() -> u32 {
    let mut bag = Bag::new();
    fill(&mut bag, 3);
    bag.total()
}

/// Builds what holds a bag, in this crate's island.
fn sack(label: &str) -> Sack {
    Sack {
        label: label.to_owned(),
        bag: Bag::new(),
    }
}

/// Reads it where the island keeps it.
fn sacked(sack: &Sack) -> String {
    format!("{} holds {}", sack.label, sack.bag.total())
}

/// Compares text with the dependency's list through the impl only an island runs.
fn as_long(text: &str, listed: &Listed<IslandValue, Bag>) -> bool {
    text == *listed
}

/// A value text is compared with in the island.
struct Tagged<T>(T);

impl<T: Display> PartialEq<Tagged<T>> for &str {
    fn eq(&self, tagged: &Tagged<T>) -> bool {
        set_aside!();
        *self == tagged.0.to_string()
    }
}

fn tags(text: &str, tag: u8) -> bool {
    text == Tagged(tag)
}

/// Looks for text among texts, which asks of `&str` only its comparison with itself: the impls
/// that compare it with what is above are the island's, and this is not. What it takes crosses to
/// no island.
fn known(texts: &RefCell<Vec<&'static str>>, text: &'static str) -> bool {
    texts.borrow().contains(&text)
}

static KNOWN: fn(&RefCell<Vec<&'static str>>, &'static str) -> bool = known;

/// Counts letters through the dependency's impl of its trait for text, in this crate's island.
fn letter_count(text: &str) -> usize {
    text.letters().count()
}

/// Reaches that impl through generic code that requires the trait of text, in the island too.
fn initial(text: &str) -> Option<char> {
    first_letter(text)
}

fn moved(value: IslandValue) -> IslandValue {
    println!("moving value");
    value
}

pub fn main() {
    println!("starting");
    let mut first = IslandValue::new("first");
    println!("made {}", first.label());
    first.rename("renamed");
    let second = moved(first);
    println!("moved {}", second.label());
    drop(second);
    println!("dropped moved value");
    let last = IslandValue::new("last");
    println!("leaving {}", last.label());
    let mut mark = marked("mark", 2);
    println!("{} {}", marked_label(&mut mark), counted(&mark));
    let suffix: fn(&Marked, u8) -> String = suffixed;
    println!("{} {}", suffix(&mark, 1), suffixed(&mark, "!"));
    println!("{} {}", extended(), filled());
    let held = sack("sack");
    println!("{}", sacked(&held));
    println!(
        "{} {:?} {:?}",
        letter_count("héllo"),
        initial("ünder"),
        initial("")
    );
    let mut listed = Listed::new();
    listed.push(IslandValue::new("one"), Bag::new());
    let mut filled_bag = Bag::new();
    fill(&mut filled_bag, 4);
    listed.push(IslandValue::new("two"), filled_bag);
    listed.push(IslandValue::new("three"), Bag::new());
    println!("{}", listing(&listed));
    println!("{}", listing(&Listed::new()));
    println!("{} {}", as_long("abc", &listed), as_long("ab", &listed));
    println!("{} {}", tags("7", 7), tags("8", 7));
    let texts = RefCell::new(vec!["one", "two"]);
    println!("{} {}", KNOWN(&texts, "two"), KNOWN(&texts, "three"));
    let failure: Failure = Failure::new("no input");
    println!("{} / {}", Plain::show(&failure), failure.shown());
    println!("{}", Failure::<Plain>::new("7").shown());
}
