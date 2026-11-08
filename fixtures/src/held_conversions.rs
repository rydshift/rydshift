//! The standard library's `From` of a value as what holds it, of a value as itself, and between
//! boxed slices and text and what they hold.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::task::Poll;

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
}

#[expect(
    clippy::useless_conversion,
    reason = "the fixture holds the standard library's `From<T> for T`"
)]
fn same<T: From<T>>(value: T) -> T {
    T::from(value)
}

pub fn main() {
    let boxed: Box<Point> = Box::from(Point { x: 1 });
    let shared: Rc<Point> = Rc::from(Point { x: 2 });
    let atomic_shared: Arc<String> = Arc::from(String::from("arc"));
    println!("{boxed:?} {shared:?} {atomic_shared}");
    let cell: Cell<i32> = Cell::from(3);
    let refcell: RefCell<Vec<i32>> = RefCell::from(vec![4]);
    let lock: Mutex<i32> = Mutex::from(5);
    let read_write: RwLock<i32> = RwLock::from(6);
    let counter: AtomicU64 = AtomicU64::from(7);
    println!(
        "{} {:?} {:?} {:?} {}",
        cell.get(),
        refcell.borrow(),
        lock.lock().map(|guard| *guard),
        read_write.read().map(|guard| *guard),
        counter.load(Ordering::Relaxed)
    );
    let optional: Option<Point> = Option::from(Point { x: 8 });
    let nested: Option<Option<i32>> = Some(9).into();
    let polled: Poll<i32> = Poll::from(10);
    println!("{optional:?} {nested:?} {polled:?}");
    println!("{:?} {}", same(Point { x: 11 }), same(String::from("same")));
    let text: Box<str> = Box::from("boxed text");
    let from_vector: Box<[i32]> = Box::from(vec![12, 13]);
    let from_array: Box<[i32]> = Box::from([14, 15]);
    println!("{text} {from_vector:?} {from_array:?}");
    let unboxed: Vec<i32> = Vec::from(from_vector);
    let bytes: Vec<u8> = Vec::from(String::from("hi"));
    let owned: String = String::from(text);
    println!("{unboxed:?} {bytes:?} {owned}");
}
