//! A box one function makes, another reads the address of, and a third opens: whatever each knows
//! of the types the others are instanced at, all hold it as the same box. Of a number, a struct, a
//! string, a row and a vector of a parameter; through a function named bare, a method's own type
//! parameter, and functions that box a type made of their parameter; changed in place, made a trait
//! object or a slice, given up as a raw pointer, made by `Box::from`, `clone` and `default`, and
//! swapped with another or put in its place through a `&mut`.

use std::fmt::{Debug, Write};
use std::ptr;

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn shift(&mut self) {
        self.x = self.x.wrapping_add(1);
    }
}

trait Shape: Debug {
    fn area(&self) -> i32;
    fn grow(&mut self);
}

impl Shape for Point {
    fn area(&self) -> i32 {
        self.x.wrapping_mul(self.y)
    }

    fn grow(&mut self) {
        self.y = self.y.wrapping_add(1);
    }
}

impl Shape for u32 {
    fn area(&self) -> i32 {
        i32::try_from(*self).unwrap_or(0)
    }

    fn grow(&mut self) {
        *self = self.wrapping_mul(2);
    }
}

/// Where what the box holds lies, read by generic code.
#[expect(
    clippy::borrowed_box,
    reason = "the box itself is what is handed on, read where it lies"
)]
fn lies<Held>(boxed: &Box<Held>) -> usize {
    ptr::from_ref(&**boxed).addr()
}

/// Boxes a value, and reads no address.
fn made<Held>(held: Held) -> Box<Held> {
    Box::new(held)
}

/// Takes what a box holds out of it, and reads no address.
fn opened<Held>(boxed: Box<Held>) -> Held {
    *boxed
}

/// Changes what a box holds, and reads no address.
fn replaced<Held>(boxed: &mut Box<Held>, with: Held) -> Held {
    std::mem::replace(&mut **boxed, with)
}

/// What is measured, a box of anything that is included.
trait Measured {
    fn measure(&self) -> i32;
    fn lies(&self) -> usize;
}

impl Measured for Point {
    fn measure(&self) -> i32 {
        self.x.wrapping_add(self.y)
    }

    fn lies(&self) -> usize {
        ptr::from_ref(self).addr()
    }
}

impl Measured for u32 {
    fn measure(&self) -> i32 {
        i32::try_from(*self).unwrap_or(0)
    }

    fn lies(&self) -> usize {
        ptr::from_ref(self).addr()
    }
}

impl Measured for [u32] {
    fn measure(&self) -> i32 {
        self.iter().map(Measured::measure).sum()
    }

    fn lies(&self) -> usize {
        self.as_ptr().addr()
    }
}

/// The box of a sized value or an unsized one, which lies where its value does.
impl<Held: Measured + ?Sized> Measured for Box<Held> {
    fn measure(&self) -> i32 {
        (**self).measure().wrapping_mul(10)
    }

    fn lies(&self) -> usize {
        ptr::from_ref::<Held>(&**self).cast::<()>().addr()
    }
}

/// Hands a box on, of a sized value or an unsized one.
fn handed<Held: Measured + ?Sized>(boxed: Box<Held>) -> (i32, bool, Box<Held>) {
    let agrees = boxed.lies() == (*boxed).lies();
    (boxed.measure(), agrees, boxed)
}

/// Whether a box given on lies where it did.
fn kept<Held>(boxed: Box<Held>) -> (bool, Box<Held>) {
    let before = lies(&boxed);
    let moved = boxed;
    (lies(&moved) == before, moved)
}

struct Keeper {
    met: usize,
}

impl Keeper {
    /// A type parameter of the method's own.
    fn keep<Held>(&mut self, boxed: Box<Held>) -> Box<Held> {
        self.met = self.met.wrapping_add(usize::from(lies(&boxed) != 0));
        boxed
    }
}

/// Boxes a value, and an option of it where another function boxes that.
fn nested<Held: Debug>(held: Held) -> String {
    let boxed = Box::new(held);
    let lying = lies(&boxed) != 0;
    format!("{lying} {}", inner(Some(opened(boxed))))
}

fn inner<Held: Debug>(held: Held) -> String {
    format!("{:?} {:?}", made(Some(1_u8)), made(held))
}

/// A box of a vector of the parameter, which another function takes as a box of its own.
fn listed<Held>(held: Held) -> Box<Vec<Held>> {
    let (_, boxed) = kept(Box::new(vec![held]));
    boxed
}

