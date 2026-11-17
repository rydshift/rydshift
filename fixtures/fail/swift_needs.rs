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

    fn any<F: FnMut(u32) -> bool>(&mut self, _predicate: F) -> bool {
        true
    }
}

// An impl's own `any` meets no requirement of the runtime's iterator witness, so a call through a
// bound does not reach it.
fn some_odd<I: Iterator<Item = u32>>(mut items: I) -> bool {
    items.any(|item| item % 2 == 1)
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (calls through a bound of an iterator's own provided method)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

pub fn counted() -> bool {
    some_odd(Counter { left: 3 })
}
