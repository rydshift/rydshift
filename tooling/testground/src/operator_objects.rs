//! Covers: fixtures::dyn_operators.
//! Trait objects of the comparison, dereference, indexing and operator traits: compared, ordered,
//! dereferenced, indexed and assigned through, each a value of the crate's or the standard
//! library's behind a box or a reference.

use std::cmp::Ordering;
use std::ops::{AddAssign, Deref, DerefMut, Index, IndexMut, MulAssign};

/// What counts by its own rules.
#[derive(Debug, PartialEq, PartialOrd)]
struct Score(u32);

impl PartialEq<u32> for Score {
    fn eq(&self, other: &u32) -> bool {
        self.0 == *other
    }
}

impl PartialOrd<u32> for Score {
    fn partial_cmp(&self, other: &u32) -> Option<Ordering> {
        self.0.partial_cmp(other)
    }
}

impl AddAssign<u32> for Score {
    fn add_assign(&mut self, other: u32) {
        self.0 += other * 2;
    }
}

/// What holds a word and lends it.
struct Holder(String);

impl Deref for Holder {
    type Target = String;

    fn deref(&self) -> &String {
        &self.0
    }
}

impl DerefMut for Holder {
    fn deref_mut(&mut self) -> &mut String {
        &mut self.0
    }
}

/// What indexes from the end.
struct Backwards(Vec<u8>);

impl Index<usize> for Backwards {
    type Output = u8;

    fn index(&self, index: usize) -> &u8 {
        &self.0[self.0.len() - 1 - index]
    }
}

impl IndexMut<usize> for Backwards {
    fn index_mut(&mut self, index: usize) -> &mut u8 {
        let last = self.0.len() - 1;
        &mut self.0[last - index]
    }
}

fn compared(equal: &dyn PartialEq<u32>, ordered: &dyn PartialOrd<u32>) {
    println!("{} {} {}", equal.eq(&3), equal.ne(&3), ordered.lt(&10));
    println!(
        "{:?} {} {}",
        ordered.partial_cmp(&3),
        ordered.ge(&3),
        ordered.gt(&3)
    );
}

fn dereferenced(held: &dyn Deref<Target = String>, changed: &mut dyn DerefMut<Target = String>) {
    println!("{} {}", held.len(), held.as_str());
    changed.push_str(" more");
    println!("{}", changed.as_str());
}

fn indexed(values: &dyn Index<usize, Output = u8>, changed: &mut dyn IndexMut<usize, Output = u8>) {
    println!("{} {}", values[0], values[1]);
    changed[0] = 99;
    println!("{}", changed[0]);
}

fn assigned(sum: &mut dyn AddAssign<u32>, product: &mut dyn MulAssign<i64>) {
    *sum += 5;
    *product *= 3;
}

pub fn main() {
    let score = Score(3);
    compared(&score, &score);
    compared(&3_u32, &4_u32);
    let boxed: Box<dyn PartialEq<u32>> = Box::new(Score(7));
    println!("{}", boxed.eq(&7));
    let holder = Holder(String::from("held"));
    let mut changed = Holder(String::from("changed"));
    dereferenced(&holder, &mut changed);
    println!("{}", changed.0);
    let mut boxed_string: Box<String> = Box::new(String::from("boxed"));
    dereferenced(&Box::new(String::from("standard")), &mut boxed_string);
    println!("{boxed_string}");
    let backwards = Backwards(vec![1, 2, 3]);
    let mut target = Backwards(vec![4, 5, 6]);
    indexed(&backwards, &mut target);
    println!("{:?}", target.0);
    let mut vector = vec![7_u8, 8];
    indexed(&vec![1_u8, 2], &mut vector);
    println!("{vector:?}");
    let mut sum = Score(1);
    let mut product = 2_i64;
    assigned(&mut sum, &mut product);
    let mut plain = 10_u32;
    assigned(&mut plain, &mut product);
    println!("{sum:?} {product} {plain}");
}
