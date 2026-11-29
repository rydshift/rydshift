//! The standard library's `From` handed to generic code as a witness: a `String` of a `&String`,
//! a `Vec` of a deque and of a heap, an `io::Error` of its kind and an `ExitCode` of a byte.

use std::collections::{BinaryHeap, VecDeque};
use std::io;
use std::process::ExitCode;

fn convert<S, T: From<S>>(source: S) -> T {
    T::from(source)
}

pub fn main() {
    let text = String::from("copy");
    let copied: String = convert(&text);
    println!("{copied} {text}");
    let mut deque = VecDeque::new();
    deque.push_back(2_u32);
    deque.push_front(1);
    deque.push_back(3);
    let from_deque: Vec<u32> = convert(deque);
    println!("{from_deque:?}");
    let heap: BinaryHeap<u32> = vec![4, 9, 1].into_iter().collect();
    let mut from_heap: Vec<u32> = convert(heap);
    from_heap.sort();
    println!("{from_heap:?}");
    let error: io::Error = convert(io::ErrorKind::NotFound);
    println!("{:?} {}", error.kind(), error);
    let code: ExitCode = convert(0_u8);
    println!("{}", code == ExitCode::SUCCESS);
}
