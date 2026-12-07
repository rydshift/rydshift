//! A crate's own `fmt::Write`: `write!`, `write_str`, `write_char` and `write_fmt` through its
//! `write_str` and `write_char`, padded and formatted arguments split into the pieces Rust hands
//! it, an error it returns stopping the write, and the writer handed to generic code by value and
//! through `&mut`, plus the standard impls for `String`, a mutable writer reference and a
//! formatter, which a `Display` hands to code generic over any writer, unsized ones too.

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

/// Two digits, as `{:02}` writes a number below a hundred, to any writer, unsized ones too.
fn write_hundreds(sink: &mut (impl Write + ?Sized), number: u8) -> fmt::Result {
    if number >= 100 {
        return Err(fmt::Error);
    }
    sink.write_char(char::from(b'0' + number / 10))?;
    sink.write_char(char::from(b'0' + number % 10))
}

/// Written through the formatter as a writer of its own.
struct Clock(u8, u8);

impl fmt::Display for Clock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hundreds(formatter, self.0)?;
        formatter.write_char(':')?;
        emit(formatter)?;
        write_hundreds(formatter, self.1)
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
    println!("clock [{}]", Clock(7, 5));
    println!(
        "clock fails {:?}",
        write!(String::new(), "{}", Clock(7, 105))
    );
    let mut unsized_sink: Box<dyn Write> = Box::new(String::new());
    println!("unsized {:?}", write_hundreds(&mut *unsized_sink, 42));
    println!("entry drops {}", ENTRY_DROPS.load(Ordering::Relaxed));
}
