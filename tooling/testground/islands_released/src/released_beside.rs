//! Covers: fixtures_islands_released::island_releases.
//! Two versions of one crate with island functions, each with its own total: an island function of
//! this crate, translated code of theirs and this module all count into the same one. Built again
//! with the first version published.

use fixtures_islands_counted_dependency as one;
use islands_counted_two as two;

/// An island function of this crate, beside those of both versions.
fn own(bytes: &[u8]) -> u32 {
    let _ = bytes.as_ptr().wrapping_add(0);
    one::counted(1) + two::counted(1)
}

pub fn main() {
    println!("{} {}", one::counted(1), two::counted(1));
    println!("{} {}", one::announced(2), two::announced(2));
    println!("{} {}", one::total(), two::total());
    println!("own {}", own(b"bytes"));
    println!("{} {}", one::total(), two::total());
    println!(
        "{:?}",
        one::weighed(one::Label {
            text: "first".to_owned(),
            weight: None,
        })
    );
    println!(
        "{:?}",
        two::weighed(two::Label {
            text: "second".to_owned(),
            weights: vec![9],
        })
    );
    let held = one::Held::new("held");
    let moved = [held, one::Held::new("more")];
    println!(
        "{:?} {}",
        moved.each_ref().map(one::Held::last),
        one::total()
    );
    drop(moved);
    println!("dropped {} {}", one::total(), two::total());
    let add = one::total() % 10;
    println!("{:?}", one::mapped(&[1, 2, 3], |value| value + add));
    println!("{}", one::listed(&["a", "b"]));
}

pub fn panic_case_refused() {
    println!("{}", one::refused("no reason"));
}
