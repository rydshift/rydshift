//! Covers: fixtures::object_reaches.
//! Trait objects reached where a vtable holds more than a trait's own methods: an operator's
//! object held, measured and handed to generic code, and an operator impl of an object; a trait
//! with `Error` as a supertrait, written, sourced, upcast and handed as an error; methods taking
//! a pin of `&mut self`, an `Rc` and an `Arc`, or bound on the trait's parameter; an object held
//! in a struct behind a `&mut`, and an iterator object held in one behind a box, a reference and
//! an `Rc`; generic code bound by `Iterator` or by a trait it is a supertrait of, handed an
//! object of that trait; generic code bound by a trait whose associated type is bound, by a
//! formatting supertrait two traits up, and by `Any`.

use std::any::{Any, TypeId};
use std::error::Error;
use std::fmt::{self, Debug, Display};
use std::ops::{Add, Neg};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

fn negatable<T: Neg<Output = i32> + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn addable<T: Add<i32, Output = i32> + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value) * 10
}

/// What gives an amount, which an object of it adds to a number by.
trait Amount {
    fn amount(&self) -> i32;
}

impl Amount for i32 {
    fn amount(&self) -> i32 {
        *self
    }
}

impl Add<i32> for &dyn Amount {
    type Output = i32;

    fn add(self, other: i32) -> i32 {
        self.amount() + other
    }
}

fn operators() {
    let number = 5_i32;
    let negated: &dyn Neg<Output = i32> = &number;
    let added: &dyn Add<i32, Output = i32> = &number;
    let boxed: Box<dyn Neg<Output = i64>> = Box::new(6_i64);
    println!(
        "{} {} {}",
        std::mem::size_of_val(negated),
        std::mem::size_of_val(added),
        std::mem::size_of_val(&*boxed)
    );
    println!("{} {}", negatable(negated), addable(added));
    let amount: &dyn Amount = &number;
    println!("{}", amount + 3);
}

/// What failed beneath a problem.
#[derive(Debug)]
struct Cause;

impl Display for Cause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the cause")
    }
}

impl Error for Cause {}

/// An error of the crate's, with a cause where it has one.
#[derive(Debug)]
struct Failure {
    code: u8,
    cause: Option<Cause>,
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "failure {}", self.code)
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_ref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

/// An error that says how grave it is.
trait Problem: Error {
    fn weight(&self) -> u8;
}

impl Problem for Failure {
    fn weight(&self) -> u8 {
        self.code * 2
    }
}

/// A problem that says what follows from it.
trait Grave: Problem {
    fn verdict(&self) -> String {
        format!("verdict {}", self.weight())
    }
}

impl Grave for Failure {}

fn described(error: &dyn Error) -> String {
    format!("{error} / {:?}", error.source().map(ToString::to_string))
}

fn reported<E: Error + ?Sized>(error: &E) -> String {
    format!("{error} {error:?} {}", error.source().is_some())
}

fn debugged<T: Debug + ?Sized>(value: &T) -> String {
    format!("{value:?}")
}

fn weighed<P: Problem + ?Sized>(problem: &P) -> String {
    format!("{} {}", problem.weight(), problem.source().is_none())
}

fn problems() {
    let problem: Box<dyn Problem> = Box::new(Failure {
        code: 3,
        cause: Some(Cause),
    });
    println!("{problem} {problem:?} {}", problem.weight());
    println!("{:?}", problem.source().map(ToString::to_string));
    println!("{}", described(&*problem));
    println!("{} {}", reported(&*problem), debugged(&*problem));
    println!("{}", weighed(&*problem));
    let upcast: Box<dyn Error> = problem;
    println!("{upcast} {:?}", upcast.source().map(ToString::to_string));
    let grave: &dyn Grave = &Failure {
        code: 4,
        cause: None,
    };
    println!("{} {grave} {}", grave.verdict(), reported(grave));
    let shown: &dyn Display = grave;
    println!("{shown}");
}

/// What gives a number only through a pin of itself.
trait Poked {
    fn poke(self: Pin<&mut Self>) -> u8;
}

/// What counts its pokes.
struct Poker(u8);

impl Poked for Poker {
    fn poke(self: Pin<&mut Self>) -> u8 {
        let poker = self.get_mut();
        poker.0 += 1;
        poker.0
    }
}

/// What reads how many share it.
trait Shared {
    fn counted(self: Rc<Self>) -> usize;
    fn atomic(self: Arc<Self>) -> usize;
}

impl Shared for u8 {
    fn counted(self: Rc<Self>) -> usize {
        Rc::strong_count(&self) * usize::from(*self)
    }

