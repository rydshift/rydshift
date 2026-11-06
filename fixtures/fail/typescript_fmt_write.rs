//@ backend: typescript
use std::fmt::{self, Write};

struct Sink;

impl Write for Sink {
    fn write_str(&mut self, _text: &str) -> fmt::Result {
        Ok(())
    }
}

pub fn main() {
    let mut sink = Sink;
    let _ = write!(sink, "text"); //~ ERROR rydshift: the TypeScript back end does not translate a crate's `fmt::Write`
}
