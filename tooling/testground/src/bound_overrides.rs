//! Covers: fixtures::iterator_bound_overrides.
//! A provided method of `Iterator` an impl writes its own of, called through a bound: Rust calls
//! the impl's own wherever the call is made, one that takes what the call hands among them, and
//! the impl's own of a method another method's default reaches, through that default.

use std::cmp::Ordering;
use std::num::NonZero;
use std::ops::{ControlFlow, FromResidual, Residual, Try};

/// Counts down from its start, writing its own of the methods that take what the call hands.
pub struct Countdown(pub u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let left = self.0.checked_sub(1)?;
        self.0 = left;
        Some(left)
    }

    fn max(self) -> Option<u32> {
        println!("own max {}", self.0);
        Some(self.0)
    }

    fn min(self) -> Option<u32> {
        println!("own min");
        Some(0)
    }

    fn sum<S: std::iter::Sum<u32>>(self) -> S {
        println!("own sum");
        S::sum(std::iter::once(self.0))
    }

    fn product<P: std::iter::Product<u32>>(self) -> P {
        println!("own product");
        P::product(std::iter::once(2))
    }

    fn cmp<I>(self, other: I) -> Ordering
    where
        I: IntoIterator<Item = u32>,
    {
        println!("own cmp {}", other.into_iter().count());
        Ordering::Less
    }

    fn partial_cmp<I>(self, other: I) -> Option<Ordering>
    where
        I: IntoIterator,
        u32: PartialOrd<I::Item>,
    {
        let first = other.into_iter().next();
        println!("own partial_cmp {}", first.is_some());
        first.and_then(|first| self.0.partial_cmp(&first))
    }

    fn eq<I>(self, other: I) -> bool
    where
        I: IntoIterator,
        u32: PartialEq<I::Item>,
    {
        println!("own eq");
        other
            .into_iter()
            .next()
            .is_some_and(|first| self.0 == first)
    }

    fn max_by_key<B: Ord, F: FnMut(&u32) -> B>(self, mut f: F) -> Option<u32> {
        println!("own max_by_key");
        let _key = f(&self.0);
        Some(self.0)
    }

    fn is_sorted(self) -> bool {
        println!("own is_sorted");
        false
    }

    fn collect<B: FromIterator<u32>>(self) -> B {
        println!("own collect");
        B::from_iter(std::iter::once(9))
    }

    fn try_for_each<F, R>(&mut self, mut f: F) -> R
    where
        F: FnMut(u32) -> R,
        R: std::ops::Try<Output = ()>,
    {
        println!("own try_for_each {}", self.0);
        f(self.0)
    }

    fn partition<B, F>(self, mut f: F) -> (B, B)
    where
        B: Default + Extend<u32>,
        F: FnMut(&u32) -> bool,
    {
        println!("own partition {}", f(&self.0));
        (B::default(), B::default())
    }
}

/// Writes only the methods other methods' defaults reach: `nth` reaches its `advance_by`, `ne`
/// its `eq_by` through `eq`, `lt` and its kin its `partial_cmp_by` through `partial_cmp`, `cmp`
/// its `cmp_by`, and `is_sorted` its `is_sorted_by`.
pub struct Reached(pub u32);

impl Iterator for Reached {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let left = self.0.checked_sub(1)?;
        self.0 = left;
        Some(left)
    }

    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        println!("own advance_by {n}");
        self.0 = self.0.saturating_sub(u32::try_from(n).unwrap_or(u32::MAX));
        Ok(())
    }

    fn eq_by<I, F>(self, other: I, mut eq: F) -> bool
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> bool,
    {
        println!("own eq_by");
        other
            .into_iter()
            .next()
            .is_some_and(|first| eq(self.0, first))
    }

    fn partial_cmp_by<I, F>(self, other: I, mut partial_cmp: F) -> Option<Ordering>
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> Option<Ordering>,
    {
        println!("own partial_cmp_by");
        other
            .into_iter()
            .next()
            .and_then(|first| partial_cmp(self.0, first))
    }

    fn cmp_by<I, F>(self, other: I, mut cmp: F) -> Ordering
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> Ordering,
    {
        println!("own cmp_by");
        other
            .into_iter()
            .next()
            .map_or(Ordering::Greater, |first| cmp(self.0, first))
    }

    fn is_sorted_by<F>(self, mut compare: F) -> bool
    where
        F: FnMut(&u32, &u32) -> bool,
    {
        println!("own is_sorted_by {}", compare(&1, &2));
        true
    }
}

/// Writes its own `map`, from which no impl can give back a `Map`, which only the standard
/// library builds: `max_by_key` through a bound runs it and goes no further.
pub struct Mapped(pub u32);

