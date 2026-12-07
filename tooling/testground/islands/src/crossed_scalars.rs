//! Covers: fixtures_islands::island_scalars, fixtures_islands::island_floats,
//! fixtures_islands::island_wide_integers, fixtures_islands::island_pointer_sized.
//! Island functions that take and give one value of each kind that crosses as itself: `bool`,
//! `char` and its invalid scalars, every integer to 64 bits at its edges and past 2^53, widened,
//! narrowed and several to a call, `f32` and `f64` bit for bit (signed zeros, subnormals,
//! infinities, NaN), arithmetic that must stay single precision, and truncating casts. `usize`
//! and `isize` are as wide in the island as in the program: alone, in a sequence and a struct,
//! and as the island's own answers to what depends on the width of a pointer. A number that is
//! never zero crosses as its integer, and as one in an option, and an exit code as its status.

use crate::aside::through_memory;

/// A function per type that gives its argument back, plus one, through the island.
macro_rules! bumps {
    ($($name:ident: $kind:ty),*) => {
        $(fn $name(value: $kind) -> $kind {
            through_memory!(value).wrapping_add(1)
        })*
    };
}

/// A function per pair of types that casts its argument as `as` does, through the island.
macro_rules! casts {
    ($($name:ident: $from:ty => $to:ty),*) => {
        $(fn $name(value: $from) -> $to {
            through_memory!(value) as $to
        })*
    };
}

bumps!(bump_i8: i8, bump_u8: u8, bump_i16: i16, bump_u16: u16, bump_i32: i32, bump_u32: u32, bump_i64: i64, bump_u64: u64, bump_isize: isize, bump_usize: usize);

casts!(
    low_byte: u64 => u8,
    low_signed_byte: i32 => i8,
    low_half: u32 => u16,
    low_signed_half: i64 => i16,
    widened: i8 => i64,
    widened_unsigned: u16 => u64,
    as_signed: u64 => i64,
    as_unsigned: i64 => u64,
    narrowed: f64 => f32,
    widened_single: f32 => f64,
    truncated: f64 => i32,
    truncated_wide: f64 => u64,
    from_integer: i64 => f64
);

fn flip(flag: bool) -> bool {
    !through_memory!(flag)
}

fn is_negative(value: i64) -> bool {
    through_memory!(value) < 0
}

fn scalar_of(letter: char) -> u32 {
    u32::from(through_memory!(letter))
}

fn next_letter(letter: char) -> char {
    char::from_u32(u32::from(through_memory!(letter)) + 1).unwrap_or(letter)
}

fn letter_of(scalar: u32) -> char {
    char::from_u32(through_memory!(scalar)).unwrap_or('\u{FFFD}')
}

fn join(high: u32, low: u32) -> u64 {
    (u64::from(through_memory!(high)) << 32) | u64::from(low)
}

fn blend_narrow(flag: bool, letter: char, small: i8, byte: u8) -> u32 {
    let mut total = u32::from(through_memory!(flag));
    for part in [u32::from(letter), small as u32, u32::from(byte)] {
        total = total.wrapping_mul(31).wrapping_add(part);
    }
    total
}

fn blend_wide(short: i16, half: u16, whole: i32, word: u32) -> u32 {
    let mut total = through_memory!(short) as u32;
    for part in [u32::from(half), whole as u32, word] {
        total = total.wrapping_mul(31).wrapping_add(part);
    }
    total
}

fn sum(first: i64, second: u8, third: u64, fourth: i32) -> i64 {
    through_memory!(first)
        .wrapping_add(i64::from(second))
        .wrapping_add(third as i64)
        .wrapping_add(i64::from(fourth))
}

fn largest() -> u64 {
    through_memory!(u64::MAX)
}

fn lowest() -> i32 {
    through_memory!(i32::MIN)
}

fn nothing() {
    through_memory!(());
}

fn rebound(mut value: u32) -> u32 {
    value += through_memory!(1);
    value
}

fn bits_of(value: f64) -> u64 {
    // SAFETY: an `f64` is eight bytes, and any eight bytes are a `u64`.
    unsafe { (&raw const value).cast::<u64>().read_unaligned() }
}

