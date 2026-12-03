//! A dependency's types whose values stay in the program's island, and one whose public fields
//! this crate reads, builds and matches in its own code, which is set aside for the island.

use fixtures_islands_handle_dependency::{IslandValue, Marked};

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
}
