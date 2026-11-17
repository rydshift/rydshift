//@ backend: swift
// What Swift cannot express is an error where it is, unless the build opts in to islands.
pub fn first(values: &[u32]) -> u32 {
    let start = values.as_ptr();
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    // SAFETY: the slice is not empty where this is called.
    unsafe { *start }
}

pub struct Counter {
    pub left: u32,
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let left = self.left.checked_sub(1)?;
        self.left = left;
        Some(left)
    }

    fn max(self) -> Option<u32> {
        Some(self.left)
    }
}

// An impl's own `max` takes the records of bounds of its own, which no requirement of the
// runtime's iterator witness hands, so a call through a bound does not reach it.
fn largest<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.max()
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (calls through a bound of an iterator's own provided method)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

pub fn counted() -> Option<u32> {
    largest(Counter { left: 3 })
}
