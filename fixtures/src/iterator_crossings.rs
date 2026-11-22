//! Iterators of closures handed to generic code that bound them as iterators of what it takes
//! as a function, beside `Clone`, `Debug`, `DoubleEndedIterator` and `ExactSizeIterator`, by
//! `Default`, which makes a new one there as the caller's impl does, and by traits of the
//! crate's the caller's iterator implements, whose methods take the iterator shared, lent
//! mutably and by value and give a new one, by an impl for the standard library's iterator that
//! takes the closure as a function and by one for every iterator of closures; traits whose
//! parameters and associated types are the closure or a vector of the iterator, bounded by the
//! trait or not, and whose methods take and give the iterator inside a tuple, an option, a result,
//! a vector, a function pointer, a function object and an iterator object; and every other trait
//! of the standard library's a standard iterator meets: `AsRef<[T]>` of a vector's `IntoIter` and
//! `Drain` and of a slice's `Iter` and `IterMut`, the markers, the conversions and borrows of
//! itself, `IntoIterator`, `ToOwned` and `Any`; trait objects of the crate's naming the iterator,
//! whose methods have bounds of their own, holding at it or not, through a supertrait, an impl's
//! bound and a direct call, bounded by a trait of the crate's at a type holding the closure inside
//! another, and where the impl giving the object and the one proving such a bound, over every
//! iterator and over the standard library's, each hold the iterator as a form of its own, also in
//! two calls of different closures whose forms meet, one inside the other; and bounds a trait
//! declares on what it names that the call hands no witness of.

use std::any::{Any, TypeId};
use std::borrow::{Borrow, BorrowMut};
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

trait Gathered<G> {
    fn gathered(&self, with: G) -> (usize, G);
}

impl<F: Fn() -> i32> Gathered<Vec<std::vec::IntoIter<F>>> for std::vec::IntoIter<F> {
    fn gathered(&self, with: Vec<std::vec::IntoIter<F>>) -> (usize, Vec<std::vec::IntoIter<F>>) {
        (self.len() + with.len(), with)
    }
}

fn gathered_with<I: Iterator<Item = F> + Gathered<Vec<I>>, F: Fn() -> i32>(
    items: I,
    others: Vec<I>,
) -> (usize, i32, i32) {
    let (count, back) = items.gathered(others);
    let rest: i32 = back.into_iter().flatten().map(|function| function()).sum();
    (count, rest, items.map(|function| function()).sum())
}

trait Cloner<G: Clone> {
    fn cloned_twice(&self, with: &G) -> (G, G);
}

impl<F: Fn() -> i32 + Clone> Cloner<F> for std::vec::IntoIter<F> {
    fn cloned_twice(&self, with: &F) -> (F, F) {
        (with.clone(), with.clone())
    }
}

fn twice<I: Iterator<Item = F> + Cloner<F>, F: Fn() -> i32 + Clone>(
    items: I,
    with: F,
) -> (i32, usize) {
    let (first, second) = items.cloned_twice(&with);
    (first() + second(), items.count())
}

trait Keeper {
    type Kept: Clone;
    fn kept(&mut self) -> Option<Self::Kept>;
}

impl<F: Fn() -> i32 + Clone> Keeper for std::vec::IntoIter<F> {
    type Kept = F;

    fn kept(&mut self) -> Option<F> {
        self.next()
    }
}

fn kept_twice<I: Iterator<Item = F> + Keeper<Kept = F>, F: Fn() -> i32 + Clone>(
    mut items: I,
) -> (i32, usize) {
    let doubled = items.kept().map_or(-1, |function| {
        let copy = function.clone();
        function() + copy()
    });
    (doubled, items.count())
}

trait Applied: Sized {
    fn applied(self, with: fn(Self) -> usize) -> usize;
    fn each(&self, with: &dyn Fn(&Self) -> usize) -> usize;
    fn mapped(self, with: Box<dyn Fn(Self) -> Self>) -> Self;
    fn chained(self) -> Box<dyn Iterator<Item = Self>>;
}

