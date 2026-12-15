//! A crate with islands, written by hand: the exports the compiler generates for an island
//! function, over the support source it injects. The runtime that hosts an island is tested
//! against this, built for the island target.

#![feature(
    formatting_options,
    ptr_metadata,
    binary_heap_from_raw_vec,
    io_const_error,
    io_error_more,
    io_error_inprogress,
    io_error_too_many_open_files,
    io_error_input_output_error,
    io_error_uncategorized
)]
#![cfg_attr(rydshift_tables, feature(rydshift_tables))]

// The names at the root the injected source reaches the standard library by, as the compiler
// declares them in each crate it writes into.
#[doc(hidden)]
extern crate core as __rydshift_extern_core;
#[doc(hidden)]
extern crate std as __rydshift_extern_std;

/// The support source as a module of this crate, which is how a crate with islands has it.
#[path = "../../../rydshift_island/src/support.rs"]
mod support;
/// The island's half of the byte codec, likewise, public as an injected crate has it for the
/// crates whose codecs write through it.
#[doc(hidden)]
#[path = "../../../rydshift_island/src/wire/mod.rs"]
pub mod wire;
/// The table of the payloads of `io::Error` that cross as their values: none of this crate's.
#[doc(hidden)]
pub mod __rydshift_payloads {
    pub static PAYLOADS: &[crate::wire::payload::Payload] = &[];
}

mod copied;
mod entries;
mod lent_records;
mod proxied;
mod rows;
mod spelled;

use std::cell::Cell;
use std::hint::black_box;
use std::io::Write;

thread_local! {
    static DROPPED: Cell<u32> = const { Cell::new(0) };
}

/// Counts and announces its own drop, so a host can tell that a panic unwound through the
/// frame that held it.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        DROPPED.with(|dropped| dropped.set(dropped.get() + 1));
        println!("guard dropped");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn probe_add(left: i32, right: i32) -> i32 {
    support::guarded(|| left + right)
}

/// Divides with a guard alive: a zero divisor panics, and the guard must still be dropped.
#[unsafe(no_mangle)]
pub extern "C" fn probe_divide(dividend: i32, divisor: i32) -> i32 {
    support::guarded(|| {
        let _guard = Guard;
        println!("dividing");
        dividend / divisor
    })
}

/// Aborts with a guard alive, as Rust aborts: by a trap, with nothing dropped.
#[unsafe(no_mangle)]
pub extern "C" fn probe_abort() -> i32 {
    support::guarded(|| {
        let _guard = Guard;
        std::process::abort()
    })
}

/// How many guards have been dropped so far.
#[unsafe(no_mangle)]
pub extern "C" fn probe_dropped() -> u32 {
    support::guarded(|| DROPPED.with(Cell::get))
}

/// Always panics, with a message that is not ASCII and names its argument.
#[unsafe(no_mangle)]
pub extern "C" fn probe_refuse(width: u32) -> u32 {
    support::guarded(|| {
        assert!(
            black_box(false),
            "la largeur {width} est refus\u{e9}e \u{2192} non"
        );
        width
    })
}

/// Writes to both streams without ending either line.
#[unsafe(no_mangle)]
pub extern "C" fn probe_say(value: i32) {
    support::guarded(|| {
        print!("out {value}");
        eprint!("err {value}");
    });
}

/// A 64-bit value through the boundary and back.
#[unsafe(no_mangle)]
pub extern "C" fn probe_negate_wide(value: i64) -> i64 {
    support::guarded(|| value.wrapping_neg())
}

#[unsafe(no_mangle)]
pub extern "C" fn probe_halve(value: f64) -> f64 {
    support::guarded(|| value / 2.0)
}

/// Leaves a byte that is not UTF-8 waiting on standard output, for the flush that follows the
/// call. Returns 1 when writing it already failed.
#[unsafe(no_mangle)]
pub extern "C" fn probe_write_invalid() -> i32 {
    support::guarded(|| i32::from(std::io::stdout().write_all(&[0xFF]).is_err()))
}

