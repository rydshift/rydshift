//! A heap's `PeekMut`: a guard only read leaves the heap as it was, one lent mutably sifts the
//! greatest down as it drops, comparison by comparison as Rust's, `PeekMut::pop` takes it out
//! unsifted, `refresh` sifts it while the guard lives, and a guard that is never dropped leaves
//! the heap holding the greatest alone, the rest never dropped. Each element says when it is
//! compared and dropped.

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::binary_heap::PeekMut;

thread_local! {
    /// The rank whose comparison panics, where one is set.
    static PANICKING: Cell<Option<u32>> = const { Cell::new(None) };
}

#[derive(Debug)]
struct Ranked(u32, &'static str);

impl Drop for Ranked {
    fn drop(&mut self) {
        println!("drop {} {}", self.0, self.1);
    }
}

impl PartialEq for Ranked {
    fn eq(&self, other: &Ranked) -> bool {
        self.0 == other.0
    }
}

impl Eq for Ranked {}

impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Ranked) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ranked {
    fn cmp(&self, other: &Ranked) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        if PANICKING
            .get()
            .is_some_and(|rank| rank == self.0 || rank == other.0)
        {
            panic!("comparing {}", self.0);
        }
        self.0.cmp(&other.0)
    }
}

fn heap(ranks: &[(u32, &'static str)]) -> BinaryHeap<Ranked> {
    ranks
        .iter()
        .map(|&(rank, name)| Ranked(rank, name))
        .collect()
}

/// The `k` smallest, as `itertools`'s `k_smallest` keeps them in a heap of the greatest.
#[expect(
    clippy::collapsible_if,
    reason = "the fixture holds `k_smallest` as itertools writes it, peeking before it takes the guard"
)]
fn k_smallest(k: usize, items: Vec<Ranked>) -> Vec<Ranked> {
    let mut iter = items.into_iter();
    let mut heap: BinaryHeap<Ranked> = iter.by_ref().take(k).collect();
    for item in iter {
        if heap.peek().is_some_and(|greatest| *greatest > item) {
            if let Some(mut greatest) = heap.peek_mut() {
                *greatest = item;
            }
        }
    }
    heap.into_sorted_vec()
}

pub fn main() {
    let smallest = k_smallest(
        2,
        vec![
            Ranked(5, "e"),
            Ranked(3, "c"),
            Ranked(4, "d"),
            Ranked(1, "a"),
            Ranked(2, "b"),
        ],
    );
    println!("smallest {:?}", smallest);
    drop(smallest);

    let mut changed = heap(&[(4, "w"), (9, "x"), (7, "y"), (2, "z")]);
    if let Some(mut greatest) = changed.peek_mut() {
        greatest.0 = 1;
    }
    println!(
        "changed {:?}",
        changed.iter().map(|ranked| ranked.0).collect::<Vec<_>>()
    );

    if let Some(greatest) = changed.peek_mut() {
        println!("read {}", greatest.1);
    }
    println!(
        "read leaves {:?}",
        changed.iter().map(|ranked| ranked.0).collect::<Vec<_>>()
    );

    if let Some(mut greatest) = changed.peek_mut() {
        greatest.0 = 0;
        let popped = PeekMut::pop(greatest);
        println!("popped {} {}", popped.0, popped.1);
    }
    println!(
        "after pop {:?}",
        changed.iter().map(|ranked| ranked.0).collect::<Vec<_>>()
    );
    println!("guard {:?}", changed.peek_mut());
    drop(changed);

    let mut single = heap(&[(3, "only")]);
    if let Some(mut greatest) = single.peek_mut() {
        greatest.0 = 8;
    }
    println!("single {}", single.len());
    drop(single);

    let mut empty: BinaryHeap<Ranked> = BinaryHeap::new();
    println!("empty {}", empty.peek_mut().is_none());

    let mut bounded: BinaryHeap<u32> = (0..12).collect();
    if let Some(mut greatest) = bounded.peek_mut() {
        loop {
            *greatest = 7;
            if !greatest.refresh() {
                break;
            }
        }
        println!("bounded {}", *greatest);
    }
    println!("refreshed {:?}", bounded.into_sorted_vec());

    let mut leaked = heap(&[(6, "p"), (5, "q"), (8, "r")]);
    if let Some(mut greatest) = leaked.peek_mut() {
        greatest.0 = 1;
        std::mem::forget(greatest);
    }
    println!("leaked {}", leaked.len());
}

pub fn panic_case_comparison_panics_as_the_guard_sifts() {
    let mut heap = heap(&[(4, "a"), (9, "b"), (7, "c")]);
    PANICKING.set(Some(7));
    if let Some(mut greatest) = heap.peek_mut() {
        greatest.0 = 1;
    }
    println!("unreached {}", heap.len());
}