impl<F: Fn() -> i32 + 'static> Applied for std::vec::IntoIter<F> {
    fn applied(self, with: fn(Self) -> usize) -> usize {
        with(self)
    }

    fn each(&self, with: &dyn Fn(&Self) -> usize) -> usize {
        with(self)
    }

    fn mapped(self, with: Box<dyn Fn(Self) -> Self>) -> Self {
        with(self)
    }

    fn chained(self) -> Box<dyn Iterator<Item = Self>> {
        Box::new(std::iter::once(self))
    }
}

fn counted_items<I: Iterator>(items: I) -> usize {
    items.count()
}

fn applied_to<I, F>(items: I, more: I) -> (usize, usize, i32)
where
    I: Iterator<Item = F> + Applied + 'static,
    F: Fn() -> i32 + 'static,
{
    let each = items.each(&|items: &I| items.size_hint().0);
    let mapped = items.mapped(Box::new(|mut items: I| {
        items.next();
        items
    }));
    let total = mapped
        .chained()
        .map(|items| items.map(|function| function()).sum::<i32>())
        .sum();
    (more.applied(counted_items::<I>), each, total)
}

fn sliced_places<'a, I, F>(mut items: I) -> (i32, i32)
where
    I: Iterator<Item = &'a mut F> + AsRef<[F]>,
    F: Fn() -> i32 + 'a,
{
    let first = items.next().map_or(0, |function| function());
    let rest = items.as_ref().iter().map(|function| function()).sum();
    (first, rest)
}

fn sliced_bytes<T: AsRef<[u8]>>(value: T) -> (usize, u32) {
    let bytes = value.as_ref();
    (bytes.len(), bytes.iter().map(|byte| u32::from(*byte)).sum())
}

fn nested_bounds() {
    let base = 90;
    println!(
        "{:?}",
        gathered_with(
            vec![offset(base, 1)].into_iter(),
            vec![vec![offset(base, 2), offset(base, 3)].into_iter()]
        )
    );
    println!(
        "{:?}",
        twice(vec![offset(base, 4)].into_iter(), offset(base, 5))
    );
    println!(
        "{:?}",
        kept_twice(vec![offset(base, 6), offset(base, 7)].into_iter())
    );
    println!(
        "{:?}",
        applied_to(
            vec![offset(base, 8), offset(base, 9)].into_iter(),
            vec![offset(base, 10)].into_iter()
        )
    );
}

fn sliced_iterators() {
    let base = 100;
    let mut functions = vec![offset(base, 1), offset(base, 2), offset(base, 3)];
    println!("{:?}", sliced_places(functions.iter_mut()));
    println!("{:?}", sliced(functions.drain(..2)));
    println!("{}", functions.len());
    let mut bytes = vec![1u8, 2, 3, 4];
    let mut iterator = bytes.iter();
    iterator.next();
    println!("{:?}", sliced_bytes(iterator));
    println!("{:?}", sliced_bytes(bytes.iter_mut()));
    println!("{:?}", sliced_bytes(bytes.drain(1..3)));
    println!("{:?}", sliced_bytes(bytes.into_iter()));
}

trait Shown<T, U> {
    fn shown(&self, with: &T) -> usize;
    fn measured(&self, with: &T, unit: U) -> usize
    where
        U: Into<usize>;
}

struct Lengths;

impl<T: ExactSizeIterator, U> Shown<T, U> for Lengths {
    fn shown(&self, with: &T) -> usize {
        with.len()
    }

    fn measured(&self, with: &T, unit: U) -> usize
    where
        U: Into<usize>,
    {
        with.len() * unit.into()
    }
}

trait Paired: Sized {
    fn other(&self) -> Box<dyn Shown<Self, u8>>;
    fn shown_by(&mut self, by: &dyn Shown<Self, u8>) -> usize;
}