impl Iterator for Mapped {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let left = self.0.checked_sub(1)?;
        self.0 = left;
        Some(left)
    }

    fn map<B, F: FnMut(u32) -> B>(self, mut f: F) -> std::iter::Map<Self, F> {
        let _mapped = f(self.0);
        panic!("own map {}", self.0)
    }

    fn chain<U>(self, other: U) -> std::iter::Chain<Self, U::IntoIter>
    where
        U: IntoIterator<Item = u32>,
    {
        drop(other);
        panic!("own chain {}", self.0)
    }
}

/// Writes its own `try_fold`, `try_find` and `try_reduce`, which take `?` of what their closure
/// gives and make their result of what goes on.
pub struct Stepped(pub u32);

impl Iterator for Stepped {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let left = self.0.checked_sub(1)?;
        self.0 = left;
        Some(left)
    }

    #[expect(
        clippy::while_let_on_iterator,
        reason = "the fixture steps itself by its own `next`"
    )]
    fn try_fold<B, F, R>(&mut self, init: B, mut f: F) -> R
    where
        F: FnMut(B, u32) -> R,
        R: Try<Output = B>,
    {
        println!("own try_fold");
        let mut accumulated = init;
        while let Some(item) = self.next() {
            accumulated = f(accumulated, item)?;
        }
        R::from_output(accumulated)
    }

    #[expect(
        clippy::while_let_on_iterator,
        reason = "the fixture steps itself by its own `next`"
    )]
    fn try_find<R>(
        &mut self,
        mut f: impl FnMut(&u32) -> R,
    ) -> <<R as Try>::Residual as Residual<Option<u32>>>::TryType
    where
        R: Try<Output = bool, Residual: Residual<Option<u32>>>,
    {
        println!("own try_find");
        while let Some(item) = self.next() {
            if f(&item)? {
                return Try::from_output(Some(item));
            }
        }
        Try::from_output(None)
    }

    #[expect(
        clippy::while_let_on_iterator,
        reason = "the fixture steps itself by its own `next`"
    )]
    fn try_reduce<R>(
        &mut self,
        mut f: impl FnMut(u32, u32) -> R,
    ) -> <<R as Try>::Residual as Residual<Option<u32>>>::TryType
    where
        R: Try<Output = u32, Residual: Residual<Option<u32>>>,
    {
        println!("own try_reduce");
        let Some(mut accumulated) = self.next() else {
            return Try::from_output(None);
        };
        while let Some(item) = self.next() {
            accumulated = f(accumulated, item)?;
        }
        Try::from_output(Some(accumulated))
    }
}

/// Yields optional values and writes its own `try_collect`, whose result its item's family gives.
pub struct Maybes(pub u32);

impl Iterator for Maybes {
    type Item = Option<u32>;

    fn next(&mut self) -> Option<Option<u32>> {
        let left = self.0.checked_sub(1)?;
        self.0 = left;
        Some((left != 1).then_some(left))
    }

    fn try_collect<B>(&mut self) -> <<Self::Item as Try>::Residual as Residual<B>>::TryType
    where
        Self::Item: Try<Residual: Residual<B>>,
        B: FromIterator<<Self::Item as Try>::Output>,
    {
        println!("own try_collect {}", self.0);
        let mut stopped = false;
        let made: B = self
            .by_ref()
            .map_while(|item| {
                stopped |= item.is_none();
                item
            })
            .collect();
        if stopped {
            FromResidual::from_residual(None::<std::convert::Infallible>)
        } else {
            Try::from_output(made)
        }
    }
}

fn gathered<I: Iterator<Item = Option<u32>>>(mut items: I) -> Option<Vec<u32>> {
    items.try_collect()
}

fn folded<I: Iterator<Item = u32>>(mut items: I) -> Option<u32> {
    items.try_fold(0_u32, |sum, value| sum.checked_add(value))
}

/// A value doubled through what it is a `Try` of: `?` takes it apart, and `from_output` makes it
/// again.
fn doubled<R: Try<Output = u32>>(value: R) -> R {
    let output = value?;
    R::from_output(output * 2)
}

