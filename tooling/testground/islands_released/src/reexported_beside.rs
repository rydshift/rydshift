//! Covers: fixtures_islands_released::island_reexported_releases.
//! Island code that reaches two versions of one crate under the same name, one of them through a
//! crate that re-exports it: each is the version the crate naming it was compiled against.

use fixtures_islands_counted_dependency as one;
use fixtures_islands_reexporting::counted as two;

/// An island function that counts into both versions' totals.
fn both(bytes: &[u8]) -> (u32, u32) {
    let _ = bytes.as_ptr().wrapping_add(0);
    (one::counted(3), two::counted(5))
}

pub fn main() {
    let before = (one::total(), two::total());
    println!("{:?}", both(b"bytes"));
    println!("{} {}", one::total() - before.0, two::total() - before.1);
}
