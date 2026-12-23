//! Covers: fixtures_addresses::raw_pointers.
//! Raw pointers at whole values: made of references and null, compared by address, erased to
//! `*const ()`, read and written through, written by `{:p}` and `Debug` where null, hashed and
//! ordered, held by an `AtomicPtr`, given by `Arc::into_raw` and taken back by `from_raw`, made
//! thin from a pointer to a trait object, and made of the place of a value, which reads what is
//! written there later; and at values held by value, each at where its variable lies and a part
//! at its offset there.

use std::cell::RefCell;
use std::collections::HashSet;
use std::ptr;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::sync::atomic::{AtomicPtr, Ordering};

struct Point {
    x: i32,
    y: i32,
}

trait Shape {
    fn area(&self) -> i32;
}

impl Shape for Point {
    fn area(&self) -> i32 {
        self.x * self.y
    }
}

impl Shape for u32 {
    fn area(&self) -> i32 {
        i32::try_from(*self).unwrap_or(i32::MAX)
    }
}

#[derive(Debug)]
#[expect(
    dead_code,
    reason = "the fields are read only by the derived `Debug` the fixture writes"
)]
struct Link {
    next: *const Point,
    label: &'static str,
}

fn compared() {
    let first = Point { x: 1, y: 2 };
    let second = Point { x: 1, y: 2 };
    let at_first: *const Point = &first;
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
    let seen: HashSet<*const Point> = [at_first, again, at_second].into_iter().collect();
    println!("distinct {}", seen.len());
}

fn nulls() {
    let none: *const Point = ptr::null();
    let none_mut: *mut Point = ptr::null_mut();
    println!(
        "null {} {} {}",
        none.is_null(),
        none_mut.is_null(),
        none.addr()
    );
    println!("{none:p} {none_mut:?}");
    println!(
        "{:?}",
        Link {
            next: none,
            label: "end"
        }
    );
    // SAFETY: a null pointer is no reference, which `as_ref` gives as `None`.
    println!("as_ref {:?}", unsafe { none.as_ref() }.map(|point| point.x));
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
        unsafe { read.as_ref() }.map(|point| point.area())
    );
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

fn objects() {
    let point = Point { x: 2, y: 5 };
    let shape: &dyn Shape = &point;
    let fat: *const dyn Shape = shape;
    let thin = fat as *const ();
    println!("thin {}", ptr::eq(thin, &raw const point as *const ()));
    // SAFETY: `fat` points at `point`, which is alive.
    println!("area {}", unsafe { (*fat).area() });
    let other: *const dyn Shape = &point;
    println!("fat {}", ptr::addr_eq(fat, other));
}

fn shared() {
    let mut first = Point { x: 7, y: 1 };
    let mut second = Point { x: 8, y: 1 };
    let held = AtomicPtr::new(&raw mut first);
    let previous = held.swap(&raw mut second, Ordering::AcqRel);
    // SAFETY: `previous` points at `first`, which is alive.
    println!("swapped {}", unsafe { (*previous).x });
    let exchanged = held.compare_exchange(
        &raw mut first,
        ptr::null_mut(),
        Ordering::AcqRel,
        Ordering::Acquire,
    );
    println!("refused {}", exchanged.is_err());
    held.store(ptr::null_mut(), Ordering::Release);
    println!(
        "cleared {} {held:?}",
        held.load(Ordering::Acquire).is_null()
    );
    let raw = Arc::into_raw(Arc::new(Point { x: 9, y: 9 }));
    // SAFETY: `raw` points at the value of an `Arc` that is never released.
    println!("arc {}", unsafe { (*raw).area() });
}

