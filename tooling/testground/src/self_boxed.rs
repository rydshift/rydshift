//! Covers: fixtures::self_boxed_objects.
//! Trait objects whose methods give objects of their own trait: a `clone_box` of a type, of a
//! generic type and of every type, two traits whose objects give each other, a generic trait
//! whose object gives one at its own argument, and an object that fixes an associated type at a
//! box of one. Then an object held in a struct through a `ManuallyDrop`, as syn's `NoDrop` holds
//! one, reached through the struct's generic `Deref` and boxed again where only the lifetime its
//! object is bounded by changes. Then objects whose supertrait declares the associated type they
//! fix: an iterator over borrows of the trait's argument, one over an item left open, and those of
//! traits of the crate's that leave it open, through one supertrait and two, bind it, or declare
//! another beside it, each through generic code too.

use std::fmt::Debug;
use std::mem::ManuallyDrop;
use std::ops::Deref;

trait Shape {
    fn area(&self) -> u32;
    fn clone_box(&self) -> Box<dyn Shape>;
}

#[derive(Clone)]
struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}

#[derive(Clone)]
struct Scaled<T>(T, u32);

impl<T: Clone + Into<u32> + 'static> Shape for Scaled<T> {
    fn area(&self) -> u32 {
        self.0.clone().into() * self.1
    }

    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}

trait Counted {
    fn count(&self) -> usize;
    fn again(&self) -> Box<dyn Counted>;
}

impl<T: Clone + Debug + 'static> Counted for Vec<T> {
    fn count(&self) -> usize {
        self.len()
    }

    fn again(&self) -> Box<dyn Counted> {
        let mut doubled = self.clone();
        doubled.extend(self.iter().cloned());
        Box::new(doubled)
    }
}

trait Even {
    fn value(&self) -> u32;
    fn next(&self) -> Option<Box<dyn Odd>>;
}

trait Odd {
    fn value(&self) -> u32;
    fn next(&self) -> Option<Box<dyn Even>>;
}

struct Step(u32);

impl Even for Step {
    fn value(&self) -> u32 {
        self.0
    }

    fn next(&self) -> Option<Box<dyn Odd>> {
        (self.0 < 5).then(|| Box::new(Step(self.0 + 1)) as Box<dyn Odd>)
    }
}

impl Odd for Step {
    fn value(&self) -> u32 {
        self.0
    }

    fn next(&self) -> Option<Box<dyn Even>> {
        (self.0 < 5).then(|| Box::new(Step(self.0 + 1)) as Box<dyn Even>)
    }
}

trait Nested<T> {
    fn depth(&self) -> usize;
    fn tagged(&self, tag: T) -> (T, usize);
    fn wrapped(&self) -> Box<dyn Nested<T>>;
}

struct Layer(usize);

impl<T: 'static> Nested<T> for Layer {
    fn depth(&self) -> usize {
        self.0
    }

    fn tagged(&self, tag: T) -> (T, usize) {
        (tag, self.0)
    }

    fn wrapped(&self) -> Box<dyn Nested<T>> {
        Box::new(Layer(self.0 + 1))
    }
}

trait Source {
    type Item;
    fn first(&self) -> Self::Item;
    fn rest(&self) -> Box<dyn Source<Item = Self::Item>>;
}

struct Counting(u8);

impl Source for Counting {
    type Item = u8;

    fn first(&self) -> u8 {
        self.0
    }

    fn rest(&self) -> Box<dyn Source<Item = u8>> {
        Box::new(Counting(self.0.wrapping_add(1)))
    }
}

/// Holds a value it never drops, as syn's `NoDrop` does.
struct NoDrop<T: ?Sized>(ManuallyDrop<T>);

impl<T> NoDrop<T> {
    fn new(value: T) -> Self {
        NoDrop(ManuallyDrop::new(value))
    }
}

impl<T: ?Sized> Deref for NoDrop<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

trait Remaining {
    fn remaining(&self) -> usize;
    fn clone_box(&self) -> Box<NoDrop<dyn Remaining + '_>>;
}

impl<I: Iterator<Item = u8> + Clone> Remaining for I {
    fn remaining(&self) -> usize {
        self.clone().count()
    }

    fn clone_box(&self) -> Box<NoDrop<dyn Remaining + '_>> {
        Box::new(NoDrop::new(self.clone()))
    }
}

/// A box of the object at a longer lifetime, given where the object is bounded by a shorter one.
fn shortened<'a>(held: Box<NoDrop<dyn Remaining + 'static>>) -> Box<NoDrop<dyn Remaining + 'a>> {
    held
}

/// What walks over borrows of `T`, as syn's `IterTrait` does: its supertrait's item is the trait's
/// own argument.
trait Walk<'a, T: 'a>: Iterator<Item = &'a T> + DoubleEndedIterator + ExactSizeIterator {
    fn boxed(&self) -> Box<dyn Walk<'a, T> + 'a>;
}

impl<'a, T, I> Walk<'a, T> for I
where
    T: 'a,
    I: DoubleEndedIterator<Item = &'a T> + ExactSizeIterator + Clone + 'a,
{
    fn boxed(&self) -> Box<dyn Walk<'a, T> + 'a> {
        Box::new(self.clone())
    }
}

/// What gives itself again over the item its supertrait leaves open.
trait Forked: Iterator {
    fn forked(&self) -> Box<dyn Forked<Item = Self::Item>>;
}

impl<I: Iterator + Clone + 'static> Forked for I {
    fn forked(&self) -> Box<dyn Forked<Item = I::Item>> {
        Box::new(self.clone())
    }
}

