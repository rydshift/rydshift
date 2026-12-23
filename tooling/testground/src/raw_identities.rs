//! Covers: fixtures_addresses::raw_objects.
//! Raw pointers at objects every back end holds by identity, and at values: compared, hashed,
//! ordered and written by `{:p}` by the address of a vector, erased to `*const ()`, held by an
//! `AtomicPtr`, given by `Rc::into_raw`, null, and read and written through where they point at
//! an integer, a struct or a part of a tuple.

use std::collections::HashSet;
use std::ptr;
use std::rc::Rc;
use std::sync::atomic::{AtomicPtr, Ordering};

struct Point {
    x: i32,
    y: i32,
}

fn compared() {
    let first = vec![1, 2];
    let second = vec![1, 2];
    let at_first: *const Vec<i32> = &first;
    let again = &raw const first;
    let at_second = &raw const second;
    println!(
        "same {} {}",
        ptr::eq(at_first, again),
        ptr::eq(&first, &second)
    );
    println!(
        "addresses {} {}",
        at_first.addr() == again.addr(),
        at_first.addr() == at_second.addr()
    );
    println!(
        "erased {} {}",
        ptr::eq(at_first as *const (), again as *const ()),
        ptr::addr_eq(at_first, at_second)
    );
    println!("ordered {:?} {}", at_first.cmp(&again), at_first <= again);
    let seen: HashSet<*const Vec<i32>> = [at_first, again, at_second].into_iter().collect();
    println!("distinct {}", seen.len());
    let shown = format!("{at_first:p}");
    println!(
        "shown {} {}",
        shown.starts_with("0x"),
        shown == format!("{:p}", &first)
    );
}

fn nulls() {
    let none: *const Vec<u8> = ptr::null();
    let none_mut: *mut Vec<i32> = ptr::null_mut();
    println!(
        "null {} {} {}",
        none.is_null(),
        none_mut.is_null(),
        none.addr()
    );
    println!("{none:p} {none_mut:?} {none_mut:#p}");
    // SAFETY: a null pointer is no reference, which `as_ref` gives as `None`.
    println!(
        "as_ref {:?}",
        unsafe { none.as_ref() }.map(|bytes| bytes.len())
    );
    let count: *const i32 = ptr::null();
    // SAFETY: a null pointer is no reference, which `as_ref` gives as `None`.
    println!("count {:?}", unsafe { count.as_ref() });
}

fn through() {
    let mut point = Point { x: 3, y: 4 };
    let at: *mut Point = &raw mut point;
    // SAFETY: `at` points at `point`, which nothing else borrows while it is written.
    unsafe {
        (*at).x += 10;
    }
    let read: *const Point = at;
    // SAFETY: `read` points at `point`, which is alive.
    println!("through {} {}", unsafe { (*read).x }, point.y);
    let mut count = 5;
    let counted = &raw mut count;
    // SAFETY: `counted` points at `count`, which nothing else borrows while it is written.
    unsafe {
        *counted += 1;
        *counted *= 2;
    }
    println!("count {count}");
    // SAFETY: `read` points at `point`, which is alive.
    println!(
        "as_ref {:?}",
        unsafe { read.as_ref() }.map(|point| point.x * point.y)
    );
    let mut items = vec![1];
    let held = &raw mut items;
    // SAFETY: `held` points at `items`, which nothing else borrows while it is written.
    let length = unsafe {
        (*held).push(2);
        (*held).len()
    };
    println!("items {length} {:?}", items);
}

fn places() {
    let mut count = 1;
    let written = &raw mut count;
    let read = written as *const i32;
    // SAFETY: `written` points at `count`, and `read` is made of it.
    unsafe {
        *written = 7;
    }
    // SAFETY: `read` points at `count`, which is alive.
    println!("places {} {count}", unsafe { *read });
    let fixed = 3;
    let at = &raw const fixed;
    // SAFETY: `at` points at `fixed`, which is alive.
    println!("fixed {} {:?}", unsafe { *at }, unsafe { at.as_ref() });
    let mut pair = (1, 2);
    let first = &raw mut pair.0;
    // SAFETY: `first` points at a field of `pair`, which nothing else borrows.
    unsafe {
        *first += 3;
    }
    println!("part {} {}", pair.0, pair.1);
}

fn shared() {
    let mut first = vec![7];
    let mut second = vec![8, 8];
    let held = AtomicPtr::new(&raw mut first);
    let previous = held.swap(&raw mut second, Ordering::AcqRel);
    // SAFETY: `previous` points at `first`, which is alive.
    println!("swapped {:?}", unsafe { &*previous });
    let refused = held.compare_exchange(
        &raw mut first,
        ptr::null_mut(),
        Ordering::AcqRel,
        Ordering::Acquire,
    );
    println!("refused {}", refused.is_err());
    let taken = held.compare_exchange(
        &raw mut second,
        ptr::null_mut(),
        Ordering::AcqRel,
        Ordering::Acquire,
    );
    println!("taken {}", taken.is_ok());
    println!(
        "cleared {} {held:?}",
        held.load(Ordering::Acquire).is_null()
    );
    let raw = Rc::into_raw(Rc::new(vec![9, 9, 9]));
    // SAFETY: `raw` points at the value of an `Rc` that is never released.
    println!("rc {}", unsafe { (*raw).len() });
}

pub fn main() {
    compared();
    nulls();
    through();
    places();
    shared();
}
