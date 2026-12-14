//! Two versions of one crate, each with island functions and statics of its own under the same
//! names, in one island; the first is also built published, its island functions then in the
//! island of the package that uses it, where the package's own island code reaches the same static.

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
