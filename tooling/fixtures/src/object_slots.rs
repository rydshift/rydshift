//! A place that holds a reference to a trait object, borrowed and given another: through `&mut &dyn
//! Trait` and `&mut &mut dyn Trait`, by generic code, and a method called through each borrow; a
//! trait object a macro's own code makes; and what a boxed object is lent as wherever a `&mut
//! *boxed` stands, in a `let`, a tuple, an array, a struct, a branch, a block and a generic call.
//! The box drops the object, once.

use std::any::Any;
use std::fmt::{Debug, Write};

macro_rules! object {
    ($value:expr) => {
        &$value as &dyn Debug
    };
}

trait Shape {
    fn area(&self) -> u32;

    fn grow(&mut self) -> u32;
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn grow(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Holder<'lent, T: ?Sized> {
    item: &'lent mut T,
    count: u32,
}

fn boxed(side: u32) -> Box<dyn Shape> {
    Box::new(Square(side))
}

fn pointed<'shape>(slot: &mut &'shape dyn Shape, other: &'shape dyn Shape) {
    *slot = other;
}

fn lent<'shape>(slot: &mut &'shape mut dyn Shape, other: &'shape mut dyn Shape) {
    slot.grow();
    *slot = other;
    slot.grow();
}

fn replaced<T>(slot: &mut T, other: T) -> T {
    std::mem::replace(slot, other)
}

fn called(slot: &mut &mut dyn FnMut(u32) -> u32) -> u32 {
    slot(1) + (*slot)(2) + (**slot)(3)
}

fn same<T>(value: T) -> T {
    value
}

fn inner(shape: &mut Box<dyn Shape>) -> &mut dyn Shape {
    &mut **shape
}

fn slots() {
    let (square, other) = (Square(3), Square(2));
    let mut held: &dyn Shape = &square;
    println!("{}", held.area());
    pointed(&mut held, &other);
    println!("{}", held.area());
    let before = replaced(&mut held, &square);
    println!("{} {}", before.area(), held.area());
    let (mut one, mut two) = (Square(10), Square(20));
    let mut held: &mut dyn Shape = &mut one;
    lent(&mut held, &mut two);
    let again = &mut held;
    println!("{}", again.grow());
    let deeper = &mut &mut held;
    println!("{}", deeper.grow());
    println!("{} {}", one.area(), two.area());
}

fn standard() {
    let mut total = 0;
    let mut adds = |item: u32| {
        total += item;
        total
    };
    let mut held: &mut dyn FnMut(u32) -> u32 = &mut adds;
    println!("{} {}", called(&mut held), held(5));
    let mut text = String::new();
    let mut written: &mut dyn Write = &mut text;
    println!("{:?}", (&mut written).write_str("ab"));
    println!("{:?} {text}", write!(written, "{}", 5));
    let mut any: &dyn Any = &3;
    let slot = &mut any;
    *slot = &"text";
    println!("{:?}", any.downcast_ref::<&str>());
}

fn bound() {
    let mut first = boxed(100);
    let borrowed = &mut *first;
    println!("{}", borrowed.grow());
    let mut second = boxed(200);
    let mut borrowed = &mut *second;
    println!("{}", borrowed.grow());
    borrowed = &mut *first;
    println!("{}", borrowed.grow());
    let typed: &mut dyn Shape = &mut *second;
    println!("{}", typed.grow());
    let reborrowed = &*second;
    let again = &reborrowed;
    println!("{}", again.area());
    let moved = &mut *first;
    let mut grow = move || moved.grow();
    println!("{} {}", grow(), grow());
}

#[expect(
    clippy::single_element_loop,
    reason = "an array holds the reborrowed object"
)]
#[expect(
    clippy::vec_init_then_push,
    reason = "a vector is pushed the reborrowed object"
)]
#[expect(
    clippy::needless_borrow,
    reason = "the receiver is a reborrow written out"
)]
fn held() {
    let mut shape = boxed(300);
    let pair = (&mut *shape, 1);
    println!("{} {}", pair.0.grow(), pair.1);
    let (first, second) = (&mut *shape, 2);
    println!("{} {second}", first.grow());
    let mut optional = Some(&mut *shape);
    println!("{:?}", optional.as_mut().map(|shape| shape.grow()));
    for each in [&mut *shape] {
        println!("{}", each.grow());
    }
    let holder = Holder {
        item: &mut *shape,
        count: 1,
    };
    println!("{} {}", holder.item.grow(), holder.count);
    let mut shapes: Vec<&mut dyn Shape> = Vec::new();
    shapes.push(&mut *shape);
    println!("{:?}", shapes.first_mut().map(|shape| shape.grow()));
    println!("{}", same(&mut *shape).grow());
    println!("{}", (&mut *shape).grow());
    println!("{}", inner(&mut shape).grow());
}

fn chosen(which: bool) {
    let (mut one, mut two) = (boxed(400), boxed(500));
    let picked = if which { &mut *one } else { &mut *two };
    println!("{}", picked.grow());
    let matched = match which {
        true => &mut *one,
        false => &mut *two,
    };
    println!("{}", matched.grow());
    let blocked = { &mut *one };
    println!("{}", blocked.grow());
}

/// A macro's own coercion to a standard trait object, held, formatted and kept in a list.
fn expanded() {
    let seven = object!(7);
    println!("{seven:?} {:?}", object!("text"));
    let held = [object!('c'), seven, object!(Some(1.5))];
    println!("{held:?}");
    let (first, second) = (object!(2), 3);
    println!("{first:?} {second}");
}

pub fn main() {
    slots();
    standard();
    expanded();
    bound();
    held();
    chosen(true);
    chosen(false);
}
