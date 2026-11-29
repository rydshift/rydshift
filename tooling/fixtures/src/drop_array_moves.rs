//! Elements moved out of an array by a pattern: each moves on its own, as a field of a struct
//! does, and the elements the pattern leaves are dropped where the array would have been, in
//! order. The rest of a pattern bound by value takes the elements it stands for. And an
//! or-pattern whose alternatives take different parts.

/// Says when it is dropped.
pub struct Noisy(pub u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn whole() {
    let array = [Noisy(1), Noisy(2)];
    let [first, second] = array;
    println!("took {} and {}", first.0, second.0);
}

fn front() {
    let array = [Noisy(3), Noisy(4), Noisy(5)];
    let [first, ..] = array;
    println!("took {}", first.0);
}

fn back() {
    let array = [Noisy(6), Noisy(7), Noisy(8)];
    let [.., last] = array;
    println!("took {}", last.0);
}

fn rest() {
    let array = [Noisy(9), Noisy(10), Noisy(11), Noisy(12)];
    let [first, middle @ .., last] = array;
    println!(
        "took {}, {} in the middle, and {}",
        first.0,
        middle.len(),
        last.0
    );
}

fn nested() {
    let array = [(Noisy(13), Noisy(14)), (Noisy(15), Noisy(16))];
    let [(left, _), ..] = array;
    println!("took {}", left.0);
}

fn matched(array: [Noisy; 3]) {
    match array {
        [Noisy(0), ..] => println!("starts at zero"),
        [_, middle, _] => println!("middle {}", middle.0),
    }
}

pub fn main() {
    whole();
    front();
    back();
    rest();
    nested();
    matched([Noisy(17), Noisy(18), Noisy(19)]);
    alternatives();
    println!("end of main");
}

pub fn panic_case_array_partial_move() {
    let array = [Noisy(26), Noisy(27), Noisy(28)];
    let [first, ..] = array;
    println!("panicking with {}", first.0);
    panic!("panic after array partial move");
}

/// An or-pattern whose alternatives move different parts: what moved is what the alternative
/// that matched moved, and the rest of the value drops where it would have.
fn either(pair: (Option<Noisy>, Option<Noisy>)) {
    match pair {
        (Some(kept), _) | (None, Some(kept)) => println!("kept {}", kept.0),
        (None, None) => println!("none"),
    }
    println!("after the match");
}

fn alternatives() {
    either((Some(Noisy(20)), Some(Noisy(21))));
    either((None, Some(Noisy(22))));
    either((None, None));
    let nested = (Some(Noisy(23)), (Some(Noisy(24)), Noisy(25)));
    if let (Some(first), (Some(_), _)) | (None, (Some(first), _)) = nested {
        println!("first {}", first.0);
    }
    println!("end of alternatives");
}
