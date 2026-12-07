//! Covers: fixtures::fmt_write, fixtures::formatter_debug_builders, fixtures::pointer_format,
//! fixtures::radix_formatting.
//! Writing formatted text: a crate's own `fmt::Write` handed the pieces Rust splits a format
//! into, an error of its stopping the write, through generic code by value and through `&mut`, and
//! a formatter handed as a writer to generic code that takes unsized ones too;
//! `Debug` written with the formatter's builders, compact and pretty, options passed to each
//! field; a crate's `fmt::Pointer`; and integers in another radix, negative ones as their two's
//! complement, and in exponent form with rounding half to even.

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

/// Two digits of a number below a hundred, to any writer, unsized ones too.
fn write_hundreds(sink: &mut (impl Write + ?Sized), number: u8) -> fmt::Result {
    if number >= 100 {
        return Err(fmt::Error);
    }
    sink.write_char(char::from(b'0' + number / 10))?;
    sink.write_char(char::from(b'0' + number % 10))
}

struct Clock(u8, u8);

impl fmt::Display for Clock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hundreds(formatter, self.0)?;
        formatter.write_char(':')?;
        emit(formatter)?;
        write_hundreds(formatter, self.1)
    }
}

fn writers() {
    let mut sink = Pieces::default();
    println!(
        "{:?} {:?}",
        write!(sink, "literal"),
        writeln!(sink, " line")
    );
    println!(
        "{:?}",
        write!(
            sink,
            " [{:*>6.3}] [{:^5?}] [{:?}] [{:+#08x}]",
            "abcdef", "q\n", '\n', 31
        )
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        sink.write_str(" direct"),
        sink.write_char('D'),
        emit(&mut sink),
        through_reference(&mut sink)
    );
    println!(
        "{:?} {:?}",
        write!(sink, "{}", '\n'.escape_debug()),
        write!(sink, "{}", "q\n".escape_debug())
    );
    println!("pieces {:#?}", sink.written);
    let mut failing = Pieces {
        written: Vec::new(),
        fail_after: Some(2),
    };
    println!(
        "failure {:?} {:?}",
        write!(failing, "a{}c", 2),
        failing.written
    );
    let mut text = String::new();
    println!(
        "{:?} {:?} {text:?}",
        emit(&mut text),
        through_reference(&mut text)
    );
    println!(
        "owned entries {OwnedEntries:?} {}",
        ENTRY_DROPS.load(Ordering::Relaxed)
    );
    let mut unsized_sink: Box<dyn Write> = Box::new(String::new());
    println!(
        "clock [{}] {:?} {:?}",
        Clock(7, 5),
        write!(String::new(), "{}", Clock(7, 105)),
        write_hundreds(&mut *unsized_sink, 42)
    );
}

struct Point {
    x: f64,
    y: f64,
}

impl fmt::Debug for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Point")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

struct Pair(u8, &'static str);

impl fmt::Debug for Pair {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Pair")
            .field(&self.0)
            .field(&self.1)
            .finish()
    }
}

struct Bag(Vec<u8>);

impl fmt::Debug for Bag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.0.iter()).finish()
    }
}

struct Table(Vec<(&'static str, i32)>);

impl fmt::Debug for Table {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_map()
            .entries(self.0.iter().map(|(key, value)| (key, value)))
            .finish()
    }
}

struct Tags(Vec<char>);

impl fmt::Debug for Tags {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_set().entries(self.0.iter()).finish()
    }
}

struct Secret {
    shown: u8,
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Secret")
            .field("shown", &self.shown)
            .finish_non_exhaustive()
    }
}

struct Handle(u32);

impl fmt::Pointer for Handle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(&format!("handle@{:#x}", self.0))
    }
}

fn shown<T: fmt::Pointer>(value: &T) -> String {
    format!("[{0:p}] [{0:>16p}] [{0:<14p}]", *value)
}

fn builders() {
    let point = Point { x: 1.5, y: -2.0 };
    println!("{point:?}");
    println!("{point:#?}");
    println!("{point:.2?}");
    println!("{:?} {:#?}", Pair(7, "seven"), Pair(1, "one"));
    println!("{:?} {:#?}", Bag(vec![1, 2]), Bag(vec![]));
    println!(
        "{:?} {:#?}",
        Table(vec![("a", 1), ("b", -2)]),
        Table(vec![("a", 1)])
    );
    println!("{:?} {:#?}", Tags(vec!['x', 'y']), Secret { shown: 3 });
    println!("{:5?}|{:<8?}|", Pair(2, "x"), Bag(vec![4]));
    let handle = Handle(255);
    println!("{handle:p} {}", shown(&handle));
}

fn exponents<T: fmt::LowerExp>(values: &[T]) -> String {
    values
        .iter()
        .map(|value| format!("{value:e}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn hexes<T: fmt::UpperHex>(values: &[T]) -> String {
    values
        .iter()
        .map(|value| format!("{value:#X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn radixes() {
    println!("{:x} {:X} {:o} {:b}", 255_u8, 255_u8, 8_u8, 5_u8);
    println!(
        "{:x} {:x} {:x} {:b} {:x}",
        -1_i8, -1_i32, -2_i64, -1_i16, -1_i128
    );
    println!("{:#x} {:#X} {:#o} {:#b}", 255, 255, 8, 5);
    println!(
        "[{:#010b}] [{:08X}] [{:>6x}] [{:*<6o}] [{:^#9x}]",
        5, 3054, 255, 8, 255
    );
    println!(
        "[{:#06x}] [{:06x}] {:x} {:X}",
        -1_i8,
        -1_i8,
        u128::MAX,
        i64::MIN
    );
    println!("{:e} {:E}", 1234.5_f64, 0.00012_f32);
    println!(
        "{:e} {:E} {:e} {:e}",
        0_u8,
        1_000_i32,
        -1_234_500_i64,
        u128::MAX
    );
    println!(
        "{:.2e} {:.6e} {:.0e} {:.1e}",
        1_234_i32, 42_u8, 25_u16, 995_u32
    );
    println!(
        "{:.1e} {:.1e} {:+e} [{:>10e}] [{:010.2e}]",
        125_i32, 135_i32, 7_u8, 15_i8, -1_500_i16
    );
    println!(
        "{} {}",
        exponents(&[10_u64, 1_000_000, 123]),
        hexes(&[255_u16, 4096])
    );
}

pub fn main() {
    writers();
    builders();
    radixes();
}