/// Writes one two-byte character in two writes, flushed apart, then ends the line. Returns
/// how many of the three steps failed.
#[unsafe(no_mangle)]
pub extern "C" fn probe_split_character() -> i32 {
    support::guarded(|| {
        let mut output = std::io::stdout();
        let steps = [
            output.write_all(&[0xC3]),
            output.flush(),
            output.write_all(&[0xA9, b'\n']),
        ];
        let failed = steps.iter().filter(|step| step.is_err()).count();
        i32::try_from(failed).unwrap_or(i32::MAX)
    })
}

/// Answers with the bytes it was handed, last first.
#[unsafe(no_mangle)]
pub extern "C" fn probe_reverse() {
    support::answered(|input, output| -> Result<(), String> {
        output.extend(input.iter().rev());
        Ok(())
    });
}

/// Refuses whatever it is handed.
#[unsafe(no_mangle)]
pub extern "C" fn probe_refuse_bytes() {
    support::answered(|input, _output| -> Result<(), String> {
        Err(format!("the probe reads none of its {} bytes", input.len()))
    });
}

/// Answers with as many bytes as the `u32` it is handed says, each counting up from zero.
#[unsafe(no_mangle)]
pub extern "C" fn probe_fill() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let count: u32 = wire::Decode::decode(&mut input)?;
        input.finish()?;
        output.extend((0..count).map(|index| u8::try_from(index % 251).unwrap_or(0)));
        Ok(())
    });
}

/// Writes the start of an answer and then divides by how many bytes it was handed.
#[unsafe(no_mangle)]
pub extern "C" fn probe_divide_bytes() {
    support::answered(|input, output| -> Result<(), String> {
        let _guard = Guard;
        output.push(1);
        output.push(u8::try_from(100 / input.len()).unwrap_or(u8::MAX));
        Ok(())
    });
}

/// What a row of a table is: a name, its numbers, and whether it is marked, if that is known.
type Row = (String, Vec<u16>, Option<bool>);

/// Reads rows with the island's half of the codec and answers with a line for each, and with
/// the rows themselves, each name upper-cased and its numbers doubled.
#[unsafe(no_mangle)]
pub extern "C" fn probe_describe() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let rows: Vec<Row> = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let lines: Vec<String> = rows
            .iter()
            .map(|(name, numbers, marked)| format!("{name}: {numbers:?} {marked:?}"))
            .collect();
        let changed: Vec<Row> = rows
            .into_iter()
            .map(|(name, numbers, marked)| {
                let doubled = numbers
                    .iter()
                    .map(|number| number.wrapping_mul(2))
                    .collect();
                (name.to_uppercase(), doubled, marked)
            })
            .collect();
        wire::Encode::encode(&lines, output)?;
        wire::Encode::encode(&changed, output)?;
        Ok(())
    });
}

/// An enum of plain data, with the codec the compiler writes for one: the number of the
/// variant, and then the variant's fields in order.
enum Shape {
    Empty,
    Circle(f64),
    Rectangle { width: f32, height: f32 },
}

impl wire::Encode for Shape {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), wire::TooLong> {
        match self {
            Self::Empty => wire::encode_variant(0, output),
            Self::Circle(field0) => {
                wire::encode_variant(1, output)?;
                wire::Encode::encode(field0, output)
            }
            Self::Rectangle { width, height } => {
                wire::encode_variant(2, output)?;
                wire::Encode::encode(width, output)?;
                wire::Encode::encode(height, output)
            }
        }
    }
}

impl wire::Decode for Shape {
    fn decode(input: &mut wire::Input<'_>) -> Result<Self, wire::Malformed> {
        match wire::decode_variant(input)? {
            0 => Ok(Self::Empty),
            1 => Ok(Self::Circle(wire::Decode::decode(input)?)),
            2 => Ok(Self::Rectangle {
                width: wire::Decode::decode(input)?,
                height: wire::Decode::decode(input)?,
            }),
            index => Err(wire::Malformed::Variant(index)),
        }
    }
}