impl<F: Fn() -> i32 + 'static> Paired for std::vec::IntoIter<F> {
    fn other(&self) -> Box<dyn Shown<Self, u8>> {
        Box::new(Lengths)
    }

    fn shown_by(&mut self, by: &dyn Shown<Self, u8>) -> usize {
        self.next();
        by.shown(self) + by.measured(self, 2)
    }
}

fn paired<I, F>(mut items: I) -> (usize, usize, usize, i32)
where
    I: Iterator<Item = F> + Paired + 'static,
    F: Fn() -> i32,
{
    let other = items.other();
    let shown = other.shown(&items);
    let measured = other.measured(&items, 3);
    let by = items.shown_by(&*other);
    (shown, measured, by, items.map(|function| function()).sum())
}

struct Token(i32);

fn reader(token: Token) -> impl Fn() -> i32 + 'static {
    move || token.0
}

trait Measures<T> {
    fn measure(&self, with: &T) -> usize;
    fn doubled(&self, with: &T) -> usize
    where
        T: Clone;
}

impl<T: ExactSizeIterator> Measures<T> for Lengths {
    fn measure(&self, with: &T) -> usize {
        with.len() + 100
    }

    fn doubled(&self, with: &T) -> usize
    where
        T: Clone,
    {
        with.clone().count() * 2
    }
}

trait Recounted: Sized {
    fn recounted(&self) -> Box<dyn Measures<Self>>;
}

impl<F: Fn() -> i32 + 'static> Recounted for std::vec::IntoIter<F> {
    fn recounted(&self) -> Box<dyn Measures<Self>> {
        Box::new(Lengths)
    }
}

fn recounted<I: Iterator<Item = F> + Recounted + 'static, F: Fn() -> i32>(
    items: I,
) -> (usize, i32) {
    let measured = items.recounted().measure(&items);
    (measured, items.map(|function| function()).sum())
}

fn recounted_twice<I, F>(items: I) -> (usize, usize, i32)
where
    I: Iterator<Item = F> + Recounted + Clone + 'static,
    F: Fn() -> i32,
{
    let measures = items.recounted();
    let measured = measures.measure(&items);
    let doubled = measures.doubled(&items);
    (measured, doubled, items.map(|function| function()).sum())
}

trait Remeasured: Recounted {
    fn remeasured(&self) -> usize;
}

impl<F: Fn() -> i32 + 'static> Remeasured for std::vec::IntoIter<F> {
    fn remeasured(&self) -> usize {
        self.len() * 1000
    }
}

fn remeasured_of<I, F>(items: I) -> (usize, usize, usize)
where
    I: Iterator<Item = F> + Remeasured + Clone + 'static,
    F: Fn() -> i32,
{
    let measures = items.recounted();
    (
        items.remeasured(),
        measures.measure(&items),
        measures.doubled(&items),
    )
}

trait Sizes {
    fn size(&self) -> usize;
}

impl<F: Fn() -> i32> Sizes for std::vec::IntoIter<F> {
    fn size(&self) -> usize {
        self.len() * 7
    }
}

trait Probes<T> {
    fn sized(&self, with: &T) -> usize
    where
        T: Sizes;
    fn stepped(&self, with: &T) -> usize
    where
        T: ExactSizeIterator;
    fn typed(&self, with: &T) -> bool
    where
        T: Any;
    fn converted(&self, with: T) -> usize
    where
        T: Into<T> + ExactSizeIterator;
}

struct Probe;

impl<T> Probes<T> for Probe {
    fn sized(&self, with: &T) -> usize
    where
        T: Sizes,
    {
        with.size()
    }

    fn stepped(&self, with: &T) -> usize
    where
        T: ExactSizeIterator,
    {
        with.len()
    }

    fn typed(&self, with: &T) -> bool
    where
        T: Any,
    {
        (with as &dyn Any).is::<T>()
    }