/// A `Try` of the program's own, whose residual is its own too.
#[derive(Debug)]
pub enum Outcome {
    Done(u32),
    Failed(&'static str),
}

pub struct Failure(&'static str);

impl Residual<u32> for Failure {
    type TryType = Outcome;
}

impl FromResidual<Failure> for Outcome {
    fn from_residual(residual: Failure) -> Self {
        Outcome::Failed(residual.0)
    }
}

impl Try for Outcome {
    type Output = u32;
    type Residual = Failure;

    fn from_output(output: u32) -> Self {
        Outcome::Done(output)
    }

    fn branch(self) -> ControlFlow<Failure, u32> {
        match self {
            Outcome::Done(value) => ControlFlow::Continue(value),
            Outcome::Failed(reason) => ControlFlow::Break(Failure(reason)),
        }
    }
}

fn outcomes(first: Outcome) -> Outcome {
    let taken = first?;
    let twice = doubled(Outcome::Done(taken))?;
    Outcome::Done(taken + twice)
}

/// A trait of the program's whose method bounds `Self::Item`, which an impl at a known item need
/// not, and whose bound names `Iterator`'s `Item` through it.
pub trait Largest: Iterator {
    fn largest(self) -> Option<Self::Item>
    where
        Self::Item: Ord;
}

impl Largest for Countdown {
    fn largest(self) -> Option<u32> {
        println!("own largest {}", self.0);
        Some(self.0)
    }
}

fn largest_of<L: Largest<Item = u32>>(items: L) -> Option<u32> {
    items.largest()
}

/// Each method that takes what the call hands, through a bound.
fn through<I: Iterator<Item = u32>>(make: impl Fn() -> I) {
    println!("max {:?} min {:?}", make().max(), make().min());
    println!("sum {}", make().sum::<u32>());
    println!("product {}", make().product::<u32>());
    println!("cmp {:?}", make().cmp(vec![1_u32, 2]));
    println!("partial_cmp {:?}", make().partial_cmp(vec![1_u32]));
    println!("eq {}", make().eq(vec![3_u32]));
    println!("max_by_key {:?}", make().max_by_key(|value| *value));
    println!("is_sorted {}", make().is_sorted());
    println!("collect {:?}", make().collect::<Vec<u32>>());
    let (kept, left): (Vec<u32>, Vec<u32>) = make().partition(|value| *value > 1);
    println!("partition {kept:?} {left:?}");
    println!(
        "try_for_each {:?}",
        make().try_for_each(|value| (value > 1).then_some(()))
    );
    let flowed = make().try_for_each(|value| {
        if value > 1 {
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(value)
        }
    });
    println!("try_for_each {flowed:?}");
}

/// `try_find`, `try_reduce` and `try_collect`, each into the residuals it takes: `try_collect`
/// leaves the iterator where it stopped.
fn short_circuits<I: Iterator<Item = u32>>(make: impl Fn() -> I) {
    println!(
        "try_find {:?}",
        make().try_find(|value| (*value < 9).then_some(*value == 2))
    );
    let found: Result<Option<u32>, u32> = make().try_find(|value| {
        if *value == 3 {
            Err(*value)
        } else {
            Ok(*value == 1)
        }
    });
    println!("try_find {found:?}");
    println!(
        "try_reduce {:?}",
        make().try_reduce(|left, right| left.checked_add(right))
    );
    let reduced: Result<Option<u32>, u32> = make().try_reduce(|left, right| {
        if right == 2 {
            Err(left)
        } else {
            Ok(left + right)
        }
    });
    println!("try_reduce {reduced:?}");
    let mut options = make().map(|value| (value != 2).then_some(value));
    println!(
        "try_collect {:?} rest {:?}",
        options.try_collect::<Vec<u32>>(),
        options.next()
    );
    let mut results = make().map(|value| if value == 2 { Err(value) } else { Ok(value) });
    println!(
        "try_collect {:?} rest {:?}",
        results.try_collect::<Vec<u32>>(),
        results.next()
    );
}

/// `try_rfold` into each residual it takes, from the back.
fn from_the_back<I: DoubleEndedIterator<Item = u32>>(make: impl Fn() -> I) {
    println!(
        "try_rfold {:?}",
        make().try_rfold(0_u32, |sum, value| sum.checked_add(value))
    );
    let summed: Result<u32, u32> = make().try_rfold(0, |sum, value| {
        if value == 2 {
            Err(sum)
        } else {
            Ok(sum + value)
        }
    });
    println!("try_rfold {summed:?}");
    let flowed = make().try_rfold(0_u32, |sum, value| {
        if value == 1 {
            ControlFlow::Break(sum)
        } else {
            ControlFlow::Continue(sum + value)
        }
    });
    println!("try_rfold {flowed:?}");
    let folded = make().try_fold(0_u32, |sum, value| {
        if value == 3 {
            ControlFlow::Break(sum)
        } else {
            ControlFlow::Continue(sum + value)
        }
    });
    println!("try_fold {folded:?}");
}

/// Writes `advance_back_by`, which `nth_back`'s default reaches, and its own `rfind`.
impl DoubleEndedIterator for Reached {
    fn next_back(&mut self) -> Option<u32> {
        self.next()
    }

    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        println!("own advance_back_by {n}");
        self.0 = self.0.saturating_sub(u32::try_from(n).unwrap_or(u32::MAX));
        Ok(())
    }

    fn rfind<P: FnMut(&u32) -> bool>(&mut self, mut predicate: P) -> Option<u32> {
        println!("own rfind {}", predicate(&self.0));
        None
    }
}

/// Each double-ended method whose default reaches another, or that an impl writes, through a
/// bound.
fn reached_back<I: DoubleEndedIterator<Item = u32>>(make: impl Fn() -> I) {
    println!("nth_back {:?}", make().nth_back(1));
    println!("rfind {:?}", make().rfind(|value| *value > 1));
}

/// Writes its own `advance_by`, `eq` and `map`, which track their caller and panic: the defaults
/// of `nth`, `ne` and `max_by_key` call them in the standard library, which is where they report.
pub struct Tracked;

impl Iterator for Tracked {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `nth`'s default calls it"
    )]
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        panic!("advanced by {n}");
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `ne`'s default calls it"
    )]
    fn eq<I>(self, _other: I) -> bool
    where
        I: IntoIterator,
        u32: PartialEq<I::Item>,
    {
        panic!("compared");
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `max_by_key`'s default calls it"
    )]
    fn map<B, F: FnMut(u32) -> B>(self, _f: F) -> std::iter::Map<Self, F> {
        panic!("mapped");
    }
}

