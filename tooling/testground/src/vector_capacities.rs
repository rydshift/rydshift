//! Covers: fixtures_capacity::vec_capacity, fixtures_capacity::deque_heap_capacity.
//! Capacities as `RawVec` grows them by the layout of the elements, of a vector, a deque and a
//! heap: pushed into from nothing at elements of each size and none; made with room, reserved,
//! exactly or not, shrunk, boxed, split off, appended, resized, truncated and cloned; extended by
//! a vector's own iterator, an exact iterator and an inexact one; collected from each, from a
//! vector given up whole or after some of it, and in place by an adapter; converted into one
//! another, whose buffer each keeps; all of it in code generic over the elements.

use std::collections::{BinaryHeap, VecDeque};

/// The capacity after each push of `count` values into a vector, a deque and a heap made empty.
fn pushed<T: Ord + Clone>(value: T, count: usize) -> [Vec<usize>; 3] {
    let (mut vector, mut deque, mut heap) = (Vec::new(), VecDeque::new(), BinaryHeap::new());
    let mut caps = [Vec::new(), Vec::new(), Vec::new()];
    for index in 0..count {
        vector.push(value.clone());
        if index % 2 == 0 {
            deque.push_back(value.clone());
        } else {
            deque.push_front(value.clone());
        }
        heap.push(value.clone());
        caps[0].push(vector.capacity());
        caps[1].push(deque.capacity());
        caps[2].push(heap.capacity());
    }
    caps
}

fn reserved<T: Clone>(value: T) -> Vec<usize> {
    let mut vector: Vec<T> = Vec::with_capacity(3);
    let mut caps = vec![vector.capacity()];
    vector.reserve(1);
    caps.push(vector.capacity());
    vector.push(value.clone());
    vector.reserve(10);
    caps.push(vector.capacity());
    vector.reserve_exact(40);
    caps.push(vector.capacity());
    vector.shrink_to(20);
    caps.push(vector.capacity());
    vector.shrink_to_fit();
    caps.push(vector.capacity());
    vector.insert(0, value);
    caps.push(vector.capacity());
    vector.clear();
    caps.push(vector.capacity());
    caps
}

fn changed<T: Clone>(value: T) -> Vec<usize> {
    let mut vector: Vec<T> = Vec::new();
    vector.extend((0..5).map(|_| value.clone()));
    let mut caps = vec![vector.capacity()];
    vector.extend((0..9).filter(|_| true).map(|_| value.clone()));
    caps.push(vector.capacity());
    let other = vector.split_off(10);
    caps.extend([vector.capacity(), other.capacity()]);
    let mut appended = vec![value.clone(); 3];
    caps.push(appended.capacity());
    vector.append(&mut appended);
    caps.push(vector.capacity());
    vector.resize(40, value.clone());
    caps.push(vector.capacity());
    vector.truncate(2);
    caps.push(vector.clone().capacity());
    vector.extend_from_slice(&[value.clone(), value]);
    caps.push(vector.capacity());
    caps
}

fn collected<T: Clone + Default>(value: T) -> Vec<usize> {
    let exact: Vec<T> = (0..7).map(|_| value.clone()).collect();
    let inexact: Vec<T> = (0..6).filter(|_| true).map(|_| value.clone()).collect();
    let listed = vec![value.clone(), value.clone(), value.clone()];
    let mut caps = vec![
        exact.capacity(),
        inexact.capacity(),
        listed.capacity(),
        Vec::<T>::new().capacity(),
        Vec::<T>::default().capacity(),
    ];
    for advanced in [0, 2, 5] {
        let mut source: Vec<T> = Vec::with_capacity(12);
        source.extend((0..8).map(|_| value.clone()));
        let mut given = source.into_iter();
        for _ in 0..advanced {
            given.next();
        }
        caps.push(given.collect::<Vec<T>>().capacity());
    }
    caps
}

fn in_place() -> Vec<usize> {
    let halves: Vec<u32> = Vec::<u64>::with_capacity(10)
        .into_iter()
        .map(|_| 0_u32)
        .collect();
    let mut values: Vec<u64> = Vec::with_capacity(10);
    values.extend(0..6);
    let kept: Vec<u64> = values.into_iter().filter(|value| value % 2 == 0).collect();
    let paired: Vec<(u32, u32)> = (0..3_u64)
        .collect::<Vec<u64>>()
        .into_iter()
        .map(|_| (0_u32, 0_u32))
        .collect();
    let mut roomy: Vec<u16> = Vec::with_capacity(10);
    roomy.push(1);
    vec![
        halves.capacity(),
        kept.capacity(),
        paired.capacity(),
        roomy.into_boxed_slice().into_vec().capacity(),
    ]
}

fn deque_room() -> Vec<usize> {
    let mut deque: VecDeque<u32> = VecDeque::with_capacity(3);
    let mut caps = vec![deque.capacity()];
    deque.reserve(1);
    caps.push(deque.capacity());
    deque.push_back(1);
    deque.reserve(10);
    caps.push(deque.capacity());
    deque.reserve_exact(40);
    caps.push(deque.capacity());
    deque.shrink_to(20);
    caps.push(deque.capacity());
    deque.shrink_to_fit();
    caps.push(deque.capacity());
    deque.extend(vec![2, 3, 4]);
    caps.push(deque.capacity());
    deque.extend(0..5);
    caps.push(deque.capacity());
    deque.extend((0..9).filter(|value| value % 2 == 0));
    caps.push(deque.capacity());
    let mut other: VecDeque<u32> = VecDeque::with_capacity(30);
    other.extend([7, 8]);
    deque.append(&mut other);
    caps.extend([
        deque.capacity(),
        other.capacity(),
        deque.split_off(3).capacity(),
        deque.clone().capacity(),
    ]);
    deque.truncate(1);
    deque.clear();
    caps.push(deque.capacity());
    caps
}