    fn atomic(self: Arc<Self>) -> usize {
        Arc::strong_count(&self) + usize::from(*self)
    }
}

/// What keeps a value, which it gives a clone of where the value is cloned.
trait Keeper<A> {
    fn kept(&self) -> A
    where
        A: Clone;
    fn tag(&mut self) -> u8;
}

/// A value and how many times it was tagged.
struct Kept<A>(A, u8);

impl<A> Keeper<A> for Kept<A> {
    fn kept(&self) -> A
    where
        A: Clone,
    {
        self.0.clone()
    }

    fn tag(&mut self) -> u8 {
        self.1 += 1;
        self.1
    }
}

fn kept_through<K: Keeper<String> + ?Sized>(keeper: &mut K) -> String {
    format!("{} {}", keeper.kept(), keeper.tag())
}

fn receivers() {
    let mut keeper: Box<dyn Keeper<String>> = Box::new(Kept(String::from("kept"), 2));
    println!("{} {}", keeper.kept(), keeper.tag());
    println!("{}", kept_through(&mut *keeper));
    let mut poker: Pin<Box<dyn Poked>> = Box::pin(Poker(4));
    println!("{}", poker.as_mut().poke());
    println!("{}", poker.as_mut().poke());
    let shared: Rc<dyn Shared> = Rc::new(3_u8);
    let other = Rc::clone(&shared);
    println!("{} {}", shared.counted(), Rc::strong_count(&other));
    let atomic: Arc<dyn Shared> = Arc::new(5_u8);
    let kept = Arc::clone(&atomic);
    println!("{} {}", atomic.atomic(), Arc::strong_count(&kept));
}

/// What shows itself.
trait Show {
    fn show(&self) -> String;
    fn bump(&mut self);
}

impl Show for u8 {
    fn show(&self) -> String {
        format!("u8 {self}")
    }

    fn bump(&mut self) {
        *self += 10;
    }
}

/// A tag beside what it wraps.
struct Wrap<T: ?Sized>(u8, T);

/// A label and a wrap.
struct Outer<T: ?Sized> {
    label: char,
    inner: Wrap<T>,
}

fn lent() {
    let mut wrapped = Wrap(1, 2_u8);
    let lent: &mut Wrap<dyn Show> = &mut wrapped;
    println!("{} {}", lent.0, lent.1.show());
    lent.0 = 7;
    lent.1.bump();
    println!("{} {}", lent.0, lent.1.show());
    println!("{} {}", wrapped.0, wrapped.1);
    let mut outer = Outer {
        label: 'a',
        inner: Wrap(3, 4_u8),
    };
    let nested: &mut Outer<dyn Show> = &mut outer;
    nested.label = 'b';
    nested.inner.0 += 1;
    nested.inner.1.bump();
    println!(
        "{} {} {}",
        nested.label,
        nested.inner.0,
        nested.inner.1.show()
    );
    println!("{} {} {}", outer.label, outer.inner.0, outer.inner.1);
}

/// A tag beside what it holds.
struct Holder<I: ?Sized>(u8, I);

/// Counts up to a limit.
struct Counter {
    next: u32,
    limit: u32,
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.next < self.limit).then(|| {
            self.next += 1;
            self.next * 10
        })
    }
}

#[expect(
    clippy::while_let_on_iterator,
    reason = "the unsized iterator is stepped by its own `next`, not by the impl for `&mut I`"
)]
fn counted<I: Iterator<Item = u32> + ?Sized>(items: &mut I) -> u32 {
    let mut total = 0;
    while let Some(item) = items.next() {
        total += item;
    }
    total
}

fn held_iterators() {
    let mut boxed: Box<Holder<dyn Iterator<Item = u32>>> = Box::new(Holder(5, 0_u32..3));
    println!("{} {}", boxed.0, counted(&mut boxed.1));
    let mut counter: Box<Holder<dyn Iterator<Item = u32>>> =
        Box::new(Holder(6, Counter { next: 0, limit: 2 }));
    println!(
        "{:?} {:?} {:?}",
        counter.1.next(),
        counter.1.next(),
        counter.1.next()
    );
    let mut source = Holder(7, vec![1_u32, 2, 3].into_iter());
    let lent: &mut Holder<dyn Iterator<Item = u32>> = &mut source;
    println!("{:?} {}", lent.1.next(), lent.0);
    lent.0 = 8;
    println!("{:?} {}", source.1.next(), source.0);
    let mut own = Holder(9, Counter { next: 1, limit: 3 });
    let stepped: &mut Holder<dyn Iterator<Item = u32>> = &mut own;
    println!("{:?}", stepped.1.next());
    println!("{} {}", own.1.next, own.0);
    let shared: &Holder<dyn Iterator<Item = u32>> = &source;
    println!("{}", shared.0);
    let counted_holder: Rc<Holder<dyn Iterator<Item = u32>>> = Rc::new(Holder(10, 4_u32..6));
    println!("{} {}", counted_holder.0, Rc::strong_count(&counted_holder));
}

