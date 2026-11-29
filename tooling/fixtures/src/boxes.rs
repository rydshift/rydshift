//! Boxes: a type that holds itself through one, a value read and written through one, a clone
//! that holds a value of its own, the impls a box forwards to its value, and the drop of what a
//! box holds where the box is dropped, also as a panic unwinds, and what a leaked box held.

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn list(values: &[i32]) -> List {
    let mut built = List::Nil;
    for value in values.iter().rev() {
        built = List::Cons(*value, Box::new(built));
    }
    built
}

fn sum(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + sum(rest),
        List::Nil => 0,
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Tree {
    value: i32,
    left: Option<Box<Tree>>,
    right: Option<Box<Tree>>,
}

fn insert(tree: Option<Box<Tree>>, value: i32) -> Option<Box<Tree>> {
    match tree {
        None => Some(Box::new(Tree {
            value,
            left: None,
            right: None,
        })),
        Some(node) => {
            let Tree {
                value: here,
                left,
                right,
            } = *node;
            let (left, right) = if value < here {
                (insert(left, value), right)
            } else {
                (left, insert(right, value))
            };
            Some(Box::new(Tree {
                value: here,
                left,
                right,
            }))
        }
    }
}

fn in_order(tree: &Option<Box<Tree>>, into: &mut Vec<i32>) {
    if let Some(node) = tree {
        in_order(&node.left, into);
        into.push(node.value);
        in_order(&node.right, into);
    }
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Holder {
    held: Box<Noisy>,
}

fn consume(holder: Holder) {
    println!("consume {}", holder.held.0);
}

/// What a box held, leaked: a value, an object, a slice, a vector and a function, each borrowed for good
/// and written through the borrow, which nothing drops.
fn leaked() {
    let count: &'static mut u32 = Box::leak(Box::new(4));
    *count += 1;
    let again: &u32 = count;
    println!("leaked {again}");
    let words: &'static mut Vec<&str> = Box::leak(Box::new(vec!["a"]));
    words.push("b");
    println!("leaked {words:?}");
    let slice: &'static mut [u8] = Box::leak(vec![3_u8, 1, 2].into_boxed_slice());
    slice.sort_unstable();
    if let Some(first) = slice.first_mut() {
        *first = 9;
    }
    println!("leaked {slice:?}");
    let vector: &'static mut [u8] = vec![5_u8, 4].leak();
    vector.sort_unstable();
    println!("leaked {vector:?}");
    let mut calls = 0_u32;
    let counting: &mut dyn FnMut() -> u32 = Box::leak(Box::new(move || {
        calls += 1;
        calls
    }));
    counting();
    println!("leaked {}", counting());
    println!("leaked {}", called_twice(counting));
}

/// Calls a function twice through a borrow of it, which a call hands as a reborrow.
fn called_twice(function: &mut dyn FnMut() -> u32) -> u32 {
    function();
    function()
}

pub fn main() {
    let numbers = list(&[1, 2, 3, 4]);
    println!("{:?}", numbers);
    println!("sum {}", sum(&numbers));

    let mut tree = None;
    for value in [5, 2, 8, 1, 9, 3] {
        tree = insert(tree, value);
    }
    let mut ordered = Vec::new();
    in_order(&tree, &mut ordered);
    println!("in order {:?}", ordered);
    let copy = tree.clone();
    println!("clone equal {}", copy == tree);

    let mut counter = Box::new(5);
    *counter += 10;
    *counter = -*counter;
    println!("counter {}", counter);

    let original = Box::new(vec![1, 2]);
    let mut cloned = original.clone();
    cloned.push(3);
    println!("original {:?} cloned {:?}", original, cloned);

    println!(
        "{:?} {} {:#?}",
        Box::new(Some(3)),
        Box::new(7),
        Box::new((1, 'a'))
    );
    println!(
        "{} {}",
        Box::new(1) < Box::new(2),
        Box::new(4) == Box::new(4)
    );
    println!("{:?}", Box::new(3).cmp(&Box::new(9)));
    let nested: Box<Box<i32>> = Box::new(Box::new(-1));
    println!("nested {} {}", nested, **nested + 1);

    let boxed_slice: Box<[Noisy]> = Box::new([Noisy("slice first"), Noisy("slice second")]);
    println!("boxed slice {}", boxed_slice.len());
    drop(boxed_slice);

    let first = Box::new(Noisy("first"));
    {
        let _inner = Box::new(Noisy("inner"));
        println!("inner scope ends");
    }
    consume(Holder {
        held: Box::new(Noisy("consumed")),
    });
    let pair = (Box::new(Noisy("left")), Box::new(Noisy("right")));
    println!("{} {} {}", first.0, pair.0.0, pair.1.0);
    leaked();
    println!("main ends");
}

pub fn panic_case_boxed_value_dropped_while_unwinding() {
    let _guard = Box::new(Noisy("guard"));
    let boxed = Box::new(3);
    if *boxed == 3 {
        panic!("boxed {}", boxed);
    }
}
