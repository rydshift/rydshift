//! Trait objects of the crate's naming an iterator of closures whose methods are bounded by a
//! trait of the crate's at a type holding the closure inside another, a vector, an option and a
//! tuple, met in generic code where the impl giving the object takes the closure as a function.

use super::offset;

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

pub(super) fn gathered_objects() {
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