/// Reads shapes and a factor, and answers with each shape that many times as large.
#[unsafe(no_mangle)]
pub extern "C" fn probe_scale() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let shapes: Vec<Shape> = wire::Decode::decode(&mut input)?;
        let factor: f32 = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let scaled: Vec<Shape> = shapes
            .into_iter()
            .map(|shape| match shape {
                Shape::Empty => Shape::Empty,
                Shape::Circle(radius) => Shape::Circle(radius * f64::from(factor)),
                Shape::Rectangle { width, height } => Shape::Rectangle {
                    width: width * factor,
                    height: height * factor,
                },
            })
            .collect();
        wire::Encode::encode(&scaled, output)?;
        Ok(())
    });
}

/// A function as a crate declares one, borrowing all it takes.
fn label(name: &str, numbers: &[u16], marked: Option<&bool>, at: (&str, u8)) -> String {
    format!("{name} {numbers:?} {marked:?} {at:?}")
}

/// The export the compiler writes for `label`. It names none of the types it holds: each is
/// whatever the parameter it is lent as borrows.
#[unsafe(no_mangle)]
pub extern "C" fn probe_label() {
    support::answered(|input, output| {
        let _kept = wire::kept::Frame::enter();
        let mut input = wire::Input::new(input);
        let held0 = wire::lend::Held::new();
        let lent0 = input.giving_up(|input| wire::lend::Lent::lend(input, &held0))?;
        let held1 = wire::lend::Held::new();
        let lent1 = input.giving_up(|input| wire::lend::Lent::lend(input, &held1))?;
        let held2 = wire::lend::Held::new();
        let lent2 = input.giving_up(|input| wire::lend::Lent::lend(input, &held2))?;
        let held3 = wire::lend::Held::new();
        let lent3 = input.giving_up(|input| wire::lend::Lent::lend(input, &held3))?;
        input.finish()?;
        let answer = label(lent0, lent1, lent2, lent3);
        wire::Encode::encode(&answer, output)?;
        Result::<(), wire::Fault>::Ok(())
    });
}

/// A function that changes what it is lent, and then panics for a value too large.
fn push_checked(numbers: &mut Vec<u8>, value: u8, name: &str) -> u32 {
    numbers.push(value);
    assert!(value < 100, "{name} is too large at {value}");
    u32::try_from(numbers.len()).unwrap_or(u32::MAX)
}

/// The export the compiler writes for `push_checked`: what the function was lent to change
/// is written back before its answer, and when there is no answer because it panicked.
#[unsafe(no_mangle)]
pub extern "C" fn probe_push_checked() {
    support::answered(|input, output| {
        let _kept = wire::kept::Frame::enter();
        let mut input = wire::Input::new(input);
        let held0 = wire::lend::Held::new();
        let lent0 = input.giving_up(|input| wire::lend::Lent::lend(input, &held0))?;
        let held1 = wire::Decode::decode(&mut input)?;
        let held2 = wire::lend::Held::new();
        let lent2 = input.giving_up(|input| wire::lend::Lent::lend(input, &held2))?;
        input.finish()?;
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            || -> Result<Vec<u8>, wire::TooLong> {
                let answer = push_checked(lent0, held1, lent2);
                let mut written = Vec::new();
                wire::Give::give(answer, &mut written)?;
                Ok(written)
            },
        ));
        held0.give_back(output)?;
        match outcome {
            Ok(written) => output.extend(written?),
            Err(panic) => std::panic::resume_unwind(panic),
        }
        Result::<(), wire::Fault>::Ok(())
    });
}

/// Reverses a slice it is lent, which stays as long as it was.
#[unsafe(no_mangle)]
pub extern "C" fn probe_reverse_lent() {
    support::answered(|input, output| {
        let _kept = wire::kept::Frame::enter();
        let mut input = wire::Input::new(input);
        let held0 = wire::lend::Held::new();
        let lent0: &mut [u16] = input.giving_up(|input| wire::lend::Lent::lend(input, &held0))?;
        input.finish()?;
        lent0.reverse();
        held0.give_back(output)?;
        Result::<(), wire::Fault>::Ok(())
    });
}

