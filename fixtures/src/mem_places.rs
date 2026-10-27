//! `std::mem` on places: `replace`, `take` and `swap` of values, of a struct, and of a vector,
//! a string and a box, which hold what they own, through mutable references; an assignment
//! through one, which changes what the caller holds; `forget`, after which a value is never
//! dropped; and `drop`, which drops one where the call is.

use std::mem;

#[derive(Debug, Default, Clone, PartialEq)]
struct Pair {
    left: i32,
    right: i32,
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn reset(count: &mut u32) -> u32 {
    mem::replace(count, 0)
}

fn set(text: &mut String, values: &mut Vec<i32>, boxed: &mut Box<i32>, replacement: Box<i32>) {
    *text = String::from("set");
    *values = vec![4, 5];
    *boxed = replacement;
}

fn swap_ends(pair: &mut Pair) {
    mem::swap(&mut pair.left, &mut pair.right);
}

pub fn main() {
    let mut count = 7;
    let old = reset(&mut count);
    println!("{} {}", old, count);

    let mut pair = Pair { left: 1, right: 2 };
    swap_ends(&mut pair);
    let taken = mem::take(&mut pair);
    println!("{:?} {:?}", taken, pair);

    let mut first = Pair { left: 3, right: 4 };
    let mut second = Pair::default();
    mem::swap(&mut first, &mut second);
    println!("{:?} {:?}", first, second);

    let mut values = vec![1, 2, 3];
    let previous = mem::replace(&mut values, vec![9]);
    values.push(10);
    println!("{:?} {:?}", previous, values);
    let emptied = mem::take(&mut values);
    println!("{:?} {:?} {}", emptied, values, values.is_empty());

    let mut other = vec![5];
    let mut more = vec![6, 7];
    mem::swap(&mut other, &mut more);
    println!("{:?} {:?}", other, more);

    let mut text = String::from("before");
    let was = mem::replace(&mut text, String::from("after"));
    text.push('!');
    text += "?";
    let suffix = String::from("…");
    text += &suffix;
    println!("{} {}", was, text);
    let mut left = String::from("l");
    let mut right = String::from("r");
    mem::swap(&mut left, &mut right);
    println!("{} {}", left, right);
    let taken_text = mem::take(&mut left);
    println!("{:?} {:?}", taken_text, left);

    let mut boxed = Box::new(1);
    let unboxed = mem::replace(&mut boxed, Box::new(2));
    println!("{} {}", unboxed, boxed);

    let mut assigned_text = String::from("unset");
    let mut assigned_values = vec![1];
    let mut assigned_box = Box::new(0);
    set(
        &mut assigned_text,
        &mut assigned_values,
        &mut assigned_box,
        Box::new(6),
    );
    println!("{} {:?} {}", assigned_text, assigned_values, assigned_box);

    mem::forget(Noisy("forgotten"));
    let dropped = Noisy("dropped");
    println!("before drop");
    drop(dropped);
    println!("after drop");
    drop(values);
    println!("main ends");
}
