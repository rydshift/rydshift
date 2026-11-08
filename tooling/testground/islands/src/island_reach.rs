//! Covers: fixtures_islands::island_panics, fixtures_islands::island_modules.
//! Panics in island functions, which unwind inside the island with every destructor on the way
//! run and go on through the program that called it as the panic they are: assertions,
//! overflow, division, indexing, `unwrap`, `expect`, a bare panic, a payload, text over lines,
//! half a written line, and one the island catches itself; and island functions wherever a
//! module can declare one and however: nested and sibling modules, a module of one line, a
//! macro, inside a function, a type and a closure, `unsafe`, raw names, `extern "C"`, attributes
//! and `const fn`.

use crate::aside::through_memory;

/// Says when it is dropped.
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn checked(value: u32) -> u32 {
    assert!(
        through_memory!(value) < 10,
        "the value {value} is too large"
    );
    value
}

fn incremented(value: u8) -> u8 {
    through_memory!(value) + 1
}

fn divided(dividend: i32, divisor: i32) -> i32 {
    through_memory!(dividend) / divisor
}

fn indexed(index: u32) -> u8 {
    let bytes = [1_u8, 2, 3];
    bytes[through_memory!(index) as usize]
}

fn unwrapped(present: bool) -> u32 {
    let value = if through_memory!(present) {
        Some(7)
    } else {
        None
    };
    value.unwrap()
}

fn parsed(valid: bool) -> u32 {
    let text = if through_memory!(valid) { "42" } else { "4x" };
    text.parse::<u32>().expect("the text is a number")
}

fn guarded(value: u32) -> u32 {
    let _outer = Guard("the outer guard of the island");
    let _inner = Guard("the inner guard of the island");
    checked(through_memory!(value))
}

fn plain(panics: bool) {
    if through_memory!(panics) {
        panic!();
    }
}

fn with_a_payload(panics: bool) {
    if through_memory!(panics) {
        std::panic::panic_any(7_u8);
    }
}

fn with_text(panics: bool) {
    if through_memory!(panics) {
        panic!("caf\u{e9} \u{2192} \u{1F600}, with a\nsecond line");
    }
}

fn half_a_line(value: u32) -> u32 {
    print!("the island wrote half a line and ");
    checked(through_memory!(value))
}

/// Panics and catches it, all inside the island: nothing of it reaches the program.
fn caught(value: u32) -> u32 {
    let attempted = through_memory!(value);
    std::panic::catch_unwind(|| checked(attempted)).unwrap_or(0)
}

mod inner {
    pub fn width() -> u32 {
        std::mem::size_of::<u64>() as u32
    }

    pub mod deeper {
        pub fn width() -> u32 {
            std::mem::size_of::<u16>() as u32
        }

        fn hidden() -> u32 {
            std::mem::align_of::<u32>() as u32
        }

        /// Translated, and reaches an island function nothing outside the module can name.
        pub fn shown() -> u32 {
            hidden() * 10
        }
    }
} // the brace before this comment closes `inner`

// Kept on one line: the export is written before a brace that shares its line.
#[rustfmt::skip]
mod of_one_line { pub fn width() -> u32 { std::mem::size_of::<u8>() as u32 } }

/// Declares an island function.
macro_rules! measured {
    ($name:ident, $measured:ty) => {
        fn $name() -> u32 {
            std::mem::size_of::<$measured>() as u32
        }
    };
}

measured!(from_a_macro, [u16; 5]);

fn around_a_function() -> u32 {
    fn within() -> u32 {
        std::mem::size_of::<u32>() as u32
    }
    within() + 100
}

fn around_a_type(scale: u32) -> u32 {
    struct Within(u32);

    impl Within {
        fn measured(&self) -> u32 {
            self.0 * std::mem::size_of::<u16>() as u32
        }
    }
    Within(scale).measured()
}

fn around_a_closure(scale: u32) -> u32 {
    let measure = || std::mem::align_of::<u16>() as u32;
    measure() * scale
}

/// # Safety
///
/// Always safe: the marker is what is exercised.
pub unsafe fn unchecked(value: u32) -> u32 {
    value + std::mem::size_of::<u8>() as u32
}

fn r#loop(r#type: u32) -> u32 {
    r#type + std::mem::size_of::<u16>() as u32
}

pub fn exported(value: i32, flag: bool) -> i32 {
    if flag {
        value - std::mem::size_of::<i32>() as i32
    } else {
        value
    }
}

extern "C" fn with_the_c_convention(value: u32) -> u32 {
    value * std::mem::align_of::<u64>() as u32
}

#[inline(never)]
#[cold]
#[must_use]
fn with_attributes() -> u32 {
    std::mem::size_of::<i64>() as u32
}

const fn constant(value: u32) -> u32 {
    value + std::mem::size_of::<u32>() as u32
}

pub fn main() {
    println!(
        "{} {} {} {} {} {}",
        checked(9),
        incremented(254),
        divided(7, 2),
        divided(-7, 2),
        indexed(2),
        unwrapped(true)
    );
    println!("{} {}", parsed(true), guarded(3));
    plain(false);
    with_a_payload(false);
    with_text(false);
    println!("{}", half_a_line(1));
    println!("{} {} {}", caught(4), caught(40), checked(5));
    println!(
        "{} {} {} {} {}",
        inner::width(),
        inner::deeper::width(),
        of_one_line::width(),
        inner::deeper::shown(),
        from_a_macro()
    );
    // SAFETY: the function is safe to call with any value.
    let unchecked_value = unsafe { unchecked(41) };
    println!(
        "{} {} {} {} {unchecked_value} {} {} {} {}",
        exported(46, true),
        around_a_function(),
        around_a_closure(21),
        around_a_type(9),
        r#loop(40),
        with_the_c_convention(5),
        with_attributes(),
        constant(38)
    );
}

pub fn panic_case_message() {
    checked(12);
}

pub fn panic_case_overflow() {
    incremented(u8::MAX);
}

pub fn panic_case_division_by_zero() {
    divided(1, 0);
}

pub fn panic_case_division_overflow() {
    divided(i32::MIN, -1);
}

pub fn panic_case_index() {
    indexed(7);
}

pub fn panic_case_unwrap() {
    unwrapped(false);
}

pub fn panic_case_expect() {
    parsed(false);
}

pub fn panic_case_explicit() {
    plain(true);
}

pub fn panic_case_payload() {
    with_a_payload(true);
}

pub fn panic_case_text() {
    with_text(true);
}

pub fn panic_case_island_destructors() {
    println!("before");
    guarded(11);
    println!("never printed");
}

pub fn panic_case_program_destructors() {
    let _guard = Guard("the guard of the program");
    println!("calling");
    checked(13);
    println!("never printed");
}

pub fn panic_case_after_calls_that_returned() {
    println!("first: {} second: {}", checked(1), guarded(2));
    checked(14);
}

pub fn panic_case_after_half_a_line() {
    half_a_line(15);
}