/// Puts `with` where `boxed` is held: whether what is held there lies where `with` did.
fn put<Held>(boxed: &mut Box<Held>, with: Box<Held>) -> bool {
    let at = lies(&with);
    *boxed = with;
    lies(boxed) == at
}

/// Boxes that change places, each taking where it lies with it.
fn moved() {
    let (mut near, mut far) = (Box::new(Point { x: 1, y: 2 }), Box::new(Point { x: 3, y: 4 }));
    let (near_at, far_at) = (lies(&near), lies(&far));
    std::mem::swap(&mut near, &mut far);
    println!(
        "swapped {near:?} {far:?} {} {}",
        lies(&near) == far_at,
        lies(&far) == near_at
    );
    println!("put {} {near:?}", put(&mut near, far));
    let mut boxes = vec![Box::new(Point { x: 5, y: 5 }), near];
    if let Some(first) = boxes.first_mut() {
        println!("put {} {first:?}", put(first, Box::new(Point { x: 6, y: 7 })));
    }
    for boxed in &mut boxes {
        boxed.shift();
        **boxed = Point { x: boxed.x, y: 0 };
    }
    println!("boxes {boxes:?}");
    let mut number = Box::new(1_u8);
    println!("put {} {number}", put(&mut number, Box::new(2)));
}

pub fn main() {
    moved();
    let (same, number) = kept(made(7_u32));
    println!("number {same} {number}");
    println!("opened {}", opened(number));
    let (same, mut point) = kept(made(Point { x: 2, y: 3 }));
    point.shift();
    point.y = 9;
    let old = replaced(&mut point, Point { x: 5, y: 6 });
    println!("point {same} {old:?} {point:?} {}", point.area());
    let mut flag = Box::new(true);
    let old = replaced(&mut flag, false);
    println!(
        "flag {old} {flag} {}",
        lies(&flag) == ptr::from_ref(&*flag).addr()
    );
    let named: fn(Box<char>) -> (bool, Box<char>) = kept;
    let (same, letter) = named(Box::new('r'));
    println!("named {same} {letter}");
    let mut keeper = Keeper { met: 0 };
    let byte = keeper.keep(Box::new(8_u8));
    let text = keeper.keep(Box::new(String::from("kept")));
    println!("keeper {byte} {text} {}", keeper.met);
    println!("nested {} {}", nested(1_u16), nested(Point { x: 1, y: 1 }));
    let list = listed(4_i64);
    println!("listed {list:?} {}", list.len());
    let from: Box<u32> = Box::from(11);
    let copied = from.clone();
    println!(
        "from {from} {} {}",
        from == copied,
        lies(&from) == lies(&copied)
    );
    let empty: Box<u32> = Box::default();
    println!("default {}", opened(empty));
    let mut written = Box::new(String::new());
    let wrote = write!(written, "{}-{}", 1, 2).is_ok();
    println!("written {wrote} {written}");
    println!("written kept {}", kept(written).0);
    let point = made(Point { x: 3, y: 4 });
    let at = lies(&point);
    let mut shape: Box<dyn Shape> = point;
    shape.grow();
    println!(
        "shape {} {} {shape:?}",
        shape.area(),
        ptr::from_ref(&*shape).addr() == at
    );
    let number = made(21_u32);
    let at = lies(&number);
    let mut shape: Box<dyn Shape> = number;
    shape.grow();
    println!(
        "shape {} {} {shape:?}",
        shape.area(),
        ptr::from_ref(&*shape).addr() == at
    );
    let row = made([1_u32, 2, 3]);
    let at = lies(&row);
    let slice: Box<[u32]> = row;
    println!("slice {slice:?} {}", slice.as_ptr().addr() == at);
    let raw = Box::into_raw(made(Point { x: 8, y: 8 }));
    let at = raw.addr();
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("raw {} {:?}", lies(&back) == at, opened(back));
    let (measure, agrees, number) = handed(Box::new(6_u32));
    println!("measured number {measure} {agrees} {number}");
    let (measure, agrees, point) = handed(Box::new(Point { x: 1, y: 6 }));
    println!("measured point {measure} {agrees} {point:?}");
    let object: Box<dyn Measured> = number;
    let (measure, agrees, object) = handed(object);
    println!("measured object {measure} {agrees} {}", object.measure());
    let object: Box<dyn Measured> = point;
    let (measure, agrees, object) = handed(object);
    println!("measured object {measure} {agrees} {}", object.measure());
    let (measure, agrees, slice) = handed(vec![1_u32, 2, 3].into_boxed_slice());
    println!("measured slice {measure} {agrees} {slice:?}");
}
