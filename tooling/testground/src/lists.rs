//! Covers: fixtures::linked_lists.
//! `LinkedList`: every method, what its iterators write, clones, comparisons and hashes, the order
//! its elements drop in, and the panics of `split_off` and `remove`.

use std::collections::LinkedList;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// What says when it is dropped.
#[derive(Clone, Debug, PartialEq)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn methods() {
    let mut list: LinkedList<u32> = LinkedList::new();
    list.push_back(2);
    list.push_back(3);
    list.push_front(1);
    println!(
        "{list:?} {} {:?} {:?}",
        list.len(),
        list.front(),
        list.back()
    );
    if let Some(front) = list.front_mut() {
        *front = 10;
    }
    if let Some(back) = list.back_mut() {
        *back += 30;
    }
    println!("{list:?} {} {}", list.contains(&2), list.contains(&5));
    let mut other: LinkedList<u32> = [7, 8].into_iter().collect();
    list.append(&mut other);
    println!("{list:?} {other:?} {}", other.is_empty());
    let tail = list.split_off(2);
    println!("{list:?} {tail:?}");
    let (front, back) = (list.pop_front(), list.pop_back());
    println!("{front:?} {back:?} {list:?}");
    println!("{:?}", list.pop_back());
    list.extend([4, 5, 6]);
    list.extend(&[7]);
    println!("{list:?}");
    for value in list.iter_mut() {
        *value *= 2;
    }
    println!("{:?}", list.iter().rev().collect::<Vec<_>>());
    println!("{:?}", list.iter().map(|value| value + 1).sum::<u32>());
    list.retain(|value| *value != 10);
    println!("{list:?}");
    println!("{:?}", list.remove(1));
    list.clear();
    println!("{list:?} {}", list.len());
}

fn iterators() {
    let list: LinkedList<char> = "abcd".chars().collect();
    let mut iter = list.iter();
    println!("{:?}", iter.next());
    println!("{iter:?} {:?}", iter.size_hint());
    let back = iter.next_back();
    println!("{back:?} {iter:?}");
    let mut owned = list.clone().into_iter();
    owned.next();
    println!("{owned:?} {}", owned.len());
    let mut changed = list.clone();
    let mut each = changed.iter_mut();
    each.next();
    println!("{each:?}");
    println!("{:?}", list.iter().clone().collect::<String>());
}

fn compared() {
    let first: LinkedList<i32> = [1, 2, 3].into_iter().collect();
    let second: LinkedList<i32> = [1, 2, 4].into_iter().collect();
    println!(
        "{} {:?} {:?}",
        first == second,
        first.cmp(&second),
        first.partial_cmp(&second)
    );
    println!("{}", hashed(&first) == hashed(&first.clone()));
    let mut target: LinkedList<i32> = [9, 9, 9, 9].into_iter().collect();
    target.clone_from(&first);
    println!("{target:?}");
    println!("{:?}", LinkedList::<u8>::default());
}

fn dropped() {
    let mut list = LinkedList::new();
    list.push_back(Loud("first"));
    list.push_back(Loud("second"));
    list.push_front(Loud("zeroth"));
    let taken = list.pop_back();
    println!("taken {taken:?}");
    drop(taken);
    let mut copy = list.clone();
    copy.clone_from(&list);
    println!("cloned");
    drop(list);
    println!("end {}", copy.len());
}

pub fn main() {
    methods();
    iterators();
    compared();
    dropped();
}

/// Splitting past its end panics.
pub fn panic_case_split_off_past_end() {
    let mut list: LinkedList<u8> = [1, 2].into_iter().collect();
    let _ = list.split_off(3);
}

/// Removing past its end panics.
pub fn panic_case_remove_past_end() {
    let mut list: LinkedList<u8> = [1].into_iter().collect();
    let _ = list.remove(1);
}