/// What gives itself again at what a supertrait of the crate's leaves open.
trait Relabeled: Source {
    fn relabeled(&self, by: Self::Item) -> Box<dyn Relabeled<Item = Self::Item>>;
}

impl Relabeled for Counting {
    fn relabeled(&self, by: u8) -> Box<dyn Relabeled<Item = u8>> {
        Box::new(Counting(self.0.wrapping_add(by)))
    }
}

fn inherited() {
    let words = [
        String::from("one"),
        String::from("two"),
        String::from("six"),
    ];
    let mut walk: Box<dyn Walk<String>> = Box::new(words.iter());
    let again = walk.boxed();
    println!(
        "walk {:?} {:?} {}",
        walk.next(),
        walk.next_back(),
        walk.len()
    );
    println!("walk {:?}", again.rev().collect::<Vec<_>>());
    let mut forked: Box<dyn Forked<Item = char>> = Box::new("abc".chars());
    let first = forked.next();
    let other = forked.forked();
    println!("forked {first:?} {:?} {}", forked.last(), other.count());
    let relabeled = Counting(7).relabeled(2).relabeled(3);
    println!(
        "relabeled {} {}",
        relabeled.first(),
        relabeled.rest().first()
    );
}

/// What gives itself again at what its supertrait's supertrait leaves open.
trait Deeper: Relabeled {
    fn peeked(&self) -> Option<Self::Item>;
    fn deeper(&self) -> Box<dyn Deeper<Item = Self::Item>>;
}

impl Deeper for Counting {
    fn peeked(&self) -> Option<u8> {
        Some(self.0)
    }

    fn deeper(&self) -> Box<dyn Deeper<Item = u8>> {
        Box::new(Counting(self.0.wrapping_add(10)))
    }
}

/// What gives itself again at what it binds its supertrait's type to.
trait Pinned: Source<Item = u8> {
    fn pinned(&self) -> Self::Item;
    fn again(&self) -> Box<dyn Pinned>;
}

impl Pinned for Counting {
    fn pinned(&self) -> u8 {
        self.0.wrapping_mul(2)
    }

    fn again(&self) -> Box<dyn Pinned> {
        Box::new(Counting(self.0))
    }
}

/// What gives itself again at its supertrait's type and one of its own.
trait Paired: Source {
    type Other;
    fn both(&self) -> (Self::Item, Self::Other);
    fn paired(&self) -> Box<dyn Paired<Item = Self::Item, Other = Self::Other>>;
}

impl Paired for Counting {
    type Other = String;

    fn both(&self) -> (u8, String) {
        (self.0, format!("<{}>", self.0))
    }

    fn paired(&self) -> Box<dyn Paired<Item = u8, Other = String>> {
        Box::new(Counting(self.0.wrapping_mul(3)))
    }
}

/// What a source gives, of any object that stands on one.
fn given<S: Source + ?Sized>(source: &S) -> String
where
    S::Item: Debug,
{
    format!("{:?}", source.first())
}

/// What a deeper object gives, through each trait it stands on.
fn dug<S: Deeper + ?Sized>(source: &S) -> String
where
    S::Item: Debug,
{
    format!("{:?} {:?}", source.peeked(), source.deeper().first())
}

/// The first of what an object pairs, at any item.
fn split<T>(source: Box<dyn Paired<Item = T, Other = String>>) -> T {
    let (item, other) = source.paired().both();
    println!("split {other}");
    item
}

fn inherited_twice() {
    let deeper: &dyn Deeper<Item = u8> = &Counting(7);
    println!("deeper {:?} {}", deeper.peeked(), dug(deeper));
    println!(
        "deeper {} {}",
        deeper.deeper().relabeled(4).first(),
        given(deeper)
    );
    let source: &dyn Source<Item = u8> = deeper;
    println!("deeper {}", given(source));
    let pinned: Box<dyn Pinned> = Box::new(Counting(21));
    println!(
        "pinned {} {} {}",
        pinned.pinned(),
        pinned.again().first(),
        given(&*pinned)
    );
    println!("paired {}", split(Box::new(Counting(5))));
}

pub fn main() {
    inherited();
    inherited_twice();
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(3)), Box::new(Scaled(4u8, 5))];
    for shape in &shapes {
        let copy = shape.clone_box();
        println!("area {} {}", shape.area(), copy.clone_box().area());
    }

    let counted: Box<dyn Counted> = Box::new(vec!['a', 'b']);
    println!(
        "count {} {}",
        counted.count(),
        counted.again().again().count()
    );

    let mut even: Option<Box<dyn Even>> = Some(Box::new(Step(0)));
    while let Some(at) = even {
        let odd = at.next();
        print!("{} ", at.value());
        even = odd.and_then(|odd| {
            print!("{} ", odd.value());
            odd.next()
        });
    }
    println!();

    let nested: Box<dyn Nested<u8>> = Box::new(Layer(0));
    println!(
        "depth {} {:?}",
        nested.wrapped().wrapped().depth(),
        nested.wrapped().tagged(7)
    );

    let source: Box<dyn Source<Item = u8>> = Box::new(Counting(254));
    let rest = source.rest();
    println!(
        "source {} {} {}",
        source.first(),
        rest.first(),
        rest.rest().first()
    );

    let digits: Box<NoDrop<dyn Remaining>> = Box::new(NoDrop::new([1u8, 2, 3].into_iter()));
    let again = digits.clone_box();
    let longer = shortened(Box::new(NoDrop::new(vec![4u8, 5].into_iter())));
    println!(
        "remaining {} {} {}",
        digits.remaining(),
        again.remaining(),
        longer.remaining()
    );
}
