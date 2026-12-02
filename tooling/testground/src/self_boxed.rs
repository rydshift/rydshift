//! Covers: fixtures::self_boxed_objects.
//! Trait objects whose methods give objects of their own trait: a `clone_box` of a type, of a
//! generic type and of every type, two traits whose objects give each other, a generic trait
//! whose object gives one at its own argument, and an object that fixes an associated type at a
//! box of one. Then an object held in a struct through a `ManuallyDrop`, as syn's `NoDrop` holds
//! one, reached through the struct's generic `Deref` and boxed again where only the lifetime its
//! object is bounded by changes.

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

pub fn main() {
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
