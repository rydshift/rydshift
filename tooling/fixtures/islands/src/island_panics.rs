//! Panics in island functions. A panic unwinds inside the island, with every destructor on
//! the way run, and goes on through the program that called it as the panic it is.

/// A value read back through a raw pointer, which is what sets a function aside.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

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
    let index = through_memory!(index) as usize;
    bytes[index]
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

pub fn main() {
    println!("checked: {}", checked(9));
    println!("incremented: {}", incremented(254));
    println!("divided: {} {}", divided(7, 2), divided(-7, 2));
    println!("indexed: {}", indexed(2));
    println!("unwrapped: {}", unwrapped(true));
    println!("parsed: {}", parsed(true));
    println!("guarded: {}", guarded(3));
    plain(false);
    with_a_payload(false);
    with_text(false);
    println!("half a line: {}", half_a_line(1));
    println!("caught: {} {}", caught(4), caught(40));
    println!("and the island still answers: {}", checked(5));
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
    println!("first: {}", checked(1));
    println!("second: {}", guarded(2));
    checked(14);
}

pub fn panic_case_after_half_a_line() {
    half_a_line(15);
}
