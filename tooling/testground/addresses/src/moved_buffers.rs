//! A buffer that changes hands lies where it did: vectors, deques and boxed slices swapped,
//! replaced, taken and assigned through a `&mut`, by code that names their type and by generic code; a
//! vector made a boxed slice, a deque or a heap and each made a vector again; a box of an array made
//! one of a slice; and what `into_iter` gives collected in the buffer it came out of. What
//! `split_off` gives has a buffer of its own.

use std::collections::{BinaryHeap, VecDeque};

/// Where the elements of `values` lie.
fn lies<Element>(values: &[Element]) -> usize {
    values.as_ptr().addr()
}

/// Where the front of `values`, which its ring holds in one piece, lies.
fn front(values: &VecDeque<u32>) -> usize {
    lies(values.as_slices().0)
}

/// Exchanges what two places of one type hold, whatever it is.
fn exchanged<Held>(left: &mut Held, right: &mut Held) {
    std::mem::swap(left, right);
}

/// Puts `with` in `place`: what that held.
fn put<Held>(place: &mut Held, with: Held) -> Held {
    std::mem::replace(place, with)
}

fn swap_vectors(left: &mut Vec<u32>, right: &mut Vec<u32>) {
    std::mem::swap(left, right);
}

/// `with` assigned through `place`: whether its elements lie where they did.
fn assigned(place: &mut Vec<u32>, with: Vec<u32>) -> bool {
    let at = lies(&with);
    *place = with;
    lies(place) == at
}

fn vectors() {
    let (mut near, mut far) = (vec![1_u32, 2], vec![3_u32, 4, 5]);
    let (near_at, far_at) = (lies(&near), lies(&far));
    swap_vectors(&mut near, &mut far);
    println!(
        "swapped {near:?} {far:?} {} {}",
        lies(&near) == far_at,
        lies(&far) == near_at
    );
    exchanged(&mut near, &mut far);
    println!(
        "exchanged {near:?} {far:?} {} {}",
        lies(&near) == near_at,
        lies(&far) == far_at
    );
    let old = put(&mut near, far);
    println!(
        "put {near:?} {old:?} {} {}",
        lies(&near) == far_at,
        lies(&old) == near_at
    );
    println!("assigned {} {near:?}", assigned(&mut near, old));
    let taken = std::mem::take(&mut near);
    println!("taken {taken:?} {near:?} {}", lies(&taken) == near_at);
    let mut whole = vec![1_u32, 2, 3];
    let whole_at = lies(&whole);
    let rest = whole.split_off(0);
    println!(
        "split {whole:?} {rest:?} {} {} {}",
        lies(&whole) == whole_at,
        whole.capacity(),
        lies(&rest) == whole_at
    );
    let mut text = String::with_capacity(9);
    text.push_str("abc");
    let rest = text.split_off(0);
    println!(
        "split {text:?} {rest:?} {} {}",
        text.capacity(),
        rest.capacity()
    );
}

fn deques() {
    let vector = vec![1_u32, 2, 3];
    let at = lies(&vector);
    let mut near = VecDeque::from(vector);
    println!("deque {near:?} {}", front(&near) == at);
    let mut far: VecDeque<u32> = VecDeque::from(vec![7, 8]);
    let far_at = front(&far);
    exchanged(&mut near, &mut far);
    println!(
        "exchanged {near:?} {far:?} {} {}",
        front(&near) == far_at,
        front(&far) == at
    );
    let old = put(&mut near, far);
    println!(
        "put {near:?} {old:?} {} {}",
        front(&near) == at,
        front(&old) == far_at
    );
    near.pop_front();
    near.push_back(9);
    let vector = Vec::from(near);
    println!("vector {vector:?} {}", lies(&vector) == at);
    let heap = BinaryHeap::from(vector);
    let vector = heap.into_vec();
    println!("heap {vector:?} {}", lies(&vector) == at);
}

fn boxes() {
    let vector = vec![1_u32, 2, 3];
    let at = lies(&vector);
    let mut near = vector.into_boxed_slice();
    println!("boxed {near:?} {}", lies(&near) == at);
    let mut far: Box<[u32]> = Box::new([4, 5]);
    let far_at = lies(&far);
    exchanged(&mut near, &mut far);
    println!(
        "exchanged {near:?} {far:?} {} {}",
        lies(&near) == far_at,
        lies(&far) == at
    );
    let vector = far.into_vec();
    println!("vector {vector:?} {}", lies(&vector) == at);
    let boxed: Box<[u32]> = Box::from(vector);
    println!("from {boxed:?} {}", lies(&boxed) == at);
    let vector = Vec::from(boxed);
    println!("from {vector:?} {}", lies(&vector) == at);
    let array = Box::new([6_u32, 7]);
    let array_at = lies(&*array);
    let slice: Box<[u32]> = array;
    println!("slice {slice:?} {}", lies(&slice) == array_at);
    let vector = slice.into_vec();
    println!("vector {vector:?} {}", lies(&vector) == array_at);
}

fn collected() {
    let vector = vec![1_u32, 2, 3, 4];
    let at = lies(&vector);
    let same: Vec<u32> = vector.into_iter().collect();
    println!("same {same:?} {}", lies(&same) == at);
    let mut given = same.into_iter();
    given.next();
    let rest: Vec<u32> = given.collect();
    println!("rest {rest:?} {}", lies(&rest) == at);
    let mapped: Vec<i32> = rest.into_iter().map(u32::cast_signed).collect();
    println!("mapped {mapped:?} {}", lies(&mapped) == at);
}

pub fn main() {
    vectors();
    deques();
    boxes();
    collected();
}
