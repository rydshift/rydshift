//! A part moved out of a temporary on its own, by a field or by a pattern: the rest of the
//! temporary is dropped where the temporary would have been. And what a box in a part of a
//! local holds, moved out as that part.

/// Says when it is dropped.
pub struct Noisy(pub u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn pair(left: u8, right: u8) -> (Noisy, Noisy) {
    (Noisy(left), Noisy(right))
}

fn maybe(value: u8) -> (Option<Noisy>, Noisy) {
    (Some(Noisy(value)), Noisy(value + 1))
}

pub fn main() {
    let first = pair(1, 2).0;
    println!("took {}", first.0);
    if let (Some(kept), _) = maybe(3) {
        println!("kept {}", kept.0);
    }
    println!("after the if");
    match maybe(5) {
        (Some(left), _) => println!("left {}", left.0),
        (None, other) => println!("other {}", other.0),
    }
    let boxed = Box::new(pair(9, 10));
    let (boxed_left, _) = *boxed;
    println!("boxed left {}", boxed_left.0);
    println!("{}", pair(7, 8).1.0);
    boxes();
    println!("end of main");
}

pub fn panic_case_pattern_temporary() {
    let (left, _) = pair(17, 18);
    println!("panicking with {}", left.0);
    panic!("panic after temporary pattern");
}

/// Holds a box beside a value.
struct Holder {
    inner: Box<Noisy>,
    other: Noisy,
}

/// What a box in a field holds moves out as the field does; a ready value out of a `Poll`.
fn boxes() {
    let holder = Holder {
        inner: Box::new(Noisy(11)),
        other: Noisy(12),
    };
    let inner = *holder.inner;
    println!("inner {} beside {}", inner.0, holder.other.0);
    let pair = (Box::new(Noisy(13)), Noisy(14));
    let first = *pair.0;
    println!("first {}", first.0);
    let poll = std::task::Poll::Ready((Noisy(15), Noisy(16)));
    if let std::task::Poll::Ready((ready, _)) = poll {
        println!("ready {}", ready.0);
    }
    println!("end of boxes");
}
