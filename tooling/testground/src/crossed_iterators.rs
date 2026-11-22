//! Covers: fixtures::iterator_crossings.
//! Iterators of closures handed to generic code that holds the closure as a function, which
//! clones, writes and steps them from the back, makes new ones by `Default`, calls the methods of
//! the crate's traits the caller's iterator implements, by an impl over the standard library's
//! iterator and by one over every iterator, traits that name the closure or the iterator inside
//! another type, bound what they name, and take or give the iterator inside another type, a
//! function, an object or a trait object of the crate's, and bounds it by every other trait of the
//! standard library's a standard iterator meets, `AsRef<[T]>` of each iterator that has one among
//! them.
//!
//! The traits naming the iterator inside another type or bounding what they name, the iterator
//! inside a function or an object, and the slices iterators view are in `nested`; the trait
//! objects naming the iterator and the bounds of what a trait names the call hands no witness of
//! are in `objects`, the objects whose methods bound it by a trait of the crate's at a type
//! holding the closure inside another in `gathered`, those whose giving impl and the impl
//! proving such a bound each hold the iterator as a form of its own in `composed`, and two calls
//! of different closures whose forms meet, one inside the other, in `interleaved`.

use std::any::{Any, TypeId};
use std::borrow::{Borrow, BorrowMut};
use std::fmt;

mod composed;
mod gathered;
mod interleaved;
mod nested;
mod objects;

use composed::composed_objects;
use gathered::gathered_objects;
use interleaved::interleaved_crossings;
use nested::{nested_bounds, sliced_iterators};
use objects::{crossed_objects, direct_objects, probed_objects, sliced_objects, unhanded_bounds};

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

trait Pairs<G> {
    fn paired(&self, with: G) -> (usize, G);
}

impl<F: Fn() -> i32> Pairs<F> for std::vec::IntoIter<F> {
    fn paired(&self, with: F) -> (usize, F) {
        (self.len(), with)
    }
}

fn paired_with<I: Iterator<Item = F> + Pairs<F>, F: Fn() -> i32>(items: I, extra: F) -> i32 {
    let (left, back) = items.paired(extra);
    let rest: i32 = items.map(|function| function()).sum();
    i32::try_from(left).unwrap_or(i32::MAX) * 1000 + back() + rest
}

trait Holder {
    type Held;
    fn first_held(&mut self) -> Option<Self::Held>;
    fn held_back(&self, held: Self::Held) -> Self::Held;
}

impl<F: Fn() -> i32> Holder for std::vec::IntoIter<F> {
    type Held = F;

    fn first_held(&mut self) -> Option<F> {
        self.next()
    }

    fn held_back(&self, held: F) -> F {
        held
    }
}

fn held_first<I: Iterator<Item = F> + Holder<Held = F>, F: Fn() -> i32>(
    mut items: I,
) -> (i32, i32, usize) {
    let first = items.first_held();
    let back = first.map_or(-1, |function| items.held_back(function)());
    let second = items.first_held().map_or(-1, |function| function());
    (back, second, items.count())
}

trait Split: Sized {
    fn split_off(self) -> (Self, u8);
    fn kept(self, keep: bool) -> Option<Self>;
    fn checked(self) -> Result<Self, usize>;
    fn many(self) -> Vec<Self>;
}

impl<F: Fn() -> i32> Split for std::vec::IntoIter<F> {
    fn split_off(mut self) -> (Self, u8) {
        let taken = u8::from(self.next().is_some());
        (self, taken)
    }

    fn kept(self, keep: bool) -> Option<Self> {
        keep.then_some(self)
    }

    fn checked(self) -> Result<Self, usize> {
        if self.len() > 1 {
            Ok(self)
        } else {
            Err(self.len())
        }
    }

    fn many(self) -> Vec<Self> {
        vec![self]
    }
}

