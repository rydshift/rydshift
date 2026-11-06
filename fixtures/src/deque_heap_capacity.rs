//! A deque's and a heap's capacity, as `RawVec` grows them by the layout of their elements:
//! pushed into from nothing at sizes 1, 4, over 1024 and zero; made with room, reserved, exactly
//! or not, and shrunk; extended by a vector's own iterator, an exact iterator and an inexact one;
//! appended, split off and cloned; collected from a vector's iterator, a deque's and any other;
//! made from a vector, whose buffer each keeps, and from an array; a heap's vector given back,
//! sorted or not, and gathered in place by a `collect` of its iterator; and in generic code.

use std::collections::{BinaryHeap, VecDeque};

/// The capacity after each push of `count` values onto a deque made empty.
fn deque_pushed<T: Clone>(value: T, count: usize) -> Vec<usize> {
    let mut deque = VecDeque::new();
    let mut caps = Vec::new();
    for index in 0..count {
        if index % 2 == 0 {
            deque.push_back(value.clone());
        } else {
            deque.push_front(value.clone());
        }
        caps.push(deque.capacity());
    }
    caps
}

/// The capacity after each push of `count` values onto a heap made empty.
fn heap_pushed<T: Ord + Clone>(value: T, count: usize) -> Vec<usize> {
    let mut heap = BinaryHeap::new();
    let mut caps = Vec::new();
    for _ in 0..count {
        heap.push(value.clone());
        caps.push(heap.capacity());
    }
    caps
}

fn deque_room() {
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
    caps.push(deque.capacity());
    caps.push(other.capacity());
    let split = deque.split_off(3);
    caps.push(split.capacity());
    caps.push(deque.clone().capacity());
    deque.truncate(1);
    deque.clear();
    caps.push(deque.capacity());
    println!("deque room {caps:?}");
}

fn deque_made() {
    let mut vector = Vec::with_capacity(40);
    vector.extend([1_u16, 2, 3, 4]);
    let from_vector = VecDeque::from(vector.clone());
    let mut advanced = vector.clone().into_iter();
    advanced.next();
    let collected_vector: VecDeque<u16> = advanced.collect();
    let collected_deque: VecDeque<u16> = from_vector.clone().into_iter().collect();
    let collected_range: VecDeque<u16> = (0..9).collect();
    let collected_filter: VecDeque<u16> = (0..9).filter(|value| value % 3 == 0).collect();
    let from_array = VecDeque::from([1_u8, 2, 3]);
    let defaulted: VecDeque<u64> = VecDeque::default();
    let mut roomy: VecDeque<u16> = VecDeque::with_capacity(12);
    roomy.extend([5, 6]);
    let into_vector = Vec::from(roomy.clone());
    let collected_into_vector: Vec<u16> = roomy.into_iter().collect();
    println!(
        "deque to vector {} {}",
        into_vector.capacity(),
        collected_into_vector.capacity()
    );
    println!(
        "deque made {} {} {} {} {} {} {} {}",
        from_vector.capacity(),
        collected_vector.capacity(),
        collected_deque.capacity(),
        collected_range.capacity(),
        collected_filter.capacity(),
        from_array.capacity(),
        defaulted.capacity(),
        VecDeque::<()>::new().capacity()
    );
}

fn heap_room() {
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
    caps.push(heap.capacity());
    caps.push(heap.clone().capacity());
    heap.clear();
    caps.push(heap.capacity());
    println!("heap room {caps:?}");
}

fn heap_made() {
    let mut vector = Vec::with_capacity(40);
    vector.extend([3_u16, 1, 4, 1, 5]);
    let from_vector = BinaryHeap::from(vector.clone());
    let collected: BinaryHeap<u16> = (0..9).collect();
    let back = from_vector.clone().into_vec();
    let sorted = BinaryHeap::from(vector.clone()).into_sorted_vec();
    let in_place: Vec<u16> = BinaryHeap::from(vector.clone()).into_iter().collect();
    let mapped: Vec<u16> = BinaryHeap::from(vector)
        .into_iter()
        .map(|value| value + 1)
        .collect();
    println!(
        "heap made {} {} {} {} {} {} {}",
        from_vector.capacity(),
        collected.capacity(),
        back.capacity(),
        sorted.capacity(),
        in_place.capacity(),
        mapped.capacity(),
        BinaryHeap::from([1_u8, 2]).capacity()
    );
    let mut roomy = BinaryHeap::with_capacity(9);
    roomy.push(3_u8);
    println!("heap to vector {}", Vec::from(roomy).capacity());
}

pub fn main() {
    println!("deque u8 {:?}", deque_pushed(1_u8, 20));
    println!("deque u32 {:?}", deque_pushed(1_u32, 20));
    println!("deque big {:?}", deque_pushed([0_u8; 2000], 6));
    println!("deque unit {:?}", deque_pushed((), 3));
    println!("heap u8 {:?}", heap_pushed(1_u8, 20));
    println!("heap u32 {:?}", heap_pushed(1_u32, 20));
    println!("heap big {:?}", heap_pushed([0_u8; 2000], 6));
    deque_room();
    deque_made();
    heap_room();
    heap_made();
}

pub fn panic_case_deque_reserve_overflow() {
    let mut deque = VecDeque::from([1_u8]);
    deque.reserve(usize::MAX);
}

pub fn panic_case_deque_with_capacity_overflow() {
    let deque: VecDeque<u64> = VecDeque::with_capacity(usize::MAX / 4);
    println!("{}", deque.capacity());
}

pub fn panic_case_heap_reserve_overflow() {
    let mut heap = BinaryHeap::from([1_u8]);
    heap.reserve(usize::MAX);
}