/// What yields numbers and names where they come from.
trait Stream: Iterator<Item = u32> {
    fn origin(&self) -> &'static str;
}

/// A stream with a mark of its own.
trait Marked: Stream {
    fn mark(&self) -> char {
        '*'
    }
}

/// What yields items of a type its object names, and tags itself.
trait Tagged: Iterator {
    fn tag(&self) -> u8;
}

impl Stream for Counter {
    fn origin(&self) -> &'static str {
        "counter"
    }
}

impl Marked for Counter {}

/// Counts down to nothing.
struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl Tagged for Countdown {
    fn tag(&self) -> u8 {
        self.0
    }
}

fn stepped<I: Iterator + ?Sized>(items: &mut I) -> (Option<I::Item>, Option<I::Item>, usize) {
    (items.next(), items.nth(1), items.size_hint().0)
}

fn streamed<S: Stream + ?Sized>(stream: &mut S) -> String {
    format!("{} {:?}", stream.origin(), stream.next())
}

fn tagged<T: Tagged<Item = u8> + ?Sized>(items: &mut T) -> (u8, Option<u8>) {
    (items.tag(), items.next())
}

fn iterator_supertraits() {
    let mut boxed: Box<dyn Stream> = Box::new(Counter { next: 0, limit: 9 });
    println!("{:?}", stepped(&mut *boxed));
    println!("{}", streamed(&mut *boxed));
    println!("{:?}", stepped(&mut boxed));
    println!("{}", boxed.count());
    let mut counter = Counter { next: 1, limit: 5 };
    let marked: &mut dyn Marked = &mut counter;
    println!("{:?}", stepped(marked));
    println!("{} {}", marked.mark(), streamed(marked));
    println!("{}", counter.next);
    let mut tags: Box<dyn Tagged<Item = u8>> = Box::new(Countdown(5));
    println!("{:?}", tagged(&mut *tags));
    println!("{:?} {}", stepped(&mut *tags), tags.tag());
}

/// What gives a part of itself, which is cloned and written.
trait Shaped {
    type Part: Clone + Debug + PartialEq<u16>;
    fn part(&self) -> Self::Part;
}

impl Shaped for u8 {
    type Part = u16;

    fn part(&self) -> u16 {
        u16::from(*self) * 3
    }
}

fn parted<X: Shaped + ?Sized>(value: &X) -> (X::Part, bool) {
    let part = value.part();
    let same = part.clone() == 21;
    (part, same)
}

/// What has a name it writes.
trait Named: Display {}

/// What has a title, which is a name.
trait Titled: Named {}

impl Named for u8 {}
impl Titled for u8 {}

fn shown<T: Display + ?Sized>(value: &T) -> String {
    format!("[{value}]")
}

fn bounded() {
    let shaped: &dyn Shaped<Part = u16> = &7_u8;
    println!("{:?}", parted(shaped));
    let boxed: Box<dyn Shaped<Part = u16>> = Box::new(2_u8);
    println!("{:?}", parted(&*boxed));
    let titled: &dyn Titled = &9_u8;
    println!("{} {titled}", shown(titled));
}

/// What tells its kind apart, as `Any`.
trait Kinded: Any {
    fn kind(&self) -> u8;
}

impl Kinded for u8 {
    fn kind(&self) -> u8 {
        *self
    }
}

fn identified<T: Any + ?Sized>(value: &T) -> (bool, bool) {
    (
        value.type_id() == TypeId::of::<u8>(),
        TypeId::of::<T>() == TypeId::of::<u8>(),
    )
}

fn identities() {
    let any: &dyn Any = &3_u8;
    println!("{:?} {:?}", identified(any), identified(&3_u8));
    let boxed: Box<dyn Any> = Box::new(String::from("text"));
    println!("{:?}", identified(&*boxed));
    let kinded: &dyn Kinded = &4_u8;
    println!("{:?} {}", identified(kinded), kinded.kind());
}

pub fn main() {
    operators();
    problems();
    receivers();
    lent();
    held_iterators();
    iterator_supertraits();
    bounded();
    identities();
}