    fn converted(&self, with: T) -> usize
    where
        T: Into<T> + ExactSizeIterator,
    {
        Into::<T>::into(with).len()
    }
}

trait Probed: Sized {
    fn probe(&self) -> Box<dyn Probes<Self>>;
}

impl<F: Fn() -> i32 + 'static> Probed for std::vec::IntoIter<F> {
    fn probe(&self) -> Box<dyn Probes<Self>> {
        Box::new(Probe)
    }
}

fn probed<I, F>(items: I, more: I) -> (usize, usize, bool, usize, i32)
where
    I: Iterator<Item = F> + Probed + Sizes + ExactSizeIterator + Any,
    F: Fn() -> i32,
{
    let probe = items.probe();
    (
        probe.sized(&items),
        probe.stepped(&items),
        probe.typed(&items),
        probe.converted(more),
        items.map(|function| function()).sum(),
    )
}

trait Holds<G> {
    fn held(&self, with: &G) -> usize;
}

impl<F: Fn() -> i32> Holds<F> for std::vec::IntoIter<F> {
    fn held(&self, with: &F) -> usize {
        self.len() + usize::try_from(with()).unwrap_or(0)
    }
}

trait MeasuredTwice: ExactSizeIterator {
    fn measured_twice(&self) -> usize {
        self.len() * 2
    }
}

impl<F: Fn() -> i32> MeasuredTwice for std::vec::IntoIter<F> {}

trait Slices<T, E> {
    fn counted(&self, with: &T) -> usize
    where
        T: AsRef<[E]>;
    fn holding(&self, with: &T, other: &E) -> usize
    where
        T: Holds<E>;
    fn twice(&self, with: &T) -> usize
    where
        T: MeasuredTwice;
}

struct Slicer;

impl<T, E> Slices<T, E> for Slicer {
    fn counted(&self, with: &T) -> usize
    where
        T: AsRef<[E]>,
    {
        with.as_ref().len()
    }

    fn holding(&self, with: &T, other: &E) -> usize
    where
        T: Holds<E>,
    {
        with.held(other)
    }

    fn twice(&self, with: &T) -> usize
    where
        T: MeasuredTwice,
    {
        with.measured_twice()
    }
}

trait Sliced<E>: Sized {
    fn slicer(&self) -> Box<dyn Slices<Self, E>>;
}

impl<F: Fn() -> i32 + 'static> Sliced<F> for std::vec::IntoIter<F> {
    fn slicer(&self) -> Box<dyn Slices<Self, F>> {
        Box::new(Slicer)
    }
}

fn sliced_objects_of<I, F>(items: I, extra: F) -> (usize, usize, usize, i32)
where
    I: Iterator<Item = F> + Sliced<F> + AsRef<[F]> + Holds<F> + MeasuredTwice + 'static,
    F: Fn() -> i32 + 'static,
{
    let slicer = items.slicer();
    (
        slicer.counted(&items),
        slicer.holding(&items, &extra),
        slicer.twice(&items),
        items.map(|function| function()).sum(),
    )
}

struct Wrapped<I>(I);

trait Rewrapped {
    fn rewrapped(&self) -> (usize, usize);
}

impl<I, F> Rewrapped for Wrapped<I>
where
    I: Iterator<Item = F> + Recounted + Clone + 'static,
    F: Fn() -> i32,
{
    fn rewrapped(&self) -> (usize, usize) {
        let measures = self.0.recounted();
        (measures.measure(&self.0), measures.doubled(&self.0))
    }
}

fn rewrapped_of<W: Rewrapped>(wrapped: &W) -> (usize, usize) {
    wrapped.rewrapped()
}

trait Taker {
    type Taken: Clone;
    fn taken(&mut self) -> Option<Self::Taken>;
}

impl<F: Fn() -> i32 + Clone> Taker for std::vec::IntoIter<F> {
    type Taken = F;

    fn taken(&mut self) -> Option<F> {
        self.next()
    }
}

