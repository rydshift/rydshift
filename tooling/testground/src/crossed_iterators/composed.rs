//! Trait objects of the crate's naming an iterator of closures whose methods are bounded by a
//! trait of the crate's on the iterator, met in generic code where the impl giving the object and
//! the impl proving the bound hold the iterator each as a form of its own, neither the caller's:
//! one impl over every iterator, which holds it as a view, and the other over the standard
//! library's, which holds it as that iterator of the closure taken as a function.

use super::offset;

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

pub(super) fn composed_objects() {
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
