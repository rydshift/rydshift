//! Traits of the crate's whose methods take and give a trait object naming an iterator of
//! closures, whose methods have bounds of their own, on what the object fixes and on the iterator,
//! holding there or not, by the standard library's traits and the crate's, met in generic code,
//! through a supertrait, through an impl's bound, and called directly; and bounds a trait declares on what it names that generic code holding the
//! closure as a function does not hand: on the closure, on the iterator itself, and through a
//! supertrait.

use std::any::Any;

use super::offset;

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

pub(super) fn crossed_objects() {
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

pub(super) fn probed_objects() {
    let base = 140;
    println!(
        "{:?}",
        probed(
            vec![offset(base, 1), offset(base, 2)].into_iter(),
            vec![offset(base, 3)].into_iter()
        )
    );
}

pub(super) fn sliced_objects() {
    let base = 150;
    println!(
        "{:?}",
        sliced_objects_of(
            vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter(),
            offset(base, 4)
        )
    );
}

pub(super) fn direct_objects() {
    let base = 130;
    let mut items = vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter();
    let other = items.other();
    println!("{} {}", other.shown(&items), other.measured(&items, 4));
    println!("{}", items.shown_by(&*other));
    let measures = items.recounted();
    println!("{} {}", measures.measure(&items), measures.doubled(&items));
}

pub(super) fn unhanded_bounds() {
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
