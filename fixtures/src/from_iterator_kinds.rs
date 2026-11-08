//! Standard `FromIterator` implementations selected through a generic bound.

use std::borrow::Cow;
use std::collections::BinaryHeap;

fn gathered<Item, Collection: FromIterator<Item>>(values: Vec<Item>) -> Collection {
    values.into_iter().collect()
}

pub fn main() {
    let text: Box<str> = gathered(vec!["ab", "cd"]);
    println!("box str {text}");

    let heap: BinaryHeap<i32> = gathered(vec![3, 1, 2]);
    println!("heap {:?}", heap.into_sorted_vec());

    let pair: (Vec<i32>, Vec<i32>) = gathered(vec![(1, 2), (3, 4)]);
    println!("tuple {pair:?}");

    let cow: Cow<'static, [i32]> = gathered(vec![5, 6]);
    println!("cow {cow:?}");

    let string: String = gathered(vec![Box::<str>::from("hi"), Box::<str>::from("!")]);
    println!("string {string}");

    let boxed: Box<[i32]> = gathered(vec![7, 8]);
    println!("box slice {boxed:?}");
}
