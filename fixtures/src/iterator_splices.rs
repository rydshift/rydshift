//! `Vec::splice` of any iterator, whose `Splice` gives up what the range names and whose drop
//! puts the replacements in, as Rust's does: into the places left, then as many more as the
//! replacements' hint says are left, then the rest gathered; past the end as `extend` does. The
//! capacity grows as Rust's `move_tail` grows it.

struct Counted {
    left: i32,
    hint: usize,
}

impl Iterator for Counted {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        println!("next {}", self.left);
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some(self.left * 10)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        println!("size_hint {}", self.hint);
        (self.hint, None)
    }
}

struct Loud(i32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn lazy() {
    let mut values = vec![1, 2, 3, 4, 5];
    let spliced = values.splice(1..3, Counted { left: 4, hint: 1 });
    println!("made");
    let taken: Vec<i32> = spliced.collect();
    println!("{taken:?} {values:?} {}", values.capacity());
}

fn exact_hint() {
    let mut values = vec![1, 2, 3, 4, 5];
    values.splice(1..2, Counted { left: 5, hint: 5 });
    println!("{values:?} {}", values.capacity());
}

fn shorter() {
    let mut values = vec![1, 2, 3, 4, 5];
    values.splice(0..4, Counted { left: 2, hint: 0 });
    println!("{values:?} {}", values.capacity());
}

fn at_end() {
    let mut values = vec![1, 2, 3];
    values.splice(3.., Counted { left: 3, hint: 0 });
    println!("{values:?} {}", values.capacity());
}

fn arrays() {
    let mut values = vec![1, 2, 3];
    let mut spliced = values.splice(1..2, [7, 8, 9, 10]);
    println!("{:?}", spliced.next());
    drop(spliced);
    println!("{values:?} {}", values.capacity());
    let mut more = Vec::with_capacity(10);
    more.extend([1, 2, 3]);
    let replaced: Vec<i32> = more.splice(.., vec![4, 5]).collect();
    println!("{replaced:?} {more:?} {}", more.capacity());
}

fn dropped() {
    let mut values = vec![Loud(1), Loud(2), Loud(3)];
    let mut spliced = values.splice(0..2, [Loud(4)]);
    let first = spliced.next();
    println!("took {}", first.as_ref().map_or(0, |loud| loud.0));
    drop(spliced);
    println!("spliced");
    drop(first);
    println!("{}", values.len());
}

#[expect(
    clippy::useless_vec,
    reason = "the fixture maps an iterator of a vector"
)]
fn mapped() {
    let mut values = vec![1, 2, 3, 4];
    let source = vec![5, 6, 7];
    values.splice(
        1..3,
        source
            .iter()
            .map(|value| value * 2)
            .filter(|value| *value > 10),
    );
    println!("{values:?} {}", values.capacity());
}

pub fn main() {
    lazy();
    exact_hint();
    shorter();
    at_end();
    arrays();
    dropped();
    mapped();
}

/// A replacement that panics part way leaves those placed, and drops the rest of the vector.
pub fn panic_case_replacement_panics() {
    let mut values = vec![Loud(1), Loud(2), Loud(3)];
    let mut made = 10;
    values.splice(
        0..1,
        std::iter::from_fn(|| {
            made += 1;
            assert!(made < 13, "replacement {made}");
            Some(Loud(made))
        }),
    );
}
