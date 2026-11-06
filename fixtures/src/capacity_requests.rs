//! Room asked of a string or a vector: granted where Rust's layout holds it, given back on
//! request, and a capacity overflow where it does not fit an `isize`, or, for zero-sized
//! elements, a `usize`.

pub fn main() {
    let mut text = String::with_capacity(4);
    text.push_str("room");
    text.reserve(16);
    text.reserve_exact(2);
    text.shrink_to_fit();
    text.shrink_to(1);
    println!("{text}");

    let mut values: Vec<u64> = Vec::with_capacity(2);
    values.extend([1, 2, 3]);
    values.reserve(8);
    values.reserve_exact(1);
    values.shrink_to_fit();
    values.shrink_to(0);
    println!("{values:?}");

    let mut deque: std::collections::VecDeque<u8> = std::collections::VecDeque::with_capacity(1);
    deque.extend([4, 5]);
    deque.reserve(3);
    deque.reserve_exact(1);
    deque.shrink_to_fit();
    let mut heap = std::collections::BinaryHeap::with_capacity(1);
    heap.extend([6, 9, 7]);
    heap.reserve(2);
    heap.shrink_to(0);
    println!("{deque:?} {:?}", heap.peek());

    // Zero-sized elements take no room, however many are asked for.
    let mut units: Vec<()> = Vec::with_capacity(usize::MAX);
    units.push(());
    units.reserve(1);
    println!("{}", units.len());
}

pub fn panic_case_string_past_isize() {
    let text = String::with_capacity(usize::MAX);
    println!("{text}");
}

pub fn panic_case_string_reserve_overflows() {
    let mut text = String::from("ab");
    text.reserve(usize::MAX);
    println!("{text}");
}

pub fn panic_case_vector_past_isize() {
    let values: Vec<u32> = Vec::with_capacity(usize::MAX);
    println!("{}", values.len());
}

pub fn panic_case_vector_reserve_past_isize() {
    let mut values: Vec<u16> = vec![1];
    values.reserve_exact(usize::MAX);
    println!("{values:?}");
}

pub fn panic_case_units_reserve_overflows() {
    let mut units: Vec<()> = vec![(), ()];
    units.reserve(usize::MAX);
    println!("{}", units.len());
}

pub fn panic_case_deque_reserve_overflows() {
    let mut deque = std::collections::VecDeque::from([1_u8, 2]);
    deque.reserve(usize::MAX);
    println!("{deque:?}");
}

pub fn panic_case_heap_past_isize() {
    let heap: std::collections::BinaryHeap<u64> =
        std::collections::BinaryHeap::with_capacity(usize::MAX);
    println!("{}", heap.len());
}
