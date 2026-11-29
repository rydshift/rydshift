//! A value with drop glue made as an operand is dropped where a later operand panics, as the
//! panic unwinds and before the locals, whether the later operand is a call or computed by
//! statements of its own.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}

fn boom() -> u32 {
    println!("boom");
    panic!("boom")
}

fn chosen(value: u32) -> bool {
    println!("choose {value}");
    value > 1
}

fn take(value: Noisy, count: u32) {
    println!("take {} {count}", value.0);
}

pub fn main() {
    take(make("first"), 1);
    take(make("second"), if chosen(2) { 2 } else { 3 });
    take(make("third"), if chosen(0) { 4 } else { 5 });
}

pub fn panic_case_call() {
    let _held = Noisy("held");
    take(make("made"), boom());
}

pub fn panic_case_computed() {
    let _held = Noisy("held");
    take(make("made"), if chosen(2) { boom() } else { 1 });
}
