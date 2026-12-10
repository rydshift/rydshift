//! A binary with island functions of its own, which call its library's: a binary's island is
//! the program's, and holds the library's island functions with its own, so the two share
//! every static of the program.

use fixtures_islands::island_program::{next_ticket, tickets_handed_out};

/// Takes a ticket in the island, through the library's function, as Rust calls it.
fn take_ticket() -> u32 {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    next_ticket()
}

/// Takes two tickets in the island.
fn two_tickets() -> (u32, u32) {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    (next_ticket(), next_ticket())
}

fn handed_out() -> u32 {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    tickets_handed_out()
}

fn width_of_a_word() -> u32 {
    std::mem::size_of::<u64>() as u32
}

fn main() {
    println!("first: {}", take_ticket());
    let (second, third) = two_tickets();
    println!("then two: {second} {third}");
    println!("and one more: {}", take_ticket());
    println!("handed out: {}", handed_out());
    println!("a word is {} bytes", width_of_a_word());
}
