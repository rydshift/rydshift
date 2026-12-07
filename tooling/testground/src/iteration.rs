//! Covers: fixtures::iterator_opaque_adapter, fixtures::default_iterators,
//! fixtures::fused_iterator_bound, fixtures::fused_iterator_impl_bound,
//! fixtures::trusted_len_bound, fixtures::loop_option_result, fixtures::from_iterator_kinds,
//! fixtures::iterator_protocol, fixtures::iterator_try_fold, fixtures::counted_iterator_objects,
//! fixtures::zip_debug, fixtures::into_iter_refs.
//! The iterator protocol: an iterator of the crate's looped over, borrowed, adapted and consumed
//! through its own `next` and its own `try_fold`; one hidden by `impl Iterator`; marker bounds
//! that carry no record, a `where` clause that bounds a standard iterator by one, and iterators
//! whose items only a parameter's bound says; `Result` and `&mut Option` iterated; standard
//! `FromIterator`s chosen through a bound; iterator trait objects shared in an `Rc` or a cell;
//! `Zip`'s `Debug`.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeSet, BinaryHeap, btree_set};
use std::fmt::Debug;
use std::iter::{FusedIterator, TrustedLen, Zip};
use std::marker::{Freeze, Tuple};
use std::rc::Rc;

#[derive(Debug)]
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

/// Short-circuiting defaults dispatch through this impl's own `try_fold`.
struct Folding(u32);

impl Iterator for Folding {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        println!("next {}", self.0);
        let value = self.0;
        self.0 = self.0.checked_sub(1)?;
        Some(value)
    }

    fn try_fold<Accumulated, Folder, Result>(
        &mut self,
        initial: Accumulated,
        _folder: Folder,
    ) -> Result
    where
        Folder: FnMut(Accumulated, Self::Item) -> Result,
        Result: std::ops::Try<Output = Accumulated>,
    {
        println!("own try_fold {}", self.0);
        Result::from_output(initial)
    }
}

fn hidden() -> impl Iterator<Item = i32> {
    [10, 20, 30].into_iter()
}

fn fused_total<I: Iterator<Item = u8> + FusedIterator>(iterator: I) -> u32 {
    iterator.map(u32::from).sum()
}

/// A set's iterator, fused where the standard library's is, a bound that also makes that iterator
/// an `Iterator` by itself.
struct Members<'a, T> {
    inner: btree_set::Iter<'a, T>,
}

impl<'a, T> Iterator for Members<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.inner.next()
    }
}

impl<'a, T: 'a> FusedIterator for Members<'a, T> where btree_set::Iter<'a, T>: FusedIterator {}

/// A standard adapter whose impl of `Iterator` has bounds of its own, as `btree_set::Difference`'s
/// `T: Ord`, bounded the same way: what it yields is still the impl's.
struct Missing<'a, T: 'a> {
    inner: btree_set::Difference<'a, T>,
}

impl<'a, T: Ord> Iterator for Missing<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.inner.next()
    }
}

impl<'a, T> FusedIterator for Missing<'a, T>
where
    T: Ord,
    btree_set::Difference<'a, T>: FusedIterator,
{
}

/// Adapts the iterator an `impl IntoIterator` gives, which only its bound says yields `S`.
fn names<S: Into<String>>(names: impl IntoIterator<Item = S>) -> Vec<String> {
    names.into_iter().map(Into::into).collect()
}

/// Adapts an iterator over elements of a parameter's type.
fn firsts<T: Ord>(items: &[T]) -> Vec<bool> {
    let mut seen = BTreeSet::new();
    items.iter().map(|item| seen.insert(item)).collect()
}

fn drained<I: FusedIterator<Item = u32>>(mut iterator: I) -> (Vec<u32>, Option<u32>) {
    let seen: Vec<u32> = iterator.by_ref().collect();
    (seen, iterator.next())
}

fn trusted_count<Items: Iterator + TrustedLen>(items: Items) -> usize {
    items.count()
}