fn by_value() {
    let first = 1_u32;
    let second = 1_u32;
    let at_first = &raw const first;
    let shared: &u32 = &first;
    println!(
        "values {} {} {}",
        ptr::eq(at_first, &first),
        ptr::eq(&first, &second),
        ptr::eq(shared, at_first)
    );
    let pair = (1_u8, 2_u32);
    let whole = (&raw const pair).addr();
    let wide = (&raw const pair.1).addr();
    let narrow = (&raw const pair.0).addr();
    println!(
        "offsets {} {}",
        wide.abs_diff(whole),
        narrow.abs_diff(whole)
    );
    let mut count = 4_i64;
    let written = &raw mut count;
    let read: *const i64 = &count;
    // SAFETY: `written` points at `count`, which nothing else borrows while it is written.
    unsafe {
        *written += 1;
    }
    println!("written {} {count}", ptr::eq(written, read));
    let shown: &dyn Shape = &first;
    let again: &dyn Shape = &first;
    let other: &dyn Shape = &second;
    let erased = shown as *const dyn Shape as *const ();
    println!(
        "objects {} {} {} {}",
        ptr::addr_eq(shown, again),
        ptr::addr_eq(shown, other),
        ptr::eq(erased, at_first as *const ()),
        shown.area()
    );
    let counted = Rc::new(6_u16);
    let raw = Rc::into_raw(Rc::clone(&counted));
    let again = Rc::into_raw(Rc::clone(&counted));
    println!("counted {}", ptr::eq(raw, again));
    // SAFETY: `raw` and `again` were each given by `into_raw` of a clone of `counted`, each
    // released once here.
    unsafe {
        drop(Rc::from_raw(raw));
        drop(Rc::from_raw(again));
    }
}

struct Told(&'static str);

impl Shape for Told {
    fn area(&self) -> i32 {
        i32::try_from(self.0.len()).unwrap_or(i32::MAX)
    }
}

impl Drop for Told {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn counted() {
    let first = Rc::new(Told("first"));
    let raw = Rc::into_raw(Rc::clone(&first));
    println!("given {}", Rc::strong_count(&first));
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let back = unsafe { Rc::from_raw(raw) };
    println!("taken {} {}", Rc::ptr_eq(&first, &back), back.0);
    drop(first);
    println!("left {}", Rc::strong_count(&back));
    drop(back);
    let shape: Rc<dyn Shape> = Rc::new(Told("shape"));
    let again = Rc::clone(&shape);
    let raw = Rc::into_raw(shape);
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let shape = unsafe { Rc::from_raw(raw) };
    println!("object {} {}", shape.area(), Rc::strong_count(&again));
    drop(again);
    drop(shape);
    let number = Arc::new(6_u16);
    let raw = Arc::into_raw(Arc::clone(&number));
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let number_back = unsafe { Arc::from_raw(raw) };
    println!(
        "number {number_back} {}",
        Arc::ptr_eq(&number, &number_back)
    );
}

fn reshaped() {
    let shape = Rc::new(Told("reshaped"));
    let thin = Rc::into_raw(Rc::clone(&shape));
    let raw: *const dyn Shape = thin;
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let object: Rc<dyn Shape> = unsafe { Rc::from_raw(raw) };
    println!("reshaped {} {}", object.area(), Rc::strong_count(&shape));
    drop(shape);
    drop(object);
    let told = Rc::new(Told("upgraded"));
    let downgraded = Rc::downgrade(&told);
    let weak: Weak<dyn Shape> = downgraded;
    let upgraded = weak.upgrade();
    drop(told);
    println!("upgraded {:?}", upgraded.map(|shape| shape.area()));
    let numbers: Rc<[i32]> = Rc::from(vec![1, 2, 3]);
    let raw = Rc::into_raw(Rc::clone(&numbers));
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let numbers_back = unsafe { Rc::from_raw(raw) };
    println!("slice {numbers_back:?} {}", Rc::strong_count(&numbers));
    let text: Rc<str> = Rc::from("told");
    let raw = Rc::into_raw(Rc::clone(&text));
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let text_back = unsafe { Rc::from_raw(raw) };
    println!("text {text_back} {}", Rc::strong_count(&text));
    let cell = Rc::new(RefCell::new(4));
    let raw = Rc::into_raw(Rc::clone(&cell));
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let cell_back = unsafe { Rc::from_raw(raw) };
    *cell_back.borrow_mut() += 1;
    println!("cell {} {}", cell.borrow(), Rc::ptr_eq(&cell, &cell_back));
    let called: Rc<dyn Fn(i32) -> i32> = Rc::new(|given| given * 2);
    let raw = Rc::into_raw(Rc::clone(&called));
    // SAFETY: `raw` was given by `into_raw`, and is taken back once.
    let called_back = unsafe { Rc::from_raw(raw) };
    println!("called {} {}", called_back(21), Rc::strong_count(&called));
}

pub fn main() {
    compared();
    by_value();
    nulls();
    through();
    places();
    objects();
    shared();
    counted();
    reshaped();
}
