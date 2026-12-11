//! Covers: fixtures::raw_pointers.
//! Raw pointers at whole values: made of references and null, compared by address, erased to
//! `*const ()`, read and written through, written by `{:p}` and `Debug` where null, hashed and
//! ordered, held by an `AtomicPtr`, given by `Arc::into_raw`, made thin from a pointer to a
//! trait object, and made of the place of a value, which reads what is written there later; and
//! at values held by value, each at where its variable lies and a part at its offset there.

use std::collections::HashSet;
use std::ptr;
use std::rc::Rc;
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

pub fn main() {
    compared();
    by_value();
    nulls();
    through();
    places();
    objects();
    shared();
}
