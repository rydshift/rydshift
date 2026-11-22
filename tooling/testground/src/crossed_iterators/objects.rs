//! Traits of the crate's whose methods take and give a trait object naming an iterator of
//! closures, whose methods have bounds of their own, on what the object fixes and on the iterator,
//! where it does not hold, and bounds a trait declares on what it names that generic code holding
//! the closure as a function does not hand: on the closure, on the iterator itself, and through a
//! supertrait.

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
    #[expect(
        dead_code,
        reason = "the method is vacant in the vtable of an object over closures that do not clone"
    )]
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
