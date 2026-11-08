//! A crate's own `fmt::Write`: `write!`, `write_str`, `write_char` and `write_fmt` through its
//! `write_str` and `write_char`, padded and formatted arguments split into the pieces Rust hands
//! it, an error it returns stopping the write, and the writer handed to generic code by value and
//! through `&mut`, plus the standard impls for `String` and a mutable writer reference.

use std::fmt::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};

static ENTRY_DROPS: AtomicUsize = AtomicUsize::new(0);

struct Entry(&'static str);

impl fmt::Debug for Entry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        ENTRY_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

struct OwnedEntries;

impl fmt::Debug for OwnedEntries {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_list()
            .entries([Entry("first"), Entry("second")])
            .finish()
    }
}

#[derive(Default)]
struct Pieces {
    written: Vec<String>,
    fail_after: Option<usize>,
}

impl Write for Pieces {
    fn write_str(&mut self, piece: &str) -> fmt::Result {
        if self.fail_after == Some(self.written.len()) {
            return Err(fmt::Error);
        }
        self.written.push(format!("str:{piece:?}"));
        Ok(())
    }

    fn write_char(&mut self, character: char) -> fmt::Result {
        if self.fail_after == Some(self.written.len()) {
            return Err(fmt::Error);
        }
        self.written.push(format!("char:{character:?}"));
        Ok(())
    }
}

fn emit<Writer: Write>(sink: &mut Writer) -> fmt::Result {
    sink.write_str("generic ")?;
    sink.write_char('G')?;
    writeln!(sink, " {:>4}", 7)
}

fn through_reference<Writer: Write>(mut sink: &mut Writer) -> fmt::Result {
    Write::write_str(&mut sink, "reference")?;
    Write::write_char(&mut sink, 'R')
}

pub fn main() {
    let mut sink = Pieces::default();
    println!("literal {:?}", write!(sink, "literal"));
    println!("line {:?}", writeln!(sink, " line"));
    println!(
        "formats {:?}",
        write!(
            sink,
            " [{:*>6.3}] [{:^5?}] [{:?}] [{:+#08x}]",
            "abcdef", "q\n", '\n', 31
        )
    );
    println!(
        "direct {:?} {:?}",
        sink.write_str(" direct"),
        sink.write_char('D')
    );
    println!("generic {:?}", emit(&mut sink));
    println!("reference {:?}", through_reference(&mut sink));
    println!("char escape {:?}", write!(sink, "{}", '\n'.escape_debug()));
    println!("str escape {:?}", write!(sink, "{}", "q\n".escape_debug()));
    println!("pieces {:#?}", sink.written);

    let mut failing = Pieces {
        written: Vec::new(),
        fail_after: Some(2),
    };
    println!("failure {:?}", write!(failing, "a{}c", 2));
    println!("before failure {:?}", failing.written);

    let mut text = String::new();
    println!("string {:?}", emit(&mut text));
    println!("string reference {:?}", through_reference(&mut text));
    println!("string text {text:?}");
    println!("owned entries {OwnedEntries:?}");
    println!("entry drops {}", ENTRY_DROPS.load(Ordering::Relaxed));
}
