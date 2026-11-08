//! Covers: fixtures::maybe_uninit, fixtures::mem_objects, fixtures::mem_runtime_objects.
//! `std::mem` on the standard library's shared values, locks and atomics, and on what the
//! runtime holds as objects (iterators, futures, a heap's top, contexts, wakers, formatters and
//! their builders), directly and through generic code; storage initialized without being read.

use std::cell::{Cell, RefCell};
use std::collections::BinaryHeap;
use std::fmt::{self, Debug, Formatter};
use std::future::{Future, ready};
use std::mem::{self, MaybeUninit};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::task::{Context, Waker};

fn swapped<T>(left: &mut T, right: &mut T) {
    mem::swap(left, right);
}

fn overwritten<T>(place: &mut T, value: T) -> T {
    mem::replace(place, value)
}

fn lent<T>(value: &mut T) -> &mut T {
    value
}

pub fn swap_wakers(first: &mut Waker, second: &mut Waker) {
    swapped(lent(first), lent(second));
}

pub fn swap_formatters<'a>(first: &mut Formatter<'a>, second: &mut Formatter<'a>) {
    swapped(lent(first), lent(second));
}

pub fn swap_builders<'a, 'b>(
    structs: (&mut fmt::DebugStruct<'a, 'b>, &mut fmt::DebugStruct<'a, 'b>),
    tuples: (&mut fmt::DebugTuple<'a, 'b>, &mut fmt::DebugTuple<'a, 'b>),
    lists: (&mut fmt::DebugList<'a, 'b>, &mut fmt::DebugList<'a, 'b>),
    sets: (&mut fmt::DebugSet<'a, 'b>, &mut fmt::DebugSet<'a, 'b>),
    maps: (&mut fmt::DebugMap<'a, 'b>, &mut fmt::DebugMap<'a, 'b>),
) {
    mem::swap(lent(structs.0), lent(structs.1));
    mem::swap(lent(tuples.0), lent(tuples.1));
    mem::swap(lent(lists.0), lent(lists.1));
    mem::swap(lent(sets.0), lent(sets.1));
    mem::swap(lent(maps.0), lent(maps.1));
}

struct Built;

impl Debug for Built {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let _ = lent(formatter);
        let mut structure = formatter.debug_struct("Built");
        let _ = lent(&mut structure);
        structure.field("number", &1).finish()?;
        let mut tuple = formatter.debug_tuple("Tuple");
        let _ = lent(&mut tuple);
        tuple.field(&2).finish()?;
        let mut list = formatter.debug_list();
        let _ = lent(&mut list);
        list.entry(&3).finish()?;
        let mut set = formatter.debug_set();
        let _ = lent(&mut set);
        set.entry(&4).finish()?;
        let mut map = formatter.debug_map();
        let _ = lent(&mut map);
        map.entry(&"key", &5).finish()
    }
}

fn shared() {
    let mut first = Rc::new(String::from("first"));
    let mut second = Rc::new(String::from("second"));
    let kept = Rc::clone(&first);
    mem::swap(&mut first, &mut second);
    println!("{first} {second} {}", Rc::strong_count(&kept));
    swapped(&mut first, &mut second);
    let old = overwritten(&mut first, Rc::new(String::from("third")));
    println!("{old} {first} {}", Rc::strong_count(&old));
    drop(old);
    println!("{}", Rc::strong_count(&kept));
    let mut cell = Cell::new(1);
    let previous = mem::replace(&mut cell, Cell::new(5));
    let mut other = Cell::new(9);
    mem::swap(&mut cell, &mut other);
    println!("{} {} {}", previous.get(), cell.get(), other.get());
    let mut shared = RefCell::new(vec![1, 2]);
    let taken = mem::take(&mut shared);
    println!("{:?} {:?}", taken.borrow(), shared.borrow());
    let mut lock = Mutex::new(3);
    let unlocked = mem::replace(&mut lock, Mutex::new(4));
    println!(
        "{:?} {:?}",
        unlocked.lock().map(|guard| *guard),
        lock.lock().map(|guard| *guard)
    );
    let mut read_write = RwLock::new(String::from("read"));
    let mut written = RwLock::new(String::from("write"));
    swapped(&mut read_write, &mut written);
    println!(
        "{:?} {:?}",
        read_write.read().map(|guard| guard.clone()),
        written.read().map(|guard| guard.clone())
    );
    let mut count = AtomicU32::new(7);
    let counted = mem::replace(&mut count, AtomicU32::new(8));
    let mut atomic_shared = Arc::new(AtomicU32::new(1));
    let mut atomic_other = Arc::new(AtomicU32::new(2));
    mem::swap(&mut atomic_shared, &mut atomic_other);
    println!(
        "{} {} {} {}",
        counted.load(Ordering::Relaxed),
        count.load(Ordering::Relaxed),
        atomic_shared.load(Ordering::Relaxed),
        atomic_other.load(Ordering::Relaxed)
    );
}

fn runtime_objects() {
    let mut current = vec![1, 2].into_iter();
    let mut previous = mem::replace(lent(&mut current), vec![7, 8].into_iter());
    println!("{:?} {:?}", previous.next(), current.next());
    mem::swap(lent(&mut current), lent(&mut previous));
    println!("{:?} {:?}", previous.next(), current.next());
    let mut left = BinaryHeap::from([1, 7]);
    let mut right = BinaryHeap::from([2, 8]);
    if let (Some(mut left_peak), Some(mut right_peak)) = (left.peek_mut(), right.peek_mut()) {
        mem::swap(lent(&mut left_peak), lent(&mut right_peak));
        *left_peak += 10;
        *right_peak += 20;
    }
    println!("{:?} {:?}", left.into_sorted_vec(), right.into_sorted_vec());
    let mut current = ready(11);
    let mut previous = mem::replace(lent(&mut current), ready(22));
    let mut first_context = Context::from_waker(Waker::noop());
    let mut second_context = Context::from_waker(Waker::noop());
    mem::swap(lent(&mut first_context), lent(&mut second_context));
    println!(
        "{:?} {:?}",
        Pin::new(&mut previous).poll(&mut first_context),
        Pin::new(&mut current).poll(&mut second_context)
    );
    println!("builders {Built:?}");
}

pub fn main() {
    let _local = MaybeUninit::new(5_u32);
    let boxed = Box::write(Box::<String>::new_uninit(), String::from("boxed"));
    println!("{boxed}");
    shared();
    runtime_objects();
}
