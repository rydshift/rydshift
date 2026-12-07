//! Linked crates' structs and enums that only their own crate can build, with a field only it
//! can name or variants that may grow, cross field by field through that crate's codec: the
//! crate that hands one to its island writes the codec into that crate, and its own reaches it
//! there. Given, given back, lent and changed through a mutable borrow; one holds a type private
//! to its crate, one is declared in a module between braces, one is re-exported, one is of a
//! crate with island functions of its own, one is generic over what it holds, which the crate
//! instantiates that crate's generic codec at, and one borrows text. Text that lives for the run
//! crosses in one and in a struct of the crate's: read by the island, kept once for each text,
//! and given back. A struct holding a list of such texts is given back and then lent, as bytes
//! both ways.

use fixtures_islands_dependency::Receipt;
use fixtures_islands_sealed_dependency::inner::Stamp;
use fixtures_islands_sealed_dependency::{Level, Note, Sample, Unsupported, Window, Wrapped};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn doubled(sample: Sample) -> u32 {
    set_aside!();
    sample.value * 2 + u32::from(sample.taken())
}

fn taken(sample: Sample) -> Sample {
    set_aside!();
    sample.take()
}

fn high(level: Level) -> bool {
    set_aside!();
    level == Level::High
}

fn raised(level: &Level) -> Level {
    set_aside!();
    match level {
        Level::Low => Level::High,
        _ => Level::Low,
    }
}

fn described(notes: &[Note]) -> Vec<String> {
    set_aside!();
    notes.iter().map(Note::describe).collect()
}

fn noted(title: &str, text: &str) -> Note {
    set_aside!();
    Note::new(title, text)
}

fn retitled(note: &mut Note) {
    set_aside!();
    note.title.push('!');
}

fn stamped(at: u64) -> Stamp {
    set_aside!();
    Stamp::new(at, "island")
}

fn later(stamp: Stamp) -> Option<Stamp> {
    set_aside!();
    Some(Stamp::new(stamp.at.checked_add(1)?, stamp.by()))
}

fn settled(receipt: Receipt) -> (u32, u64) {
    set_aside!();
    (receipt.total, receipt.stamp())
}

fn unsupported_named(error: Unsupported) -> String {
    set_aside!();
    format!("{:?} {:?}", error.named(), error)
}

fn unsupported(name: Option<&'static str>) -> Unsupported {
    set_aside!();
    match name {
        Some(name) => Unsupported::of_type(Some(name)),
        None => Unsupported::message("no type"),
    }
}

/// A tag that lives for the run, and how many carry it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tagged {
    tag: &'static str,
    count: u32,
}

fn retagged(tagged: Tagged, tag: &'static str) -> Tagged {
    set_aside!();
    Tagged {
        tag,
        count: tagged.count + 1,
    }
}

fn island_tag() -> Tagged {
    set_aside!();
    Tagged {
        tag: "from the island",
        count: 0,
    }
}

fn unwrapped(wrapped: Wrapped<u32>) -> u32 {
    set_aside!();
    wrapped.value * 2 + u32::from(wrapped.mark())
}

fn rewrapped(wrapped: Wrapped<String>) -> Wrapped<String> {
    set_aside!();
    Wrapped::new(format!("{}!", wrapped.value))
}

fn window_length(window: Window<'_>) -> usize {
    set_aside!();
    window.text.len() + window.start()
}

/// What a run found, with the names of what it dropped, given back and then lent.
#[derive(Debug, Clone, PartialEq)]
struct Finding {
    name: String,
    dropped: Vec<&'static str>,
}

fn findings(names: &[&str]) -> Vec<Finding> {
    set_aside!();
    names
        .iter()
        .map(|name| Finding {
            name: (*name).to_owned(),
            dropped: if name.len() > 3 {
                vec!["readonly", "default"]
            } else {
                vec!["default"]
            },
        })
        .collect()
}

fn reported(finding: &Finding) -> String {
    set_aside!();
    format!("{}: {}", finding.name, finding.dropped.join(", "))
}

fn receipt(total: u32) -> Receipt {
    set_aside!();
    Receipt::new(total)
}

pub fn main() {
    let sample = Sample::new(4);
    println!("{} {}", doubled(sample), doubled(sample.take()));
    println!("{:?}", taken(sample));
    println!("{} {}", high(Level::Low), high(Level::High));
    println!("{:?} {:?}", raised(&Level::Low), raised(&Level::High));
    let mut note = noted("plan", "first\nsecond\nthird");
    println!("{note:?}");
    retitled(&mut note);
    let notes = [note, Note::new("blank", ""), Note::new("short", "only")];
    println!("{:?}", described(&notes));
    let stamp = stamped(41);
    println!("{stamp:?} {}", stamp.by());
    println!("{:?}", later(stamp));
    println!("{:?}", later(Stamp::new(u64::MAX, "edge")));
    println!("{:?}", settled(Receipt::new(6)));
    let made = receipt(3);
    println!("{made:?} {}", made.stamp());
    println!("{}", unsupported_named(Unsupported::of_type(Some("u128"))));
    println!("{}", unsupported_named(Unsupported::of_type(Some("u128"))));
    println!("{}", unsupported_named(Unsupported::of_type(None)));
    println!("{}", unsupported_named(Unsupported::message("plain")));
    let leaked: &'static str = String::from("leaked").leak();
    println!("{}", unsupported_named(Unsupported::of_type(Some(leaked))));
    println!("{:?} {:?}", unsupported(Some("map key")), unsupported(None));
    println!("{:?}", unsupported(Some("map key")).named());
    let tagged = retagged(
        Tagged {
            tag: "first",
            count: 1,
        },
        "second",
    );
    println!("{tagged:?} {}", tagged.tag.len());
    println!("{:?}", retagged(tagged, tagged.tag));
    println!("{:?}", island_tag());
    for finding in findings(&["one", "three"]) {
        println!("{} {:?}", reported(&finding), finding.dropped);
    }
    let wrapped = Wrapped::new(4);
    println!("{} {}", unwrapped(wrapped), wrapped.mark());
    println!("{:?}", rewrapped(Wrapped::new(String::from("wrapped"))));
    let text = String::from("windowed");
    let window = Window::new(&text);
    println!("{} {}", window_length(window), window.start());
}
