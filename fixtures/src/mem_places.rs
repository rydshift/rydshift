//! `std::mem` on places: `replace`, `take` and `swap` of values, of a struct, and of a vector,
//! a string and a box, which hold what they own, through mutable references; an assignment
//! through one, which changes what the caller holds; `forget`, after which a value is never
//! dropped; and `drop`, which drops one where the call is.

use std::cell::{Cell, RefCell};
use std::collections::BinaryHeap;
use std::mem;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, RwLock};

#[derive(Debug, Default, Clone, PartialEq)]
struct Pair {
    left: i32,
    right: i32,
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn reset(count: &mut u32) -> u32 {
    mem::replace(count, 0)
}

fn set(text: &mut String, values: &mut Vec<i32>, boxed: &mut Box<i32>, replacement: Box<i32>) {
    *text = String::from("set");
    *values = vec![4, 5];
    *boxed = replacement;
}

fn swap_ends(pair: &mut Pair) {
    mem::swap(&mut pair.left, &mut pair.right);
}

async fn numbered(value: u8) -> u8 {
    value
}

pub fn main() {
    let mut count = 7;
    let old = reset(&mut count);
    println!("{} {}", old, count);

    let mut pair = Pair { left: 1, right: 2 };
    swap_ends(&mut pair);
    let taken = mem::take(&mut pair);
    println!("{:?} {:?}", taken, pair);

    let mut first = Pair { left: 3, right: 4 };
    let mut second = Pair::default();
    mem::swap(&mut first, &mut second);
    println!("{:?} {:?}", first, second);

    let mut values = vec![1, 2, 3];
    let previous = mem::replace(&mut values, vec![9]);
    values.push(10);
    println!("{:?} {:?}", previous, values);
    let emptied = mem::take(&mut values);
    println!("{:?} {:?} {}", emptied, values, values.is_empty());

    let mut other = vec![5];
    let mut more = vec![6, 7];
    mem::swap(&mut other, &mut more);
    println!("{:?} {:?}", other, more);

    let mut text = String::from("before");
    let was = mem::replace(&mut text, String::from("after"));
    text.push('!');
    text += "?";
    let suffix = String::from("…");
    text += &suffix;
    println!("{} {}", was, text);
    let mut left = String::from("l");
    let mut right = String::from("r");
    mem::swap(&mut left, &mut right);
    println!("{} {}", left, right);
    let taken_text = mem::take(&mut left);
    println!("{:?} {:?}", taken_text, left);

    let mut boxed = Box::new(1);
    let unboxed = mem::replace(&mut boxed, Box::new(2));
    println!("{} {}", unboxed, boxed);

    let mut assigned_text = String::from("unset");
    let mut assigned_values = vec![1];
    let mut assigned_box = Box::new(0);
    set(
        &mut assigned_text,
        &mut assigned_values,
        &mut assigned_box,
        Box::new(6),
    );
    println!("{} {:?} {}", assigned_text, assigned_values, assigned_box);

    let mut cell = Cell::new(String::from("old cell"));
    let cell_ref = &mut cell;
    *cell_ref = Cell::new(String::from("new cell"));
    println!("{}", cell.into_inner());

    let mut ref_cell = RefCell::new(String::from("old ref cell"));
    let ref_cell_ref = &mut ref_cell;
    *ref_cell_ref = RefCell::new(String::from("new ref cell"));
    println!("{}", ref_cell.into_inner());

    let old_rc = Rc::new(String::from("old rc"));
    let retained_rc = Rc::clone(&old_rc);
    let mut rc = old_rc;
    let rc_ref = &mut rc;
    *rc_ref = Rc::new(String::from("new rc"));
    println!("{} {}", retained_rc, rc);

    let mut mutex = Mutex::new(String::from("old mutex"));
    let mutex_ref = &mut mutex;
    *mutex_ref = Mutex::new(String::from("new mutex"));
    match mutex.into_inner() {
        Ok(value) => println!("{value}"),
        Err(poisoned) => println!("{}", poisoned.into_inner()),
    }

    let mut lock = RwLock::new(String::from("old lock"));
    let lock_ref = &mut lock;
    *lock_ref = RwLock::new(String::from("new lock"));
    match lock.read() {
        Ok(value) => println!("{}", *value),
        Err(poisoned) => println!("{}", *poisoned.into_inner()),
    }

    let mut atomic = AtomicU32::new(1);
    let atomic_ref = &mut atomic;
    *atomic_ref = AtomicU32::new(2);
    println!("{}", atomic.load(Ordering::Relaxed));

    let mut first_heap = BinaryHeap::from([1, 3]);
    let mut second_heap = BinaryHeap::from([2, 4]);
    if let (Some(mut first), Some(second)) = (first_heap.peek_mut(), second_heap.peek_mut()) {
        let first_ref = &mut first;
        *first_ref = second;
        *first = 9;
    }
    println!(
        "{:?} {:?}",
        first_heap.into_sorted_vec(),
        second_heap.into_sorted_vec()
    );

    let mut future = numbered(1);
    let future_ref = &mut future;
    *future_ref = numbered(2);
    let _future = future;

    mem::forget(Noisy("forgotten"));
    let dropped = Noisy("dropped");
    println!("before drop");
    drop(dropped);
    println!("after drop");
    drop(values);
    println!("main ends");
}