fn taken_once<I: Iterator<Item = F> + Taker<Taken = F>, F: Fn() -> i32>(
    mut items: I,
) -> (i32, usize) {
    let first = items.taken().map_or(-1, |function| function());
    (first, items.count())
}

trait Restarted {
    type Again: Clone;
    fn again(&self) -> Self::Again;
}

impl<F: Fn() -> i32 + Clone> Restarted for std::vec::IntoIter<F> {
    type Again = Self;

    fn again(&self) -> Self {
        self.clone()
    }
}

fn restarted<I: Iterator<Item = F> + Restarted<Again = I>, F: Fn() -> i32>(
    mut items: I,
) -> (i32, i32) {
    items.next();
    let again = items.again();
    (
        items.map(|function| function()).sum(),
        again.map(|function| function()).sum(),
    )
}

trait Based<G: Clone> {
    fn based(&self, with: &G) -> (usize, G);
}

trait Derived<G: Clone>: Based<G> {
    fn derived(&self) -> usize;
}

impl<F: Fn() -> i32 + Clone> Based<F> for std::vec::IntoIter<F> {
    fn based(&self, with: &F) -> (usize, F) {
        (self.len(), with.clone())
    }
}

impl<F: Fn() -> i32 + Clone> Derived<F> for std::vec::IntoIter<F> {
    fn derived(&self) -> usize {
        self.len() * 10
    }
}

fn derived_of<I: Iterator<Item = F> + Derived<F>, F: Fn() -> i32 + Clone>(
    items: I,
    with: F,
) -> (usize, usize, i32, i32) {
    let (count, copy) = items.based(&with);
    (
        count,
        items.derived(),
        copy(),
        items.map(|function| function()).sum(),
    )
}

fn crossed_objects() {
    let base = 110;
    println!(
        "{:?}",
        paired(vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter())
    );
    println!(
        "{:?}",
        paired(vec![reader(Token(4)), reader(Token(5))].into_iter())
    );
    println!(
        "{:?}",
        recounted(vec![reader(Token(6)), reader(Token(7))].into_iter())
    );
    println!(
        "{:?}",
        recounted_twice(vec![offset(base, 8), offset(base, 9)].into_iter())
    );
    println!(
        "{:?}",
        remeasured_of(vec![offset(base, 10), offset(base, 11), offset(base, 12)].into_iter())
    );
    println!(
        "{:?}",
        rewrapped_of(&Wrapped(vec![offset(base, 13)].into_iter()))
    );
}

fn probed_objects() {
    let base = 140;
    println!(
        "{:?}",
        probed(
            vec![offset(base, 1), offset(base, 2)].into_iter(),
            vec![offset(base, 3)].into_iter()
        )
    );
}

fn sliced_objects() {
    let base = 150;
    println!(
        "{:?}",
        sliced_objects_of(
            vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter(),
            offset(base, 4)
        )
    );
}

fn direct_objects() {
    let base = 130;
    let mut items = vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter();
    let other = items.other();
    println!("{} {}", other.shown(&items), other.measured(&items, 4));
    println!("{}", items.shown_by(&*other));
    let measures = items.recounted();
    println!("{} {}", measures.measure(&items), measures.doubled(&items));
}

fn unhanded_bounds() {
    let base = 120;
    println!(
        "{:?}",
        taken_once(vec![offset(base, 1), offset(base, 2)].into_iter())
    );
    println!(
        "{:?}",
        restarted(vec![offset(base, 3), offset(base, 4), offset(base, 5)].into_iter())
    );
    println!(
        "{:?}",
        derived_of(
            vec![offset(base, 6), offset(base, 7)].into_iter(),
            offset(base, 8)
        )
    );
}

trait Takes<G> {
    fn took(&self, with: G) -> i32;
}