impl DoubleEndedIterator for Tracked {
    fn next_back(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `nth_back`'s default calls it"
    )]
    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        panic!("advanced back by {n}");
    }
}

fn advanced<I: Iterator>(mut items: I) -> Option<I::Item> {
    items.nth(1)
}

fn advanced_back<I: DoubleEndedIterator>(mut items: I) -> Option<I::Item> {
    items.nth_back(1)
}

fn unequal<I: Iterator<Item = u32>>(items: I) -> bool {
    items.ne([1_u32])
}

fn keyed<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.max_by_key(|value| *value)
}

pub fn panic_case_tracked_advance_by() {
    let _item = advanced(Tracked);
}

pub fn panic_case_tracked_advance_back_by() {
    let _item = advanced_back(Tracked);
}

pub fn panic_case_tracked_eq_through_ne() {
    let _unequal = unequal(Tracked);
}

pub fn panic_case_tracked_map_through_max_by_key() {
    let _largest = keyed(Tracked);
}

/// Each method whose default reaches another, through a bound.
fn reached<I: Iterator<Item = u32>>(make: impl Fn() -> I) {
    println!("nth {:?}", make().nth(1));
    println!("ne {}", make().ne(vec![3_u32]));
    println!(
        "lt {} le {} gt {} ge {}",
        make().lt(vec![3_u32]),
        make().le(vec![3_u32]),
        make().gt(vec![3_u32]),
        make().ge(vec![3_u32])
    );
    println!("partial_cmp {:?}", make().partial_cmp(vec![2_u32]));
    println!("cmp {:?}", make().cmp(vec![2_u32]));
    println!("eq {}", make().eq(vec![3_u32]));
    println!("is_sorted {}", make().is_sorted());
}

fn largest_by_key<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.max_by_key(|value| *value)
}

pub fn main() {
    through(|| Countdown(3));
    through(|| [3_u32, 1, 2].into_iter());
    reached(|| Reached(4));
    reached(|| [3_u32, 4].into_iter());
    reached_back(|| Reached(4));
    reached_back(|| [3_u32, 4].into_iter());
    println!("direct nth_back {:?}", Reached(4).nth_back(1));
    println!("{:?}", largest_by_key([2_u32, 5, 1].into_iter()));
    from_the_back(|| [1_u32, 2, 3].into_iter());
    short_circuits(|| [1_u32, 2, 3].into_iter());
    short_circuits(|| Countdown(4));
    short_circuits(|| Stepped(4));
    println!(
        "{:?} {:?}",
        folded(Stepped(4)),
        folded([u32::MAX, 1].into_iter())
    );
    println!(
        "{:?} {:?} {:?}",
        doubled(Some(2_u32)),
        doubled(None::<u32>),
        doubled::<Result<u32, String>>(Err("no".to_owned()))
    );
    println!(
        "{:?} {:?}",
        outcomes(Outcome::Done(3)),
        outcomes(Outcome::Failed("none"))
    );
    println!(
        "{:?} {:?} {:?}",
        gathered(Maybes(4)),
        gathered(Maybes(1)),
        gathered([Some(1_u32), None].into_iter())
    );
    println!("{:?}", largest_of(Countdown(6)));
    // A sum or a product called as the trait's own, of the standard library's impl.
    println!(
        "{} {}",
        <u32 as std::iter::Sum>::sum([1_u32, 2].into_iter()),
        <u32 as std::iter::Product>::product([3_u32, 4].into_iter())
    );
}

pub fn panic_case_own_map_through_a_bound() {
    println!("{:?}", largest_by_key(Mapped(2)));
}
