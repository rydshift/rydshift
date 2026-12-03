//! A dependency's types whose values stay in the program's island, and one whose public fields
//! this crate reads, builds and matches in its own code, which is set aside for the island. A
//! generic method of the dependency's impl for one, called here or reached through generic code
//! that requires its trait, and a type of the dependency that holds one, are reached from this
//! crate's island; so is the dependency's impl of its trait for text, which gives a value the
//! island keeps that borrows the text, called here or through generic code.

use fixtures_islands_handle_dependency::{
    Bag, IslandValue, Lettered, Marked, Sack, fill, first_letter,
};

/// Builds a value the dependency's island keeps, from this crate's own island code.
fn marked(label: &str, count: u32) -> Marked {
    Marked {
        pointer: std::ptr::null(),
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
    pointer.is_null() && *count > 2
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
    println!("{} {}", extended(), filled());
    let held = sack("sack");
    println!("{}", sacked(&held));
    println!(
        "{} {:?} {:?}",
        letter_count("héllo"),
        initial("ünder"),
        initial("")
    );
}