impl<F: Fn() -> i32> Takes<Vec<F>> for std::vec::IntoIter<F> {
    fn took(&self, with: Vec<F>) -> i32 {
        let held: i32 = with.iter().map(|function| function()).sum();
        i32::try_from(self.len()).unwrap_or(-1) * 1000 + held
    }
}

impl<F: Fn() -> i32> Takes<Option<F>> for std::vec::IntoIter<F> {
    fn took(&self, with: Option<F>) -> i32 {
        with.map_or(-1, |function| function())
    }
}

impl<F: Fn() -> i32> Takes<(F, u8)> for std::vec::IntoIter<F> {
    fn took(&self, with: (F, u8)) -> i32 {
        (with.0)() * i32::from(with.1)
    }
}

trait Collects<T, E> {
    fn many(&self, with: &T, other: Vec<E>) -> i32
    where
        T: Takes<Vec<E>>;
    fn maybe(&self, with: &T, other: Option<E>) -> i32
    where
        T: Takes<Option<E>>;
    fn tagged(&self, with: &T, other: (E, u8)) -> i32
    where
        T: Takes<(E, u8)>;
}

struct Collector;

impl<T, E> Collects<T, E> for Collector {
    fn many(&self, with: &T, other: Vec<E>) -> i32
    where
        T: Takes<Vec<E>>,
    {
        with.took(other)
    }

    fn maybe(&self, with: &T, other: Option<E>) -> i32
    where
        T: Takes<Option<E>>,
    {
        with.took(other)
    }

    fn tagged(&self, with: &T, other: (E, u8)) -> i32
    where
        T: Takes<(E, u8)>,
    {
        with.took(other)
    }
}

trait Collected<E>: Sized {
    fn collector(&self) -> Box<dyn Collects<Self, E>>;
}

impl<F: Fn() -> i32 + 'static> Collected<F> for std::vec::IntoIter<F> {
    fn collector(&self) -> Box<dyn Collects<Self, F>> {
        Box::new(Collector)
    }
}

fn collected_of<I, F>(items: I, first: F, second: F, third: F) -> (i32, i32, i32, i32)
where
    I: Iterator<Item = F>
        + Collected<F>
        + Takes<Vec<F>>
        + Takes<Option<F>>
        + Takes<(F, u8)>
        + 'static,
    F: Fn() -> i32 + 'static,
{
    let collector = items.collector();
    (
        collector.many(&items, vec![first]),
        collector.maybe(&items, Some(second)),
        collector.tagged(&items, (third, 3)),
        items.map(|function| function()).sum(),
    )
}

fn gathered_objects() {
    let base = 160;
    println!(
        "{:?}",
        collected_of(
            vec![offset(base, 1), offset(base, 2)].into_iter(),
            offset(base, 3),
            offset(base, 4),
            offset(base, 5)
        )
    );
}

trait Spends<G> {
    fn spent(&self, with: G) -> i32;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Spends<Vec<F>> for I {
    fn spent(&self, with: Vec<F>) -> i32 {
        let held: i32 = with.iter().map(|function| function()).sum();
        i32::try_from(self.size_hint().0).unwrap_or(-1) * 1000 + held
    }
}

trait Spenders<T, E> {
    fn spend(&self, with: &T, other: Vec<E>) -> i32
    where
        T: Spends<Vec<E>>;
}

struct Spender;

impl<T, E> Spenders<T, E> for Spender {
    fn spend(&self, with: &T, other: Vec<E>) -> i32
    where
        T: Spends<Vec<E>>,
    {
        with.spent(other)
    }
}

trait Spent<E>: Sized {
    fn spender(&self) -> Box<dyn Spenders<Self, E>>;
}

impl<F: Fn() -> i32 + 'static> Spent<F> for std::vec::IntoIter<F> {
    fn spender(&self) -> Box<dyn Spenders<Self, F>> {
        Box::new(Spender)
    }
}