fn heap_room() -> Vec<usize> {
    let mut heap: BinaryHeap<u32> = BinaryHeap::with_capacity(3);
    let mut caps = vec![heap.capacity()];
    heap.reserve(1);
    caps.push(heap.capacity());
    heap.push(1);
    heap.reserve(10);
    caps.push(heap.capacity());
    heap.reserve_exact(40);
    caps.push(heap.capacity());
    heap.shrink_to(20);
    caps.push(heap.capacity());
    heap.shrink_to_fit();
    caps.push(heap.capacity());
    heap.extend(vec![5, 3, 9]);
    caps.push(heap.capacity());
    heap.extend((0..9).filter(|value| value % 2 == 0));
    caps.push(heap.capacity());
    let mut other: BinaryHeap<u32> = BinaryHeap::with_capacity(30);
    other.extend([7, 8]);
    heap.append(&mut other);
    caps.extend([heap.capacity(), heap.clone().capacity()]);
    heap.clear();
    caps.push(heap.capacity());
    caps
}

fn converted() -> Vec<usize> {
    let mut vector = Vec::with_capacity(40);
    vector.extend([3_u16, 1, 4, 1, 5]);
    let from_vector = VecDeque::from(vector.clone());
    let mut advanced = vector.clone().into_iter();
    advanced.next();
    let collected_vector: VecDeque<u16> = advanced.collect();
    let collected_deque: VecDeque<u16> = from_vector.clone().into_iter().collect();
    let collected_range: VecDeque<u16> = (0..9).collect();
    let collected_filter: VecDeque<u16> = (0..9).filter(|value| value % 3 == 0).collect();
    let mut roomy: VecDeque<u16> = VecDeque::with_capacity(12);
    roomy.extend([5, 6]);
    let heap = BinaryHeap::from(vector.clone());
    let mut heap_roomy = BinaryHeap::with_capacity(9);
    heap_roomy.push(3_u8);
    vec![
        from_vector.capacity(),
        collected_vector.capacity(),
        collected_deque.capacity(),
        collected_range.capacity(),
        collected_filter.capacity(),
        VecDeque::from([1_u8, 2, 3]).capacity(),
        VecDeque::<u64>::default().capacity(),
        VecDeque::<()>::new().capacity(),
        Vec::from(roomy.clone()).capacity(),
        roomy.into_iter().collect::<Vec<u16>>().capacity(),
        heap.capacity(),
        (0..9).collect::<BinaryHeap<u16>>().capacity(),
        heap.clone().into_vec().capacity(),
        heap.clone().into_sorted_vec().capacity(),
        heap.clone().into_iter().collect::<Vec<u16>>().capacity(),
        heap.into_iter()
            .map(|value| value + 1)
            .collect::<Vec<u16>>()
            .capacity(),
        BinaryHeap::from([1_u8, 2]).capacity(),
        Vec::from(heap_roomy).capacity(),
    ]
}

#[expect(
    clippy::vec_init_then_push,
    reason = "the capacity of a vector pushed to after it is made empty is what is printed"
)]
pub fn main() {
    println!(
        "{:?} {:?} {:?}",
        pushed(1_u8, 18),
        pushed(1_u64, 10),
        pushed([0_u8; 2000], 5)
    );
    println!("{:?} {:?}", pushed(1_u16, 10), pushed((), 3));
    println!(
        "{:?} {:?} {:?} {:?}",
        reserved(1_u8),
        reserved([0_u16; 600]),
        changed(1_u32),
        changed((1_u8, 2_u8, 3_u8))
    );
    println!(
        "{:?} {:?} {:?}",
        collected(7_u8),
        collected(String::from("held")),
        in_place()
    );
    println!("{:?} {:?} {:?}", deque_room(), heap_room(), converted());
    let mut direct: Vec<u8> = Vec::new();
    direct.push(1);
    println!("{} {}", direct.capacity(), Vec::<()>::new().capacity());
}

#[expect(
    clippy::reserve_after_initialization,
    reason = "a reserve of an empty vector past what can be laid out is what panics"
)]
pub fn panic_case_vector_capacity_overflow() {
    let mut huge: Vec<u64> = Vec::new();
    huge.reserve(usize::MAX);
}

pub fn panic_case_deque_reserve_overflow() {
    let mut deque = VecDeque::from([1_u8]);
    deque.reserve(usize::MAX);
}

pub fn panic_case_deque_with_capacity_overflow() {
    let deque: VecDeque<u64> = VecDeque::with_capacity(usize::MAX);
    println!("{}", deque.capacity());
}

pub fn panic_case_heap_reserve_overflow() {
    let mut heap = BinaryHeap::from([1_u8]);
    heap.reserve(usize::MAX);
}
