//! Reads the capacity of strings its library made, which the library alone never reads.

use fixtures_capacity_binary::roomy::{grown, roomy};

fn main() {
    let made = roomy();
    let pushed = grown(9);
    println!(
        "{} {} {} {}",
        made,
        made.capacity(),
        pushed,
        pushed.capacity()
    );
}
