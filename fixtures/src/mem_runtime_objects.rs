//! In-place replacement and swapping of erased runtime objects, including iterators, futures,
//! formatter builders, heap peek guards, contexts, and wakers.

use std::collections::BinaryHeap;
use std::fmt::{self, Debug, Formatter};
use std::future::{Future, ready};
use std::pin::Pin;
use std::task::{Context, Waker};

fn lent<T>(value: &mut T) -> &mut T {
    value
}

pub fn swap_wakers(first: &mut Waker, second: &mut Waker) {
    std::mem::swap(lent(first), lent(second));
}

pub fn swap_formatters<'a>(first: &mut Formatter<'a>, second: &mut Formatter<'a>) {
    std::mem::swap(lent(first), lent(second));
}

pub fn swap_debug_structs<'a, 'b>(
    first: &mut fmt::DebugStruct<'a, 'b>,
    second: &mut fmt::DebugStruct<'a, 'b>,
) {
    std::mem::swap(lent(first), lent(second));
}

pub fn swap_debug_tuples<'a, 'b>(
    first: &mut fmt::DebugTuple<'a, 'b>,
    second: &mut fmt::DebugTuple<'a, 'b>,
) {
    std::mem::swap(lent(first), lent(second));
}

pub fn swap_debug_lists<'a, 'b>(
    first: &mut fmt::DebugList<'a, 'b>,
    second: &mut fmt::DebugList<'a, 'b>,
) {
    std::mem::swap(lent(first), lent(second));
}

pub fn swap_debug_sets<'a, 'b>(
    first: &mut fmt::DebugSet<'a, 'b>,
    second: &mut fmt::DebugSet<'a, 'b>,
) {
    std::mem::swap(lent(first), lent(second));
}

pub fn swap_debug_maps<'a, 'b>(
    first: &mut fmt::DebugMap<'a, 'b>,
    second: &mut fmt::DebugMap<'a, 'b>,
) {
    std::mem::swap(lent(first), lent(second));
}

struct Built;

impl Debug for Built {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let _ = lent(formatter);
        {
            let mut structure = formatter.debug_struct("Built");
            let _ = lent(&mut structure);
            structure.field("number", &1).finish()?;
        }
        {
            let mut tuple = formatter.debug_tuple("Tuple");
            let _ = lent(&mut tuple);
            tuple.field(&2).finish()?;
        }
        {
            let mut list = formatter.debug_list();
            let _ = lent(&mut list);
            list.entry(&3).finish()?;
        }
        {
            let mut set = formatter.debug_set();
            let _ = lent(&mut set);
            set.entry(&4).finish()?;
        }
        {
            let mut map = formatter.debug_map();
            let _ = lent(&mut map);
            map.entry(&"key", &5).finish()?;
        }
        Ok(())
    }
}

fn iterators() {
    let mut current = vec![1, 2].into_iter();
    let mut previous = std::mem::replace(lent(&mut current), vec![7, 8].into_iter());
    println!("{:?} {:?}", previous.next(), current.next());
    std::mem::swap(lent(&mut current), lent(&mut previous));
    println!("{:?} {:?}", previous.next(), current.next());
}

fn heaps() {
    let mut left = BinaryHeap::from([1, 7]);
    let mut right = BinaryHeap::from([2, 8]);
    if let (Some(mut left_peak), Some(mut right_peak)) = (left.peek_mut(), right.peek_mut()) {
        std::mem::swap(lent(&mut left_peak), lent(&mut right_peak));
        *left_peak += 10;
        *right_peak += 20;
    }
    println!("{:?} {:?}", left.into_sorted_vec(), right.into_sorted_vec());
}

fn futures_and_tasks() {
    let mut current = ready(11);
    let mut previous = std::mem::replace(lent(&mut current), ready(22));
    let mut first_context = Context::from_waker(Waker::noop());
    let mut second_context = Context::from_waker(Waker::noop());
    std::mem::swap(lent(&mut first_context), lent(&mut second_context));
    println!(
        "{:?} {:?}",
        Pin::new(&mut previous).poll(&mut first_context),
        Pin::new(&mut current).poll(&mut second_context)
    );
}

pub fn main() {
    iterators();
    heaps();
    futures_and_tasks();
    println!("builders {Built:?}");
}
