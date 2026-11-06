//! Floats, and integers in exponent notation with zeros of precision, written to a crate's own
//! `fmt::Write`: Rust writes the sign and each part `flt2dec` renders by its own `write_str`, a
//! run of zeros 64 at a time, and pads by one `write_char` a fill, so each call the writer sees
//! shows how the number was taken apart.

use std::fmt::{self, Write};

#[derive(Default)]
struct Calls {
    seen: Vec<String>,
}

impl Write for Calls {
    fn write_str(&mut self, piece: &str) -> fmt::Result {
        self.seen.push(format!("s{piece:?}"));
        Ok(())
    }

    fn write_char(&mut self, character: char) -> fmt::Result {
        self.seen.push(format!("c{character:?}"));
        Ok(())
    }
}

/// The calls writing `arguments` makes, joined.
fn calls(arguments: fmt::Arguments<'_>) -> String {
    let mut sink = Calls::default();
    let written = sink.write_fmt(arguments);
    format!("{written:?} {}", sink.seen.join(" "))
}

#[expect(
    clippy::unreadable_literal,
    reason = "the fixture writes floats whose digits it means to show"
)]
pub fn main() {
    let small = 0.000123_f64;
    let whole = 100.0_f64;
    let mixed = 12.375_f64;
    let negative = -2.5_f64;
    let zero = 0.0_f64;
    let negative_zero = -0.0_f64;
    let big = 1e300_f64;
    let tiny = 5e-324_f64;
    let single = 0.1_f32;
    let power = 1024.0_f64;
    println!("{}", calls(format_args!("{whole}")));
    println!("{}", calls(format_args!("{whole:?}")));
    println!("{}", calls(format_args!("{small}")));
    println!("{}", calls(format_args!("{small:?}")));
    println!("{}", calls(format_args!("{mixed}")));
    println!("{}", calls(format_args!("{mixed:.1}")));
    println!("{}", calls(format_args!("{mixed:.6}")));
    println!("{}", calls(format_args!("{whole:.0}")));
    println!("{}", calls(format_args!("{small:.2}")));
    println!("{}", calls(format_args!("{negative:>8}")));
    println!("{}", calls(format_args!("{negative:<8.2}")));
    println!("{}", calls(format_args!("{negative:^9}")));
    println!("{}", calls(format_args!("{negative:08.3}")));
    println!("{}", calls(format_args!("{mixed:+010}")));
    println!("{}", calls(format_args!("{mixed:010}")));
    println!("{}", calls(format_args!("{mixed:*>12?}")));
    println!("{}", calls(format_args!("{zero}")));
    println!("{}", calls(format_args!("{zero:?}")));
    println!("{}", calls(format_args!("{zero:.3}")));
    println!("{}", calls(format_args!("{negative_zero:+}")));
    println!("{}", calls(format_args!("{negative_zero:05}")));
    println!("{}", calls(format_args!("{:.70}", 0.5_f64)));
    println!("{}", calls(format_args!("{big:.0}")));
    println!("{}", calls(format_args!("{big}")));
    println!("{}", calls(format_args!("{big:?}")));
    println!("{}", calls(format_args!("{tiny:?}")));
    println!("{}", calls(format_args!("{tiny:.3}")));
    println!("{}", calls(format_args!("{power:.2}")));
    println!("{}", calls(format_args!("{single}")));
    println!("{}", calls(format_args!("{single:.12}")));
    println!("{}", calls(format_args!("{mixed:e}")));
    println!("{}", calls(format_args!("{mixed:E}")));
    println!("{}", calls(format_args!("{whole:e}")));
    println!("{}", calls(format_args!("{small:e}")));
    println!("{}", calls(format_args!("{mixed:.6e}")));
    println!("{}", calls(format_args!("{whole:.0e}")));
    println!("{}", calls(format_args!("{zero:e}")));
    println!("{}", calls(format_args!("{zero:.2e}")));
    println!("{}", calls(format_args!("{zero:.0E}")));
    println!("{}", calls(format_args!("{negative:+012.2e}")));
    println!("{}", calls(format_args!("{}", f64::NAN)));
    println!("{}", calls(format_args!("{:+08}", f64::NAN)));
    println!("{}", calls(format_args!("{:+}", f64::INFINITY)));
    println!("{}", calls(format_args!("{:08}", f64::NEG_INFINITY)));
    println!("{}", calls(format_args!("{:>6e}", f64::INFINITY)));
    println!("{}", calls(format_args!("{:.5e}", 1200_u32)));
    println!("{}", calls(format_args!("{:e}", 1200_u32)));
    println!("{}", calls(format_args!("{:+012.4e}", -36_i64)));
    println!("{}", calls(format_args!("{:.1e}", 1250_u16)));
}