/// A count the island keeps, which the host holds by a handle.
struct Tally {
    name: String,
    count: u32,
}

impl Drop for Tally {
    fn drop(&mut self) {
        println!("{} dropped at {}", self.name, self.count);
        // A brittle tally has no parts to share its count between, and dividing by none
        // panics.
        let parts = u32::from(self.name != "brittle");
        println!("{} each", self.count / parts);
    }
}

/// Makes a tally of the name it is handed, and gives its handle.
#[unsafe(no_mangle)]
pub extern "C" fn probe_tally() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let name: String = wire::Decode::decode(&mut input)?;
        input.finish()?;
        wire::Encode::encode(&wire::handle::give(Tally { name, count: 0 }), output)?;
        Ok(())
    });
}

/// Makes a tally for each name it is handed, and gives them back in a vector of room for one more,
/// each beside its place: the vector crosses as bytes, and each tally as the handle it is held by.
#[unsafe(no_mangle)]
pub extern "C" fn probe_tallies() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let names: Vec<String> = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let mut tallies = Vec::with_capacity(names.len().saturating_add(1));
        for (place, name) in (0_u32..).zip(names) {
            tallies.push((place, Tally { name, count: place }));
        }
        wire::parts::give_vec(tallies, output, |(place, tally), output| {
            wire::Encode::encode(&place, output)?;
            wire::Encode::encode(&wire::handle::give(tally), output)
        })?;
        Ok(())
    });
}

/// Counts one more on the tally whose handle it is handed, and gives the count.
#[unsafe(no_mangle)]
pub extern "C" fn probe_count() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host hands back a handle `probe_tally` gave, which nothing else reaches
        // during the call.
        let tally: &mut Tally = unsafe { wire::handle::borrow_mut(held) };
        tally.count += 1;
        wire::Encode::encode(&tally.count, output)?;
        Ok(())
    });
}

/// Gives the name of the tally whose handle it is handed, and where the tally is.
#[unsafe(no_mangle)]
pub extern "C" fn probe_name() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host hands back a handle `probe_tally` gave, which nothing changes during
        // the call.
        let tally: &Tally = unsafe { wire::handle::borrow(held) };
        wire::Encode::encode(&tally.name, output)?;
        wire::Encode::encode(&wire::handle::show(tally), output)?;
        Ok(())
    });
}

/// Takes back the tally whose handle it is handed, and gives its count; the tally is dropped.
#[unsafe(no_mangle)]
pub extern "C" fn probe_finish() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host gives back a handle `probe_tally` gave, and holds it no more.
        let tally: Tally = unsafe { wire::handle::take(held) };
        wire::Encode::encode(&tally.count, output)?;
        Ok(())
    });
}

/// Drops the tally whose handle it is handed, as the compiler's drop export does.
#[unsafe(no_mangle)]
pub extern "C" fn probe_release_tally(address: usize) {
    // SAFETY: the host lets go of a handle `probe_tally` gave, and holds it no more.
    support::guarded(|| unsafe { wire::handle::release::<Tally>(wire::handle::Address(address)) });
}

/// A value with a `Debug` of several lines when it is pretty.
struct Corner {
    x: i32,
    y: i32,
}

impl std::fmt::Debug for Corner {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Corner")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

/// Formats a corner with a formatter of the options it is handed, as a formatter lent to an
/// island does, and gives what was written and how the formatting ended.
#[unsafe(no_mangle)]
pub extern "C" fn probe_format() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let spec: wire::format::Spec = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let mut written = String::new();
        let mut formatter = spec.formatter(&mut written);
        let ended = std::fmt::Debug::fmt(&Corner { x: 1, y: -2 }, &mut formatter);
        wire::Encode::encode(&written, output)?;
        wire::Encode::encode(&ended, output)?;
        Ok(())
    });
}