fn splits<I: Iterator<Item = F> + Split, F: Fn() -> i32>(items: I) -> (u8, bool, i32, usize) {
    let (rest, taken) = items.split_off();
    let kept = rest.kept(true).and_then(|rest| rest.checked().ok());
    let found = kept.is_some();
    let total = kept.map_or(0, |rest| {
        rest.many()
            .into_iter()
            .map(|each| each.map(|function| function()).sum::<i32>())
            .sum()
    });
    (taken, found, total, Vec::<I>::new().len())
}

fn sliced<I: Iterator<Item = F> + AsRef<[F]>, F: Fn() -> i32>(mut items: I) -> (i32, i32, usize) {
    let first = items.next().map_or(0, |function| function());
    let rest: i32 = items.as_ref().iter().map(|function| function()).sum();
    (first, rest, items.as_ref().len())
}

fn marked<I, F>(items: I) -> i32
where
    I: Iterator<Item = F>
        + std::iter::FusedIterator
        + std::iter::TrustedLen
        + Send
        + Sync
        + Unpin
        + std::panic::UnwindSafe
        + std::panic::RefUnwindSafe
        + std::marker::Freeze,
    F: Fn() -> i32,
{
    items.map(|function| function()).sum()
}

#[expect(
    clippy::useless_conversion,
    reason = "the case converts the iterator into itself through the bounds generic code takes it by"
)]
fn converted<I, F>(items: I) -> (i32, i32, usize)
where
    I: Iterator<Item = F>
        + From<I>
        + TryFrom<I>
        + TryInto<I>
        + Borrow<I>
        + BorrowMut<I>
        + IntoIterator<Item = F>,
    F: Fn() -> i32,
{
    let mut made = I::from(items);
    let first = <I as BorrowMut<I>>::borrow_mut(&mut made)
        .next()
        .map_or(0, |function| function());
    let left = <I as Borrow<I>>::borrow(&made).size_hint().0;
    let Ok(tried) = <I as TryFrom<I>>::try_from(made) else {
        return (first, -1, left);
    };
    let Ok(again) = <I as TryInto<I>>::try_into(tried) else {
        return (first, -2, left);
    };
    let rest = again.into_iter().map(|function| function()).sum();
    (first, rest, left)
}

fn owned<I: Iterator<Item = F> + ToOwned<Owned = I>, F: Fn() -> i32>(items: &I) -> i32 {
    items.to_owned().map(|function| function()).sum()
}

fn identity_of<I: Iterator<Item = F> + Any, F: Fn() -> i32>(items: &I) -> TypeId {
    items.type_id()
}

fn type_of<T: 'static>(_value: &T) -> TypeId {
    TypeId::of::<T>()
}

fn bounded_members() {
    let base = 70;
    println!(
        "{}",
        paired_with(
            vec![offset(base, 1), offset(base, 2)].into_iter(),
            offset(base, 3)
        )
    );
    println!(
        "{:?}",
        held_first(vec![offset(base, 4), offset(base, 5), offset(base, 6)].into_iter())
    );
    println!(
        "{:?}",
        splits(vec![offset(base, 7), offset(base, 8), offset(base, 9)].into_iter())
    );
}

fn standard_bounds() {
    let base = 80;
    println!(
        "{:?}",
        sliced(vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter())
    );
    println!(
        "{}",
        marked(vec![offset(base, 4), offset(base, 5)].into_iter())
    );
    println!(
        "{:?}",
        converted(vec![offset(base, 6), offset(base, 7)].into_iter())
    );
    let items = vec![offset(base, 8), offset(base, 9)].into_iter();
    println!(
        "{} {} {}",
        owned(&items),
        identity_of(&items) == type_of(&items),
        items.count()
    );
}

pub fn main() {
    bounded_views();
    made_views();
    bounded_members();
    standard_bounds();
    nested_bounds();
    sliced_iterators();
    crossed_objects();
    direct_objects();
    probed_objects();
    sliced_objects();
    unhanded_bounds();
    gathered_objects();
    composed_objects();
    interleaved_crossings();
    println!("end");
}