fn spent_of<I, F>(items: I, first: F, second: F) -> (i32, i32)
where
    I: Iterator<Item = F> + Spent<F> + Spends<Vec<F>> + 'static,
    F: Fn() -> i32 + 'static,
{
    let spender = items.spender();
    (
        spender.spend(&items, vec![first, second]),
        items.map(|function| function()).sum(),
    )
}

trait Stores<G> {
    fn stored(&self, with: G) -> i32;
}

impl<F: Fn() -> i32> Stores<Vec<F>> for std::vec::IntoIter<F> {
    fn stored(&self, with: Vec<F>) -> i32 {
        let held: i32 = with.iter().map(|function| function()).sum();
        i32::try_from(self.len()).unwrap_or(-1) * 1000 + held
    }
}

trait Storers<T, E> {
    fn store(&self, with: &T, other: Vec<E>) -> i32
    where
        T: Stores<Vec<E>>;
}

struct Storer;

impl<T, E> Storers<T, E> for Storer {
    fn store(&self, with: &T, other: Vec<E>) -> i32
    where
        T: Stores<Vec<E>>,
    {
        with.stored(other)
    }
}

trait Stored<E>: Sized {
    fn storer(&self) -> Box<dyn Storers<Self, E>>;
}

impl<I: Iterator<Item = F> + 'static, F: Fn() -> i32 + 'static> Stored<F> for I {
    fn storer(&self) -> Box<dyn Storers<Self, F>> {
        Box::new(Storer)
    }
}

fn stored_of<I, F>(items: I, first: F) -> (i32, i32)
where
    I: Iterator<Item = F> + Stored<F> + Stores<Vec<F>> + 'static,
    F: Fn() -> i32 + 'static,
{
    let storer = items.storer();
    (
        storer.store(&items, vec![first]),
        items.map(|function| function()).sum(),
    )
}

fn composed_objects() {
    let base = 170;
    println!(
        "{:?}",
        spent_of(
            vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter(),
            offset(base, 4),
            offset(base, 5)
        )
    );
    println!(
        "{:?}",
        stored_of(
            vec![offset(base, 6), offset(base, 7)].into_iter(),
            offset(base, 8)
        )
    );
}

struct Loud(i32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

trait Consumes {
    fn consumed(self) -> i32;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Consumes for I {
    fn consumed(self) -> i32 {
        self.map(|function| function()).sum()
    }
}

trait Consumers<T> {
    fn consume(&self, with: T) -> i32
    where
        T: Consumes;
}

struct Consumer;

impl<T> Consumers<T> for Consumer {
    fn consume(&self, with: T) -> i32
    where
        T: Consumes,
    {
        with.consumed()
    }
}

trait Consumed: Sized {
    fn consumer(&self) -> Box<dyn Consumers<Self>>;
}

impl<F: Fn() -> i32 + 'static> Consumed for std::vec::IntoIter<F> {
    fn consumer(&self) -> Box<dyn Consumers<Self>> {
        Box::new(Consumer)
    }
}

fn consumed_of<I, F>(items: I, first: F) -> (i32, i32)
where
    I: Iterator<Item = F> + Consumed + Consumes + 'static,
    F: Fn() -> i32 + 'static,
{
    let consumer = items.consumer();
    let called = first();
    (called, consumer.consume(items))
}

/// A closure that owns a `Loud`, and, where it is handed a `nested` base, consumes an iterator of
/// closures that own nothing by `consumed_of` as it is called.
fn loud(value: i32, nested: Option<i32>) -> impl Fn() -> i32 + 'static {
    let held = Loud(value);
    move || {
        if let Some(base) = nested {
            let (called, consumed) = consumed_of(
                vec![offset(base, 1), offset(base, 2)].into_iter(),
                offset(base, 3),
            );
            println!("nested {called} {consumed}");
        }
        held.0
    }
}

fn interleaved_crossings() {
    println!(
        "{:?}",
        consumed_of(
            vec![loud(180, None), loud(181, None)].into_iter(),
            loud(182, Some(190))
        )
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
