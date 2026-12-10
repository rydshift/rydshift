//! Covers: fixtures_islands::bin::island_binary.
//! A binary with island functions of its own, which call its library's: a binary's island is
//! the program's, and holds the library's island functions with its own, so the two share every
//! static of the program.

use testground_islands::island_crates::{next_ticket, tickets_handed_out};

fn take_ticket() -> u32 {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    next_ticket()
}

fn two_tickets() -> (u32, u32) {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    (next_ticket(), next_ticket())
}

fn handed_out() -> u32 {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    tickets_handed_out()
}

fn main() {
    println!("first: {}", take_ticket());
    let (second, third) = two_tickets();
    println!("then two: {second} {third} and one more: {}", take_ticket());
    println!(
        "handed out: {} a word is {} bytes",
        handed_out(),
        std::mem::size_of::<u64>()
    );
}
