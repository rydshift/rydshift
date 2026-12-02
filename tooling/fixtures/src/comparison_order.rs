//! Which comparison method Rust calls, with which value on the left: `max` asks `other < self`,
//! `clamp` asks `<=`, `<` and `>`, a slice's `starts_with` puts the prefix on the left, and a
//! wrapper or a tuple hands on the `lt` of what it holds, a `Reverse` made by `map(Reverse)` too.

use std::cell::{Cell, RefCell};
use std::cmp::{Ordering, Reverse};
use std::rc::Rc;

/// Says which of its methods is asked, and of which values.
#[derive(Debug)]
struct Loud(u32, char);

impl PartialEq for Loud {
    fn eq(&self, other: &Self) -> bool {
        println!("eq {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0 == other.0
    }
}

impl Eq for Loud {}

impl PartialOrd for Loud {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    fn lt(&self, other: &Self) -> bool {
        println!("lt {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0 < other.0
    }

    fn gt(&self, other: &Self) -> bool {
        println!("gt {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0 > other.0
    }
}

impl Ord for Loud {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {}{} {}{}", self.0, self.1, other.0, other.1);
        self.0.cmp(&other.0)
    }
}

/// Drops loudly, and is ordered by its value.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Overrides `max`, which `cmp::max` then calls.
#[derive(Debug, PartialEq, Eq)]
struct Picky(u32);

impl PartialOrd for Picky {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Picky {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }

    fn max(self, other: Self) -> Self {
        println!("own max");
        if self.0.is_multiple_of(2) {
            self
        } else {
            other
        }
    }
}

fn below<T: PartialOrd>(left: &T, right: &T) -> bool {
    left < right
}

fn differ<T: PartialEq>(left: &T, right: &T) -> bool {
    left != right
}

fn shared_equal<T: PartialEq>(left: &Rc<T>, right: &Rc<T>) -> bool {
    left == right
}

fn largest<T: Ord>(left: T, right: T) -> T {
    left.max(right)
}

pub fn main() {
    println!("{:?}", std::cmp::max(Loud(1, 'a'), Loud(1, 'b')));
    println!("{:?}", std::cmp::min(Loud(1, 'a'), Loud(1, 'b')));
    println!("{:?}", Loud(5, 'a').clamp(Loud(1, 'b'), Loud(3, 'c')));
    println!("{:?}", Loud(0, 'a').clamp(Loud(1, 'b'), Loud(3, 'c')));
    println!("{:?}", largest(Loud(2, 'x'), Loud(2, 'y')));
    println!("{:?}", largest(Picky(3), Picky(5)));
    println!("{:?}", std::cmp::max(Picky(4), Picky(5)));
    println!("{:?}", std::cmp::max(Noisy(7), Noisy(7)));
    println!("{:?}", std::cmp::min(Noisy(7), Noisy(8)));
    println!("{:?}", Noisy(6).max(Noisy(9)));
    println!("{:?}", Noisy(6).min(Noisy(9)));
    println!("{:?}", Noisy(9).clamp(Noisy(1), Noisy(4)));
    println!(
        "{:?}",
        std::cmp::max_by_key(Noisy(2), Noisy(8), |noisy| Reverse(noisy.0))
    );
    println!(
        "{:?}",
        std::cmp::min_by_key(Loud(4, 'a'), Loud(4, 'b'), |loud| loud.0)
    );

    let values = [Loud(1, 'a'), Loud(2, 'b'), Loud(3, 'c')];
    println!("{}", values.starts_with(&[Loud(1, 'p')]));
    println!("{}", values.ends_with(&[Loud(3, 's')]));
    println!("{}", values.contains(&Loud(2, 'q')));
    println!(
        "{}",
        values[..] == [Loud(1, 'x'), Loud(2, 'y'), Loud(3, 'z')]
    );

    println!("{}", below(&Loud(1, 'a'), &Loud(2, 'b')));
    println!("{}", differ(&Loud(1, 'a'), &Loud(1, 'b')));
    println!(
        "{}",
        below(&(Loud(1, 'a'), Loud(2, 'b')), &(Loud(1, 'c'), Loud(3, 'd')))
    );
    println!(
        "{}",
        differ(&(Loud(1, 'a'), Loud(2, 'b')), &(Loud(1, 'c'), Loud(2, 'd')))
    );
    println!("{}", below(&Reverse(Loud(1, 'a')), &Reverse(Loud(2, 'b'))));
    println!(
        "{:?}",
        [Loud(1, 'a'), Loud(3, 'b'), Loud(2, 'c')]
            .into_iter()
            .map(Reverse)
            .max()
    );
    println!("{}", below(&Rc::new(Loud(1, 'a')), &Rc::new(Loud(2, 'b'))));
    println!(
        "{}",
        below(&RefCell::new(Loud(1, 'a')), &RefCell::new(Loud(2, 'b')))
    );
    println!("{}", below(&Cell::new(1), &Cell::new(2)));
    println!("{}", below(&Some(Loud(1, 'a')), &Some(Loud(2, 'b'))));

    // An `Rc` of what is `Eq` is equal to itself without being asked; of a float, it is asked.
    let nan = Rc::new(f64::NAN);
    println!("{}", nan == Rc::clone(&nan));
    let loud = Rc::new(Loud(1, 'a'));
    println!("{} {}", loud == Rc::clone(&loud), loud != Rc::clone(&loud));
    println!("{}", loud == Rc::new(Loud(1, 'b')));
    println!("{}", shared_equal(&loud, &Rc::clone(&loud)));
    println!("{}", shared_equal(&loud, &Rc::new(Loud(1, 'c'))));
    println!("{}", shared_equal(&nan, &Rc::clone(&nan)));
}

pub fn panic_case_clamp_bounds_reversed() {
    println!("{:?}", Noisy(2).clamp(Noisy(5), Noisy(3)));
}