fn from_bits(bits: u64) -> f64 {
    // SAFETY: a `u64` is eight bytes, and any eight bytes are an `f64`.
    unsafe { (&raw const bits).cast::<f64>().read_unaligned() }
}

fn single_bits_of(value: f32) -> u32 {
    // SAFETY: an `f32` is four bytes, and any four bytes are a `u32`.
    unsafe { (&raw const value).cast::<u32>().read_unaligned() }
}

fn single_from_bits(bits: u32) -> f32 {
    // SAFETY: a `u32` is four bytes, and any four bytes are an `f32`.
    unsafe { (&raw const bits).cast::<f32>().read_unaligned() }
}

fn halve(value: f64) -> f64 {
    through_memory!(value) / 2.0
}

fn root(value: f64) -> f64 {
    through_memory!(value).sqrt()
}

fn is_nan(value: f32) -> bool {
    through_memory!(value).is_nan()
}

fn add_singles(left: f32, right: f32) -> f32 {
    through_memory!(left) + right
}

fn multiply_singles(left: f32, right: f32) -> f32 {
    through_memory!(left) * right
}

/// The capacity of a vector of zero-sized values, which is the widest `usize` there is, and the
/// bytes of a pointer, as the island answers them.
fn pointer_widths() -> (usize, usize) {
    let units: Vec<()> = Vec::new();
    (through_memory!(units.capacity()), size_of::<usize>())
}

fn total_sizes(sizes: Vec<(u8, usize)>) -> u64 {
    // The slice is read back, which copies no owner of the vector's memory.
    let sizes: &[(u8, usize)] = through_memory!(sizes.as_slice());
    sizes.iter().fold(0_u64, |total, (weight, size)| {
        let size = u64::try_from(*size).unwrap_or(u64::MAX);
        total.wrapping_add(u64::from(*weight).wrapping_mul(size))
    })
}

pub struct Span {
    pub start: isize,
    pub length: u32,
}

fn span_end(span: &Span) -> isize {
    through_memory!(span.start).wrapping_add(isize::try_from(span.length).unwrap_or(isize::MAX))
}

fn halves(value: usize) -> Vec<usize> {
    let value = through_memory!(value);
    vec![value / 2, value - value / 2]
}

/// A number that is never zero, halved in the island and given back where the half is not
/// zero: it crosses as its integer both ways, and as one in an option.
/// An exit code the island makes of a status, crossed back as the status it holds.
fn exit_of(status: u8) -> std::process::ExitCode {
    std::process::ExitCode::from(through_memory!(status))
}

fn same_exit(code: std::process::ExitCode) -> std::process::ExitCode {
    through_memory!(code)
}

fn halved(value: std::num::NonZero<i32>) -> Option<std::num::NonZero<i32>> {
    std::num::NonZero::new(through_memory!(value).get() / 2)
}

