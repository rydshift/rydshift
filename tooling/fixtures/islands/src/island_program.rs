//! What a library gives the binaries of its package from its island: functions that keep
//! state in a static of the island. A program has one of each static, whichever crate of it
//! reaches the static, so a binary's island is the program's and holds the library's.

use std::sync::atomic::{AtomicU32, Ordering};

/// The next ticket to hand out, which only island code reads.
static TICKETS: AtomicU32 = AtomicU32::new(0);

/// Hands out the next ticket.
pub fn next_ticket() -> u32 {
    let _ = std::mem::size_of::<u32>();
    TICKETS.fetch_add(1, Ordering::Relaxed)
}

/// How many tickets have been handed out.
pub fn tickets_handed_out() -> u32 {
    let _ = std::mem::size_of::<u32>();
    TICKETS.load(Ordering::Relaxed)
}

pub fn main() {
    let first = next_ticket();
    let second = next_ticket();
    println!(
        "tickets: {first} {second}, {} handed out",
        tickets_handed_out()
    );
}
