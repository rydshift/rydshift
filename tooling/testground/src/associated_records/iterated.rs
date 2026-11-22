//! Values of an associated type generic over a parameter of its own used in generic code through
//! bounds by the iterator traits: stepped from either end, measured, reversed, mapped and
//! collected, counted, and searched by the impl's own methods where it writes them, and by Rust's
//! where it does not; made of the items of an iterator, extended, iterated, summed and multiplied,
//! of an impl of the crate's types and of one of the standard library's.

use std::fmt::Debug;
use std::iter::{Product, Sum};

trait Source {
    type Steps<V>: DoubleEndedIterator<Item = V> + ExactSizeIterator
    where
        V: Copy + Ord;

    type Bag<V>: IntoIterator<Item = V> + Extend<V> + FromIterator<V> + Default + Debug
    where
        V: Copy + Debug;

    type Total<V>: Sum<V> + Product<V> + Debug
    where
        V: Copy + Debug;

    fn steps<V: Copy + Ord>(&self, values: Vec<V>) -> Self::Steps<V>;
}

/// An iterator of the crate's, which writes its own `nth`, `count`, `last` and `max`.
struct Countdown<V> {
    values: Vec<V>,
    front: usize,
    back: usize,
}

impl<V: Copy> Iterator for Countdown<V> {
    type Item = V;

    fn next(&mut self) -> Option<V> {
        if self.front >= self.back {
            return None;
        }
        let value = self.values.get(self.front).copied();
        self.front = self.front.wrapping_add(1);
        value
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.back.saturating_sub(self.front);
        (left, Some(left))
    }

    fn nth(&mut self, index: usize) -> Option<V> {
        println!("own nth {index}");
        self.front = self.front.saturating_add(index).min(self.back);
        self.next()
    }

    fn count(self) -> usize {
        println!("own count");
        self.back.saturating_sub(self.front)
    }

    fn last(mut self) -> Option<V> {
        println!("own last");
        self.next_back()
    }

    fn max(self) -> Option<V>
    where
        V: Ord,
    {
        println!("own max");
        self.values
            .get(self.front..self.back)?
            .iter()
            .copied()
            .max()
    }
}

impl<V: Copy> DoubleEndedIterator for Countdown<V> {
    fn next_back(&mut self) -> Option<V> {
        if self.front >= self.back {
            return None;
        }
        self.back = self.back.wrapping_sub(1);
        self.values.get(self.back).copied()
    }
}

impl<V: Copy> ExactSizeIterator for Countdown<V> {}

#[derive(Debug)]
struct Bag<V>(Vec<V>);

impl<V> Default for Bag<V> {
    fn default() -> Self {
        Bag(Vec::new())
    }
}

impl<V> IntoIterator for Bag<V> {
    type Item = V;
    type IntoIter = std::vec::IntoIter<V>;

    fn into_iter(self) -> std::vec::IntoIter<V> {
        self.0.into_iter()
    }
}

impl<V> Extend<V> for Bag<V> {
    fn extend<I: IntoIterator<Item = V>>(&mut self, items: I) {
        for item in items {
            self.0.insert(0, item);
        }
    }
}

impl<V> FromIterator<V> for Bag<V> {
    fn from_iter<I: IntoIterator<Item = V>>(items: I) -> Self {
        let mut bag = Bag(Vec::new());
        bag.extend(items);
        bag
    }
}

/// How many items it was made of, and the last of them.
#[derive(Debug)]
struct Tally<V>(usize, Option<V>);

impl<V> Sum<V> for Tally<V> {
    fn sum<I: Iterator<Item = V>>(items: I) -> Self {
        items.fold(Tally(0, None), |tally, item| {
            Tally(tally.0.wrapping_add(1), Some(item))
        })
    }
}

impl<V> Product<V> for Tally<V> {
    fn product<I: Iterator<Item = V>>(mut items: I) -> Self {
        let first = items.next();
        Tally(items.count(), first)
    }
}

/// An impl of the crate's types.
struct Owned;

impl Source for Owned {
    type Steps<V>
        = Countdown<V>
    where
        V: Copy + Ord;

    type Bag<V>
        = Bag<V>
    where
        V: Copy + Debug;

    type Total<V>
        = Tally<V>
    where
        V: Copy + Debug;

    fn steps<V: Copy + Ord>(&self, values: Vec<V>) -> Countdown<V> {
        Countdown {
            back: values.len(),
            values,
            front: 0,
        }
    }
}

/// An impl of the standard library's types.
struct Library;

impl Source for Library {
    type Steps<V>
        = std::vec::IntoIter<V>
    where
        V: Copy + Ord;

    type Bag<V>
        = Vec<V>
    where
        V: Copy + Debug;

    type Total<V>
        = Tally<V>
    where
        V: Copy + Debug;

    fn steps<V: Copy + Ord>(&self, values: Vec<V>) -> std::vec::IntoIter<V> {
        values.into_iter()
    }
}

fn walked<S: Source>(source: &S) -> String {
    let mut steps = source.steps(vec![3_u8, 1, 4, 1, 5, 9, 2]);
    let first = steps.next();
    let back = steps.next_back();
    let length = steps.len();
    let skipped = steps.nth(1);
    let rest: Vec<u8> = steps.rev().map(|value| value.wrapping_mul(2)).collect();
    let counted = source.steps(vec!['a', 'b', 'c']).count();
    let last = source.steps(vec![1_i32, 2, 3]).last();
    let largest = source.steps(vec![2_u16, 9, 4]).max();
    let found = source
        .steps(vec![5_u8, 6, 7])
        .rposition(|value| value % 2 == 1);
    format!(
        "{first:?} {back:?} {length} {skipped:?} {rest:?} {counted} {last:?} {largest:?} {found:?}"
    )
}

fn gathered<S: Source>(source: &S) -> String {
    let mut bag: S::Bag<u16> = source.steps(vec![7_u16, 8]).collect();
    bag.extend(source.steps(vec![9_u16, 10]));
    let shown = format!("{bag:?}");
    let mut items = Vec::new();
    for item in bag {
        items.push(item);
    }
    let total: S::Total<u8> = source.steps(vec![2_u8, 3, 4]).sum();
    let product: S::Total<u8> = source.steps(vec![2_u8, 3, 4]).product();
    format!(
        "{shown} {items:?} {total:?} {product:?} {:?}",
        S::Bag::<u8>::default()
    )
}

pub(super) fn iterated_bounds() {
    println!("{}", walked(&Owned));
    println!("{}", walked(&Library));
    println!("{}", gathered(&Owned));
    println!("{}", gathered(&Library));
}
