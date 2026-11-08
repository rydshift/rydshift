//! Covers: fixtures_capacity_binary::bin::capacity_reader.
//! Reads the capacity of strings its library made, which the library alone never reads.

use testground_capacity_binary::room_made::{grown, roomy};

fn main() {
    let made = roomy();
    let pushed = grown(9);
    println!("{made} {} {pushed} {}", made.capacity(), pushed.capacity());
}
