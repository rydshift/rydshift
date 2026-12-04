//! Linked crates' structs and enums that only their own crate can build, with a field only it
//! can name or variants that may grow, cross field by field through that crate's codec: the
//! crate that hands one to its island writes the codec into that crate, and its own reaches it
//! there. Given, given back, lent and changed through a mutable borrow; one holds a type private
//! to its crate, one is declared in a module between braces, one is re-exported, and one is of a
//! crate with island functions of its own.

use fixtures_islands_dependency::Receipt;
use fixtures_islands_sealed_dependency::inner::Stamp;
use fixtures_islands_sealed_dependency::{Level, Note, Sample};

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
}
