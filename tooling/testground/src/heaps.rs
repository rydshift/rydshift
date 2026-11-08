//! Covers: fixtures::heap_order, fixtures::peek_mut.
//! A `BinaryHeap` holds its elements where Rust's sifts leave them (iteration and `Debug` show
//! it), comparing by `<=` and `cmp` as Rust's does; `PeekMut` read leaves the heap, lent mutably
//! sifts as it drops, `pop` takes it out unsifted, `refresh` sifts while the guard lives, and a
//! forgotten guard leaves the greatest alone; a comparison that panics mid-sift, mid-build or
//! mid-sort leaves what Rust's leaves.

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::binary_heap::PeekMut;

thread_local! {
    /// The rank whose comparison panics, where one is set.
    static PANICKING: Cell<Option<u32>> = const { Cell::new(None) };
    /// How many comparisons are left before one panics, where a budget is set.
    static BUDGET: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Ordered by its rank, saying when it is compared and dropped.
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

    fn le(&self, other: &Ranked) -> bool {
        println!("le {} {}", self.0, other.0);
        self.0 <= other.0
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
        if let Some(left) = BUDGET.get() {
            if left == 0 {
                panic!("out of comparisons");
            }
            BUDGET.set(Some(left - 1));
        }
        self.0.cmp(&other.0)
    }
}

/// Ordered by its first field only, so equal ones are told apart by the second.
#[derive(Debug)]
struct Tagged(u32, char);

impl PartialEq for Tagged {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for Tagged {}

impl PartialOrd for Tagged {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tagged {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

fn tagged() -> Vec<Tagged> {
    (0..12)
        .map(|index| {
            Tagged(
                index % 3,
                char::from(b'a' + u8::try_from(index).unwrap_or(0)),
            )
        })
        .collect()
}

fn heap(ranks: &[(u32, &'static str)]) -> BinaryHeap<Ranked> {
    ranks
        .iter()
        .map(|&(rank, name)| Ranked(rank, name))
        .collect()
}

fn ranks(heap: &BinaryHeap<Ranked>) -> Vec<u32> {
    heap.iter().map(|ranked| ranked.0).collect()
}

/// The `k` smallest, as `itertools`'s `k_smallest` keeps them in a heap of the greatest.
#[expect(
    clippy::collapsible_if,
    reason = "`k_smallest` as itertools writes it, peeking before it takes the guard"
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

fn order() {
    let heap = BinaryHeap::from(vec![1, 5, 2, 8, 3, 9, 4]);
    let mut collected: BinaryHeap<u32> = [7, 3, 9, 1, 5].into_iter().collect();
    println!("{heap:?} {collected:?}");
    collected.push(6);
    collected.push(10);
    println!("{collected:?} {:?} {collected:?}", collected.pop());
    collected.extend([2, 8, 4]);
    collected.retain(|value| value % 2 == 0);
    let mut other = BinaryHeap::from(vec![11, 0, 13]);
    collected.append(&mut other);
    println!(
        "{collected:?} {other:?} {:?} {:?}",
        collected.peek(),
        collected.clone().into_vec()
    );
    println!("{:?}", collected.into_sorted_vec());
    let tagged_heap = BinaryHeap::from(tagged());
    println!("{tagged_heap:?}");
    println!("{:?}", tagged_heap.into_sorted_vec());
    let mut popping = BinaryHeap::from(tagged());
    println!(
        "{:?}",
        std::iter::from_fn(|| popping.pop())
            .map(|tagged| tagged.1)
            .collect::<Vec<char>>()
    );
    let mut ranked = BinaryHeap::new();
    for value in [4, 1, 6, 3] {
        ranked.push(Ranked(value, "pushed"));
    }
    println!("{:?} {ranked:?}", ranked.pop());
    println!(
        "{:?}",
        BinaryHeap::from(vec![Ranked(2, "b"), Ranked(9, "i"), Ranked(5, "e")]).into_sorted_vec()
    );
}

fn guards() {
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
    println!("smallest {smallest:?}");
    drop(smallest);
    let mut changed = heap(&[(4, "w"), (9, "x"), (7, "y"), (2, "z")]);
    if let Some(mut greatest) = changed.peek_mut() {
        greatest.0 = 1;
    }
    println!("changed {:?}", ranks(&changed));
    if let Some(greatest) = changed.peek_mut() {
        println!("read {}", greatest.1);
    }
    println!("read leaves {:?}", ranks(&changed));
    if let Some(mut greatest) = changed.peek_mut() {
        greatest.0 = 0;
        let popped = PeekMut::pop(greatest);
        println!("popped {} {}", popped.0, popped.1);
    }
    println!(
        "after pop {:?} guard {:?}",
        ranks(&changed),
        changed.peek_mut()
    );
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

pub fn main() {
    order();
    guards();
}

pub fn panic_case_guard_sift() {
    let mut heap = heap(&[(4, "a"), (9, "b"), (7, "c")]);
    PANICKING.set(Some(7));
    if let Some(mut greatest) = heap.peek_mut() {
        greatest.0 = 1;
    }
    println!("unreached {}", heap.len());
}

/// The hole is filled, and the popped one drops before the heap does.
pub fn panic_case_pop() {
    let mut heap = heap(&[(3, "c"), (9, "i"), (5, "e"), (1, "a"), (7, "g"), (2, "b")]);
    BUDGET.set(Some(1));
    heap.pop();
}

pub fn panic_case_build() {
    BUDGET.set(Some(2));
    let heap = heap(&[(4, "d"), (1, "a"), (8, "h"), (2, "b"), (6, "f"), (3, "c")]);
    println!("{}", heap.len());
}

pub fn panic_case_into_sorted_vec() {
    let heap = heap(&[(4, "d"), (1, "a"), (8, "h"), (2, "b"), (6, "f"), (3, "c")]);
    BUDGET.set(Some(3));
    println!("{}", heap.into_sorted_vec().len());
}