fn frozen<Value: Freeze + Copy>(value: Value) -> (Value, Value) {
    (value, value)
}

fn tuple_bound<Value: Tuple>(_value: Value) -> &'static str {
    "tuple"
}

fn gathered<Item, Collection: FromIterator<Item>>(values: Vec<Item>) -> Collection {
    values.into_iter().collect()
}

fn zipped<Left: Iterator + Debug, Right: Iterator + Debug>(zipped: &Zip<Left, Right>) -> String {
    format!("{zipped:?}")
}

fn total(values: &Vec<i32>) -> i32 {
    let mut iterator = IntoIterator::into_iter(values);
    let first = iterator.next().copied().unwrap_or(0);
    first + iterator.sum::<i32>()
}

fn bump(values: &mut Vec<i32>) {
    for value in IntoIterator::into_iter(values) {
        *value += 1;
    }
}

fn protocol() {
    for left in Countdown(3) {
        println!("left {left}");
    }
    let mut manual = Countdown(5);
    for value in &mut manual {
        if value == 3 {
            break;
        }
    }
    println!("still there {:?}", manual.next());
    let doubled: Vec<u32> = Countdown(4).map(|value| value * 2).collect();
    println!("{doubled:?} total {}", Countdown(5).sum::<u32>());
    let mut any = Folding(3);
    println!("any {} left {:?}", any.any(|value| value == 2), any.next());
    let mut found = Folding(4);
    println!(
        "find {:?} left {:?}",
        found.find(|value| *value == 2),
        found.next()
    );
    for (index, value) in hidden().enumerate() {
        println!("{index} {value}");
    }
    let mut values = vec![1, 2, 3];
    bump(&mut values);
    println!("{} {values:?}", total(&values));
}

fn defaults_and_bounds() {
    let slice: &mut [i32] = Default::default();
    let text: &mut str = Default::default();
    let mut iter: std::slice::Iter<'static, i32> = Default::default();
    let mut iter_mut: std::slice::IterMut<'static, i32> = Default::default();
    let mut into_iter: std::vec::IntoIter<i32> = Default::default();
    let mut empty: std::iter::Empty<i32> = Default::default();
    println!(
        "defaults {} {} {:?} {:?} {:?} {:?}",
        slice.len(),
        text.len(),
        iter.next(),
        iter_mut.next(),
        into_iter.next(),
        empty.next()
    );
    println!(
        "fused {} {}",
        fused_total([1_u8, 2, 3].into_iter()),
        fused_total([].into_iter())
    );
    let set = BTreeSet::from([3_u32, 1, 2]);
    println!(
        "fused members {:?}",
        drained(Members { inner: set.iter() }.copied())
    );
    let others = BTreeSet::from([2_u32]);
    println!(
        "fused missing {:?}",
        drained(
            Missing {
                inner: set.difference(&others)
            }
            .copied()
        )
    );
    println!(
        "bound items {:?} {:?}",
        names(["a", "b"]),
        firsts(&[2, 1, 2])
    );
    println!(
        "markers {} {} {:?} {} {}",
        trusted_count(2_u8..7),
        trusted_count(std::iter::empty::<u16>()),
        frozen(7_u8),
        tuple_bound(()),
        tuple_bound((1_u8, true))
    );
}

#[expect(
    for_loops_over_fallibles,
    reason = "iteration over `Result` and `&mut Option`"
)]
fn fallible_loops() {
    for value in Ok::<i32, &str>(3) {
        println!("result {value}");
    }
    for value in Err::<i32, &str>("no value") {
        println!("unreached {value}");
    }
    let mut optional = Some(4);
    for value in &mut optional {
        *value += 1;
    }
    println!("after {optional:?}");
}

