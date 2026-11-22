//! Iterators of closures handed to an impl's methods and to a trait's default method, generic
//! code that clones them, writes them and steps them from the back, and values and boxed or lent
//! objects of those impls, one of whose types names what a bound gives.

use std::fmt;

use super::offset;

struct Stepper<I>(I, i32);

impl<I: Iterator<Item = F>, F: Fn() -> i32> Stepper<I> {
    fn total(self) -> i32 {
        self.0.map(|function| function()).sum::<i32>() + self.1
    }

    fn first(&mut self) -> Option<i32> {
        self.0.next().map(|function| function())
    }
}

trait Summed {
    fn summed(self) -> i32;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Summed for Stepper<I> {
    fn summed(self) -> i32 {
        self.total() * 2
    }
}

trait Steps<I: Iterator<Item = F>, F: Fn() -> i32> {
    fn base(&self) -> i32;

    fn stepped(&self, items: I) -> i32 {
        items.map(|function| function()).sum::<i32>() + self.base()
    }
}

struct Tally(i32);

impl<I: Iterator<Item = F>, F: Fn() -> i32> Steps<I, F> for Tally {
    fn base(&self) -> i32 {
        self.0
    }
}

trait Advance {
    fn advance(&mut self) -> Option<i32>;
    fn remaining(&self) -> usize;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Advance for Stepper<I> {
    fn advance(&mut self) -> Option<i32> {
        self.0.next().map(|function| function())
    }

    fn remaining(&self) -> usize {
        self.0.size_hint().0
    }
}

#[expect(
    clippy::suspicious_map,
    reason = "the parameters' names collide with those of `map`'s own declaration, which the case holds"
)]
fn run_all<A, I: Iterator<Item = F>, F: Fn() -> i32>(items: I, _a: A) -> usize {
    items.map(|f| f()).count()
}

fn summed_of<T: Summed>(value: T) -> i32 {
    value.summed()
}

fn advanced<T: Advance>(value: &mut T) -> Option<i32> {
    value.advance()
}

pub(super) fn iterated_impls() {
    let base = 80;
    println!(
        "{}",
        Stepper(vec![offset(base, 1), offset(base, 2)].into_iter(), 3).total()
    );
    let mut stepper = Stepper(vec![offset(base, 4), offset(base, 5)].into_iter(), 6);
    println!("{:?} {}", stepper.first(), stepper.total());
    println!("{}", Stepper(vec![offset(base, 7)].into_iter(), 8).summed());
    println!(
        "{}",
        Tally(9).stepped(vec![offset(base, 10), offset(base, 11)].into_iter())
    );
    println!(
        "{}",
        run_all(vec![offset(base, 12), offset(base, 13)].into_iter(), ())
    );
    println!(
        "{}",
        summed_of(Stepper(vec![offset(base, 14)].into_iter(), 15))
    );
    let mut advancing = Stepper(
        vec![offset(base, 16), offset(base, 17), offset(base, 18)].into_iter(),
        0,
    );
    println!("{:?}", advanced(&mut advancing));
    {
        let lent: &mut dyn Advance = &mut advancing;
        println!("{:?}", lent.advance());
    }
    let shared: &dyn Advance = &advancing;
    println!("{}", shared.remaining());
    println!("{:?}", advancing.first());
    let mut boxed: Box<dyn Advance> = Box::new(Stepper(vec![offset(base, 19)].into_iter(), 0));
    println!(
        "{:?} {:?} {}",
        boxed.advance(),
        boxed.advance(),
        boxed.remaining()
    );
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

pub(super) fn bounded_views() {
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

trait Weighing {
    type Elem;
    fn weight(&self, elem: &Self::Elem) -> i32;
}

struct Labels;

impl Weighing for Labels {
    type Elem = String;

    fn weight(&self, elem: &String) -> i32 {
        i32::try_from(elem.len()).unwrap_or(i32::MAX)
    }
}

struct Packed<I, C: Weighing>(I, C, C::Elem);

impl<I: Iterator<Item = F>, F: Fn() -> i32, C: Weighing> Advance for Packed<I, C> {
    fn advance(&mut self) -> Option<i32> {
        self.0
            .next()
            .map(|function| function() + self.1.weight(&self.2))
    }

    fn remaining(&self) -> usize {
        self.0.size_hint().0
    }
}

pub(super) fn packed() {
    let base = 100;
    let mut packed = Packed(
        vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter(),
        Labels,
        String::from("abc"),
    );
    println!("{:?}", advanced(&mut packed));
    println!("{:?} {}", packed.advance(), packed.remaining());
    let mut boxed: Box<dyn Advance> = Box::new(Packed(
        vec![offset(base, 4)].into_iter(),
        Labels,
        String::from("de"),
    ));
    println!("{:?} {}", boxed.advance(), boxed.remaining());
}
