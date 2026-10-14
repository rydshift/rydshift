//! What island functions print. The island's output and the program's are one stream each:
//! a line one side leaves open is finished by the other, in the order they wrote.

use std::io::Write;

/// A value read back through a raw pointer, which is what sets a function aside.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

fn line(count: u32) {
    println!("island line {}", through_memory!(count));
}

fn open(count: u32) {
    print!("island start {} ", through_memory!(count));
}

fn close(count: u32) {
    println!("island end {}", through_memory!(count));
}

fn warn(code: u32) {
    eprintln!("island warning {}", through_memory!(code));
}

fn open_warning(code: u32) {
    eprint!("island warning {} ", through_memory!(code));
}

fn rows(count: u32) {
    for row in 0..through_memory!(count) {
        println!("row {row} of {count}: {}", "x".repeat((row % 70) as usize));
    }
}

fn long_line(length: u32) {
    println!("{}", "y".repeat(through_memory!(length) as usize));
}

fn wide_text(times: u32) {
    for _ in 0..through_memory!(times) {
        println!("gr\u{f6}\u{df}e \u{2192} \u{5927}\u{304d}\u{3055} \u{1F600}");
    }
}

/// Writes one character of two bytes in two writes, flushed apart.
fn split_character(times: u32) -> u32 {
    let mut failed = 0;
    for _ in 0..through_memory!(times) {
        let mut output = std::io::stdout();
        let steps = [
            output.write_all(&[0xC3]),
            output.flush(),
            output.write_all(&[0xA9, b'\n']),
        ];
        failed += steps.iter().filter(|step| step.is_err()).count() as u32;
    }
    failed
}

fn both(count: u32) {
    println!("island out {}", through_memory!(count));
    eprintln!("island err {count}");
}

pub fn main() {
    println!("program line");
    line(1);
    print!("program start ");
    open(2);
    print!("program middle ");
    close(2);
    println!("program line again");
    open(3);
    println!("closed by the program");
    print!("opened by the program, ");
    line(4);
    warn(5);
    eprintln!("program warning");
    open_warning(6);
    eprintln!("closed by the program");
    eprint!("opened by the program, ");
    warn(7);
    both(8);
    rows(1500);
    long_line(100_000);
    wide_text(3);
    println!("split characters failed: {}", split_character(2));
    print!("left open by the program, ");
    open(9);
}