pub fn main() {
    let letters = [
        'a',
        '\0',
        '\u{E9}',
        '\u{D7FF}',
        '\u{E000}',
        '\u{1F600}',
        '\u{10FFFF}',
    ];
    println!(
        "{} {} {:?} {:?}",
        flip(true),
        flip(false),
        letters.map(scalar_of),
        letters.map(next_letter)
    );
    println!(
        "{:?}",
        [
            0x41_u32,
            0x1F600,
            0xD800,
            0xDFFF,
            0x10FFFF,
            0x110000,
            u32::MAX
        ]
        .map(letter_of)
    );
    println!(
        "{:?} {:?} {:?}",
        [i8::MIN, -1, 0, i8::MAX].map(bump_i8),
        [0_u8, 127, 128, u8::MAX].map(bump_u8),
        [i8::MIN, -1, i8::MAX].map(widened)
    );
    println!(
        "{:?} {:?} {:?}",
        [i16::MIN, -1, i16::MAX].map(bump_i16),
        [0_u16, 32_768, u16::MAX].map(bump_u16),
        [0_u16, u16::MAX].map(widened_unsigned)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        [i32::MIN, -1, i32::MAX].map(bump_i32),
        [0_u32, 0x7FFF_FFFF, 0x8000_0000, u32::MAX].map(bump_u32),
        [i32::MIN, -1, 255].map(low_signed_byte),
        [0xFFFF_FF80_u32, 65_536].map(low_half)
    );
    let signed = [
        i64::MIN,
        -9_007_199_254_740_993,
        -9_007_199_254_740_992,
        -1,
        0,
        9_007_199_254_740_993,
        i64::MAX,
    ];
    println!(
        "{:?} {:?} {:?} {:?}",
        signed.map(bump_i64),
        signed.map(is_negative),
        signed.map(as_unsigned),
        signed.map(low_signed_half)
    );
    let unsigned = [
        0_u64,
        0xFFFF_FFFF,
        0x1_0000_0000,
        9_007_199_254_740_993,
        0x8000_0000_0000_0001,
        u64::MAX,
    ];
    println!(
        "{:?} {:?} {:?}",
        unsigned.map(bump_u64),
        unsigned.map(as_signed),
        unsigned.map(low_byte)
    );
    println!(
        "{} {} {} {} {}",
        join(0, 0),
        join(u32::MAX, u32::MAX),
        join(0x8000_0000, 1),
        largest(),
        lowest()
    );
    nothing();
    println!(
        "{} {} {} {} {}",
        blend_narrow(true, '\u{1F600}', -7, 250),
        blend_wide(-30_000, 60_000, i32::MIN, u32::MAX),
        sum(i64::MAX, 255, u64::MAX, i32::MIN),
        sum(-1, 0, 0, 1),
        rebound(41)
    );
    let doubles = [
        0.0_f64,
        -0.0,
        1.5,
        0.1,
        f64::MIN_POSITIVE,
        5e-324,
        f64::MAX,
        f64::EPSILON,
        9_007_199_254_740_993.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        2_147_483_647.9,
        -3e9,
    ];
    println!(
        "{:?}",
        doubles.map(|value| (bits_of(value), halve(value), root(value), narrowed(value)))
    );
    println!(
        "{:?} {:?}",
        doubles.map(truncated),
        doubles.map(truncated_wide)
    );
    println!(
        "{:?}",
        [
            0_u64,
            0x8000_0000_0000_0000,
            0x3FF0_0000_0000_0001,
            1,
            0x7FF0_0000_0000_0000,
            0xFFF0_0000_0000_0000
        ]
        .map(from_bits)
    );
    let singles = [
        0.0_f32,
        -0.0,
        0.1,
        16_777_216.0,
        16_777_217.0,
        f32::MIN_POSITIVE,
        1e-45,
        f32::MAX,
        f32::INFINITY,
        f32::NAN,
    ];
    println!(
        "{:?} {:?} {:?}",
        singles.map(single_bits_of),
        singles.map(widened_single),
        singles.map(is_nan)
    );
    println!(
        "{:?}",
        [0_u32, 0x8000_0000, 0x3F80_0001, 1, 0x7F80_0000].map(single_from_bits)
    );
    println!(
        "{} {} {} {}",
        add_singles(0.1, 0.2),
        add_singles(16_777_216.0, 1.0),
        multiply_singles(f32::MAX, 2.0),
        multiply_singles(1e-30, 1e-30)
    );
    println!(
        "{:?}",
        [9_007_199_254_740_993, i64::MIN, i64::MAX].map(from_integer)
    );
    println!(
        "{:?} {:?}",
        [0, 9_007_199_254_740_993, usize::MAX - 1, usize::MAX].map(bump_usize),
        [isize::MIN, -1, 9_007_199_254_740_993, isize::MAX].map(bump_isize)
    );
    println!(
        "{:?} {:?} {:?}",
        pointer_widths(),
        halves(usize::MAX),
        halves(9_007_199_254_740_993)
    );
    println!(
        "{} {} {}",
        total_sizes(vec![(1, 2), (3, 0x1_0000_0000), (2, usize::MAX)]),
        span_end(&Span {
            start: -5,
            length: 3
        }),
        span_end(&Span {
            start: isize::MAX,
            length: 1
        })
    );
    for value in [i32::MIN, -3, 1, 9] {
        println!(
            "halved {value}: {:?}",
            std::num::NonZero::new(value).map(halved)
        );
    }
    println!(
        "exit codes: {:?} {:?} {} {}",
        exit_of(3),
        same_exit(std::process::ExitCode::FAILURE),
        same_exit(exit_of(255)) == std::process::ExitCode::from(255),
        same_exit(std::process::ExitCode::SUCCESS) == exit_of(1)
    );
}
