//! Covers: fixtures::type_names, fixtures::pin_maps, fixtures::manual_drops.
//! `type_name` and `type_name_of_val` of types named in full and of generic code's parameters;
//! a pin's `map_unchecked` and `map_unchecked_mut`, and the locations of what they call; and
//! `ManuallyDrop::drop` and `ManuallyDrop::take`, in place and in a `Drop` impl.

use std::any::{type_name, type_name_of_val};
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::mem::ManuallyDrop;
use std::panic::Location;
use std::pin::Pin;
use std::rc::Rc;

struct Point<T> {
    x: T,
    y: T,
}

enum Shape {
    Circle(f64),
    Square(f64),
}

fn generic<T>() -> &'static str {
    type_name::<T>()
}

fn of_value<T: ?Sized>(value: &T) -> &'static str {
    type_name_of_val(value)
}

fn nested<T>() -> String {
    format!("{} in {}", type_name::<T>(), type_name::<Vec<T>>())
}

fn counted() -> u32 {
    println!("evaluated");
    3
}

fn names() {
    println!("{}", type_name::<u8>());
    println!("{}", type_name::<str>());
    println!("{}", type_name::<&'static [i64]>());
    println!("{}", type_name::<(bool, char)>());
    println!("{}", type_name::<[u16; 4]>());
    println!("{}", type_name::<Point<f32>>());
    println!("{}", type_name::<Shape>());
    println!("{}", type_name::<HashMap<String, Vec<Option<u8>>>>());
    println!("{}", type_name::<dyn Debug + Send>());
    println!("{}", type_name::<fn(i32) -> bool>());
    println!("{}", generic::<Point<u64>>());
    println!("{}", generic::<&mut Shape>());
    println!("{}", nested::<Option<String>>());
    let text = "hi";
    println!("{}", type_name_of_val(text));
    println!("{}", type_name_of_val(&text));
    println!("{}", of_value(&[1_u8, 2, 3][..]));
    let point = Point { x: 1, y: 2 };
    println!("{} {} {}", of_value(&point), point.x, point.y);
    let shapes = [Shape::Circle(1.5), Shape::Square(2.0)];
    for shape in &shapes {
        match shape {
            Shape::Circle(radius) => println!("{} {radius}", of_value(shape)),
            Shape::Square(side) => println!("{} {side}", of_value(shape)),
        }
    }
    let closure = |value: u8| value + 1;
    println!("{} {}", type_name_of_val(&closure), closure(1));
    println!("{}", type_name_of_val(&counted()));
}

struct Pair {
    left: u32,
    right: String,
}

fn project<T, U: ?Sized>(pinned: Pin<&T>, field: impl FnOnce(&T) -> &U) -> Pin<&U> {
    // SAFETY: what the closure gives is part of the pinned value, which never moves.
    unsafe { pinned.map_unchecked(field) }
}

#[track_caller]
fn tracked_left(pair: &Pair) -> &u32 {
    println!("item at {}", Location::caller());
    &pair.left
}

fn pins() {
    let mut pair = Pair {
        left: 4,
        right: String::from("pinned"),
    };
    // SAFETY: the field is never moved out of the pair, which is never moved while pinned.
    let right: Pin<&String> = unsafe { Pin::new(&pair).map_unchecked(|pair| &pair.right) };
    println!("right {}", right.get_ref());
    // SAFETY: as above.
    let mut left = unsafe { Pin::new(&mut pair).map_unchecked_mut(|pair| &mut pair.left) };
    *left.as_mut().get_mut() += 3;
    println!("left {}", pair.left);
    let text: Pin<&str> = project(Pin::new(&pair), |pair| pair.right.as_str());
    println!("text {}", text.get_ref());
    let shown: Pin<&dyn Display> = project(Pin::new(&pair), |pair| &pair.left as &dyn Display);
    println!("shown {}", shown.get_ref());
    // SAFETY: as above.
    let located = unsafe {
        Pin::new(&pair).map_unchecked(
            #[track_caller]
            |pair: &Pair| {
                println!("closure at {}", Location::caller());
                &pair.left
            },
        )
    };
    println!("located {}", located.get_ref());
    // SAFETY: as above.
    let mut written = unsafe {
        Pin::new(&mut pair).map_unchecked_mut(
            #[track_caller]
            |pair: &mut Pair| {
                println!("mutable closure at {}", Location::caller());
                &mut pair.right
            },
        )
    };
    written.as_mut().get_mut().push_str(" twice");
    println!("written {}", pair.right);
    // SAFETY: as above.
    let item = unsafe { Pin::new(&pair).map_unchecked(tracked_left) };
    println!("item {}", item.get_ref());
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Ordered {
    first: ManuallyDrop<Noisy>,
    second: ManuallyDrop<Noisy>,
    kept: Noisy,
}

impl Drop for Ordered {
    fn drop(&mut self) {
        println!("ordering beside {}", self.kept.0);
        // SAFETY: each field is dropped or taken once, here, and never read after.
        unsafe { ManuallyDrop::drop(&mut self.second) };
        // SAFETY: as above.
        let first = unsafe { ManuallyDrop::take(&mut self.first) };
        println!("took {}", first.0);
    }
}

fn release<T>(slot: &mut ManuallyDrop<T>) {
    // SAFETY: every caller drops the slot once and never reads it after.
    unsafe { ManuallyDrop::drop(slot) };
}

fn drops() {
    let mut slot = ManuallyDrop::new(Noisy("slot"));
    println!("before");
    // SAFETY: the slot is never read after.
    unsafe { ManuallyDrop::drop(&mut slot) };
    println!("after");
    let mut vector = ManuallyDrop::new(vec![Noisy("a"), Noisy("b")]);
    // SAFETY: as above.
    unsafe { ManuallyDrop::drop(&mut vector) };
    let ordered = Ordered {
        first: ManuallyDrop::new(Noisy("first")),
        second: ManuallyDrop::new(Noisy("second")),
        kept: Noisy("kept"),
    };
    drop(ordered);
    let mut taken = ManuallyDrop::new(String::from("taken"));
    // SAFETY: as above.
    let owned = unsafe { ManuallyDrop::take(&mut taken) };
    println!("{owned}");
    let mut generic = ManuallyDrop::new(Noisy("generic"));
    release(&mut generic);
    let shared = Rc::new(5);
    let mut extra = ManuallyDrop::new(Rc::clone(&shared));
    println!("counted {}", Rc::strong_count(&shared));
    release(&mut extra);
    println!("counted {}", Rc::strong_count(&shared));
    let never = ManuallyDrop::new(Noisy("never"));
    println!("kept {}", never.0);
}

pub fn main() {
    names();
    pins();
    drops();
}
