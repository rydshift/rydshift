//@ backend: typescript
// A provided iterator method an impl of the program's writes its own of, called through a bound
// where what TypeScript hands generic code of the impl carries no such method, is an error where
// the call is, unless the build opts in to islands.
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

fn largest<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.max()
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (calls through a bound of an iterator's own provided method)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

pub fn counted() -> Option<u32> {
    largest(Counter { left: 3 })
}
