//! A `BinaryHeap` holds its elements in the order Rust's sifts leave them, which iterating it
//! and `Debug` show, and compares by `<=`, `>=` and `<` of `PartialOrd`.

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
struct Loud(u32);

impl PartialOrd for Loud {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    fn le(&self, other: &Self) -> bool {
        println!("le {} {}", self.0, other.0);
        self.0 <= other.0
    }
}

impl Ord for Loud {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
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

pub fn main() {
    let heap = BinaryHeap::from(vec![1, 5, 2, 8, 3, 9, 4]);
    println!("{heap:?}");
    let mut heap: BinaryHeap<u32> = [7, 3, 9, 1, 5].into_iter().collect();
    println!("{heap:?}");
    heap.push(6);
    heap.push(10);
    println!("{heap:?}");
    println!("{:?} {heap:?}", heap.pop());
    heap.extend([2, 8, 4]);
    println!("{heap:?}");
    heap.retain(|value| value % 2 == 0);
    println!("{heap:?}");
    let mut other = BinaryHeap::from(vec![11, 0, 13]);
    heap.append(&mut other);
    println!("{heap:?} {other:?} {:?}", heap.peek());
    let copy = heap.clone();
    println!("{:?}", copy.into_vec());
    println!("{:?}", heap.into_sorted_vec());

    let heap = BinaryHeap::from(tagged());
    println!("{heap:?}");
    println!("{:?}", heap.into_sorted_vec());
    let mut heap = BinaryHeap::from(tagged());
    let popped: Vec<char> = std::iter::from_fn(|| heap.pop())
        .map(|tagged| tagged.1)
        .collect();
    println!("{popped:?}");

    let mut louds = BinaryHeap::new();
    for value in [4, 1, 6, 3] {
        louds.push(Loud(value));
    }
    println!("{:?}", louds.pop());
    println!("{louds:?}");
    let louds = BinaryHeap::from(vec![Loud(2), Loud(9), Loud(5)]);
    println!("{:?}", louds.into_sorted_vec());
}

/// Compares as its value while the shared budget of comparisons lasts, then panics.
struct Counted {
    value: u32,
    budget: Rc<Cell<u32>>,
}

impl PartialEq for Counted {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for Counted {}

impl PartialOrd for Counted {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Counted {
    fn cmp(&self, other: &Self) -> Ordering {
        let left = self.budget.get();
        if left == 0 {
            panic!("out of comparisons");
        }
        self.budget.set(left - 1);
        self.value.cmp(&other.value)
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        println!("drop {}", self.value);
    }
}

fn counted(values: &[u32], budget: &Rc<Cell<u32>>) -> Vec<Counted> {
    values
        .iter()
        .map(|value| Counted {
            value: *value,
            budget: Rc::clone(budget),
        })
        .collect()
}

/// A comparison panics while the greatest is popped: the hole is filled, and the popped one
/// drops before the heap does.
pub fn panic_case_pop_comparison_panics() {
    let budget = Rc::new(Cell::new(100));
    let mut heap = BinaryHeap::from(counted(&[3, 9, 5, 1, 7, 2], &budget));
    budget.set(1);
    heap.pop();
}

/// The heap is built from values with a comparison that panics: every value drops.
pub fn panic_case_build_panics() {
    let budget = Rc::new(Cell::new(2));
    let heap: BinaryHeap<Counted> = counted(&[4, 1, 8, 2, 6, 3], &budget).into_iter().collect();
    println!("{}", heap.len());
}

/// Sorting the heap runs out of comparisons: the heap it consumed drops.
pub fn panic_case_into_sorted_vec_panics() {
    let budget = Rc::new(Cell::new(100));
    let heap = BinaryHeap::from(counted(&[4, 1, 8, 2, 6, 3], &budget));
    budget.set(3);
    println!("{}", heap.into_sorted_vec().len());
}
