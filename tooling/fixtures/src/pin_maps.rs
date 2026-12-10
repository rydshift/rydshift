//! A pin's `map_unchecked` and `map_unchecked_mut`: a pin of a field of what a pin holds, read
//! and written through, made directly and by generic code, and the location a tracked closure
//! or a tracked function each calls reports.

use std::fmt::Display;
use std::panic::Location;
use std::pin::Pin;

struct Pair {
    left: u32,
    right: String,
}

fn project<T, U: ?Sized>(pinned: Pin<&T>, field: impl FnOnce(&T) -> &U) -> Pin<&U> {
    // SAFETY: what the closure gives is part of the pinned value, which never moves.
    unsafe { pinned.map_unchecked(field) }
}

#[track_caller]
fn tracked_left(pair: &Pair) -> &u32 {
    println!("item at {}", Location::caller());
    &pair.left
}

pub fn main() {
    let mut pair = Pair {
        left: 4,
        right: String::from("pinned"),
    };
    // SAFETY: the field is never moved out of the pair, which is never moved while pinned.
    let right: Pin<&String> = unsafe { Pin::new(&pair).map_unchecked(|pair| &pair.right) };
    println!("right {}", right.get_ref());
    // SAFETY: as above.
    let mut left = unsafe { Pin::new(&mut pair).map_unchecked_mut(|pair| &mut pair.left) };
    *left.as_mut().get_mut() += 3;
    println!("left {}", pair.left);
    let text: Pin<&str> = project(Pin::new(&pair), |pair| pair.right.as_str());
    println!("text {}", text.get_ref());
    let shown: Pin<&dyn Display> = project(Pin::new(&pair), |pair| &pair.left as &dyn Display);
    println!("shown {}", shown.get_ref());
    // SAFETY: as above.
    let located = unsafe {
        Pin::new(&pair).map_unchecked(
            #[track_caller]
            |pair: &Pair| {
                println!("closure at {}", Location::caller());
                &pair.left
            },
        )
    };
    println!("located {}", located.get_ref());
    // SAFETY: as above.
    let mut written = unsafe {
        Pin::new(&mut pair).map_unchecked_mut(
            #[track_caller]
            |pair: &mut Pair| {
                println!("mutable closure at {}", Location::caller());
                &mut pair.right
            },
        )
    };
    written.as_mut().get_mut().push_str(" twice");
    println!("written {}", pair.right);
    // SAFETY: as above.
    let item = unsafe { Pin::new(&pair).map_unchecked(tracked_left) };
    println!("item {}", item.get_ref());
}