fn collected() {
    let text: Box<str> = gathered(vec!["ab", "cd"]);
    let heap: BinaryHeap<i32> = gathered(vec![3, 1, 2]);
    let pair: (Vec<i32>, Vec<i32>) = gathered(vec![(1, 2), (3, 4)]);
    let cow: Cow<'static, [i32]> = gathered(vec![5, 6]);
    let string: String = gathered(vec![Box::<str>::from("hi"), Box::<str>::from("!")]);
    let boxed: Box<[i32]> = gathered(vec![7, 8]);
    println!(
        "{text} {:?} {pair:?} {cow:?} {string} {boxed:?}",
        heap.into_sorted_vec()
    );
    let left = [1u8, 2];
    let right = [3u8, 4];
    println!("{}", zipped(&left.iter().zip(right.iter())));
    println!("{}", zipped(&Countdown(2).zip(Countdown(3))));
}

fn objects() {
    let range: Rc<dyn Iterator<Item = u32>> = Rc::new(0_u32..3);
    let range_copy = Rc::clone(&range);
    println!("range {} {:?}", Rc::strong_count(&range), range.size_hint());
    drop(range_copy);
    let custom: Rc<dyn Iterator<Item = u32>> = Rc::new(Countdown(2));
    println!(
        "range left {} custom {:?}",
        Rc::strong_count(&range),
        custom.size_hint()
    );
    let concrete = Rc::new(RefCell::new(Countdown(3)));
    let cell: Rc<RefCell<dyn Iterator<Item = u32>>> = concrete.clone();
    println!(
        "cell {} {:?} {:?}",
        Rc::strong_count(&cell),
        cell.borrow_mut().next(),
        concrete.borrow_mut().next()
    );
    let boxed: Box<RefCell<dyn Iterator<Item = u32>>> = Box::new(RefCell::new(Countdown(2)));
    println!(
        "boxed {:?} {:?}",
        boxed.borrow_mut().next(),
        boxed.borrow_mut().next()
    );
    let ended: Box<RefCell<dyn DoubleEndedIterator<Item = u32>>> = Box::new(RefCell::new(0_u32..4));
    println!(
        "ended {:?} {:?}",
        ended.borrow_mut().next_back(),
        ended.borrow_mut().next()
    );
    let exact: Box<RefCell<dyn ExactSizeIterator<Item = u32>>> = Box::new(RefCell::new(2_u32..7));
    println!("exact {}", exact.borrow().len());
}

pub fn main() {
    protocol();
    defaults_and_bounds();
    fallible_loops();
    collected();
    objects();
    from_the_back();
}

/// Steps from both ends, writing its own `rfold` and `try_rfold`, which what folds it from the
/// back dispatches through.
struct Ends {
    front: u32,
    back: u32,
}

impl Iterator for Ends {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.front < self.back).then(|| {
            self.front = self.front.saturating_add(1);
            self.front
        })
    }
}

impl DoubleEndedIterator for Ends {
    fn next_back(&mut self) -> Option<u32> {
        (self.front < self.back).then(|| {
            let back = self.back;
            self.back = self.back.saturating_sub(1);
            back
        })
    }

    fn rfold<B, F>(mut self, init: B, mut f: F) -> B
    where
        F: FnMut(B, u32) -> B,
    {
        println!("own rfold");
        let mut accumulated = init;
        while let Some(value) = self.next_back() {
            accumulated = f(accumulated, value);
        }
        accumulated
    }

    fn try_rfold<B, F, R>(&mut self, init: B, _f: F) -> R
    where
        F: FnMut(B, u32) -> R,
        R: std::ops::Try<Output = B>,
    {
        println!("own try_rfold {}", self.back);
        R::from_output(init)
    }
}

fn from_the_back() {
    println!(
        "{}",
        Ends { front: 0, back: 4 }.rfold(0, |total, value| total * 10 + value)
    );
    println!("{:?}", Ends { front: 0, back: 4 }.rev().collect::<Vec<_>>());
    let mut ends = Ends { front: 0, back: 5 };
    println!(
        "{:?} {:?}",
        ends.rfind(|value| *value == 3),
        ends.next_back()
    );
    println!(
        "{}",
        Ends { front: 0, back: 3 }
            .rev()
            .fold(String::new(), |text, value| text + &value.to_string())
    );
}
