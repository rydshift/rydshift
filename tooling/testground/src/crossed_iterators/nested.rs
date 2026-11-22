//! Traits of the crate's naming an iterator of closures inside another type or bounding what they
//! name, methods taking and giving the iterator inside a function, a function object and an
//! iterator object, and the slices iterators of closures and of bytes view, in generic code that
//! holds the closure as a function.

use super::{offset, sliced};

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

pub(super) fn nested_bounds() {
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

pub(super) fn sliced_iterators() {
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
