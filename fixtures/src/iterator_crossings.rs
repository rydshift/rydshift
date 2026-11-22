//! Iterators of closures handed to generic code that bound them as iterators of what it takes
//! as a function, beside `Clone`, `Debug`, `DoubleEndedIterator` and `ExactSizeIterator`, by
//! `Default`, which makes a new one there as the caller's impl does, and by traits of the
//! crate's the caller's iterator implements, whose methods take the iterator shared, lent
//! mutably and by value and give a new one, by an impl for the standard library's iterator that
//! takes the closure as a function and by one for every iterator of closures.

use std::fmt;

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone + 'static {
    move || base + by
}

struct Named<F>(&'static str, F);

impl<F> fmt::Debug for Named<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

fn cloned_steps<I: Iterator<Item = F> + Clone, F: Fn() -> i32>(mut items: I) -> (i32, i32) {
    let first = items.next().map_or(0, |function| function());
    let copy = items.clone();
    let rest: i32 = items.map(|function| function()).sum();
    (first + rest, copy.map(|function| function()).sum())
}

fn back_steps<I: DoubleEndedIterator<Item = F> + ExactSizeIterator, F: Fn() -> i32>(
    mut items: I,
) -> (usize, Option<i32>, Option<i32>, usize) {
    let length = items.len();
    let last = items.next_back().map(|function| function());
    let first = items.next().map(|function| function());
    (length, last, first, items.len())
}

fn shown<I: Iterator<Item = Named<F>> + fmt::Debug, F: Fn() -> i32>(items: I) -> String {
    let text = format!("{items:?}");
    let total: i32 = items.map(|named| (named.1)()).sum();
    format!("{text} {total}")
}

fn bounded_views() {
    let base = 90;
    println!(
        "{:?}",
        cloned_steps(vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter())
    );
    println!(
        "{:?}",
        back_steps(vec![offset(base, 4), offset(base, 5), offset(base, 6)].into_iter())
    );
    println!(
        "{}",
        shown(
            vec![
                Named("seven", offset(base, 7)),
                Named("eight", offset(base, 8))
            ]
            .into_iter()
        )
    );
}

fn defaulted<I: Iterator<Item = F> + Default, F: Fn() -> i32>(items: I) -> (i32, usize) {
    let made = I::default();
    (items.map(|function| function()).sum(), made.count())
}

fn made_like<I: Iterator<Item = F> + Default, F: Fn() -> i32>(_like: &I) -> I {
    I::default()
}

trait Tally {
    fn tally(&self) -> usize;
    fn first_value(&mut self) -> i32;
    fn rebuilt(self, skipped: usize) -> Self;
    fn emptied() -> Self;
}

impl<F: Fn() -> i32> Tally for std::vec::IntoIter<F> {
    fn tally(&self) -> usize {
        self.len()
    }

    fn first_value(&mut self) -> i32 {
        self.next().map_or(-1, |function| function())
    }

    fn rebuilt(mut self, skipped: usize) -> Self {
        for _ in 0..skipped {
            self.next();
        }
        self
    }

    fn emptied() -> Self {
        Vec::new().into_iter()
    }
}

fn tallied<I: Iterator<Item = F> + Tally, F: Fn() -> i32>(
    mut items: I,
) -> (usize, i32, usize, i32, usize) {
    let tally = items.tally();
    let first = items.first_value();
    let rest = items.rebuilt(1);
    let left = rest.tally();
    let total = rest.map(|function| function()).sum();
    (tally, first, left, total, I::emptied().tally())
}

trait Counted: Iterator {
    fn counted(self) -> usize;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Counted for I {
    fn counted(self) -> usize {
        self.map(|function| function())
            .filter(|value| value % 2 == 0)
            .count()
    }
}

fn counted_of<I: Iterator<Item = F> + Counted, F: Fn() -> i32>(items: I) -> usize {
    items.counted()
}

fn made_views() {
    let base = 50;
    let items = vec![offset(base, 1), offset(base, 2)].into_iter();
    let made = made_like(&items);
    println!("{:?} {}", defaulted(items), made.count());
    println!(
        "{:?}",
        tallied(vec![offset(base, 3), offset(base, 4), offset(base, 5)].into_iter())
    );
    println!(
        "{}",
        counted_of(vec![offset(base, 6), offset(base, 7), offset(base, 8)].into_iter())
    );
}

pub fn main() {
    bounded_views();
    made_views();
    println!("end");
}
