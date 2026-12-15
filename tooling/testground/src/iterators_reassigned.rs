//! Covers: fixtures::reassigned_iterators.
//! Another reference assigned through a generic `&mut I`, where `I` is itself a `&mut` of an
//! iterator: the place then holds the other borrow, and the iterator it held is left where it
//! stood. The same through `mem::replace` and `mem::swap`, of a generic field, and of a value
//! that is no iterator.

use std::mem;

fn assigned<Item>(slot: &mut Item, other: Item) {
    *slot = other;
}

fn stepped<Walked: Iterator<Item = u32>>(slot: &mut Walked, mut other: Walked) -> [Option<u32>; 3] {
    let first = slot.next();
    let beside = other.next();
    *slot = other;
    [first, beside, slot.next()]
}

struct Holder<Walked> {
    walked: Walked,
    count: u8,
}

impl<Walked: Iterator<Item = u32>> Holder<Walked> {
    fn turned(&mut self, other: Walked) -> Option<u32> {
        self.walked = other;
        self.count += 1;
        self.walked.next()
    }
}

fn swapped<Walked: Iterator<Item = u32>>(
    left: &mut Walked,
    right: &mut Walked,
) -> (Option<u32>, Option<u32>) {
    mem::swap(left, right);
    (left.next(), right.next())
}

pub fn main() {
    let mut low = 1..10_u32;
    let mut high = 100..110_u32;
    {
        let mut slot = &mut low;
        println!("{:?}", stepped(&mut slot, &mut high));
        println!("{:?}", slot.next());
    }
    println!("{low:?} {high:?}");

    let mut first = vec![1_u32, 2, 3].into_iter();
    let mut second = vec![7_u32, 8, 9].into_iter();
    {
        let mut slot = &mut first;
        assigned(&mut slot, &mut second);
        println!("{:?}", slot.next());
    }
    println!("{:?} {:?}", first.as_slice(), second.as_slice());

    {
        let mut held = Holder {
            walked: &mut first,
            count: 0,
        };
        println!("{:?}", held.walked.next());
        println!("{:?} {}", held.turned(&mut second), held.count);
    }
    println!("{:?} {:?}", first.as_slice(), second.as_slice());

    {
        let mut left = &mut low;
        let mut right = &mut high;
        println!("{:?}", swapped(&mut left, &mut right));
        println!("{:?} {:?}", left.next(), right.next());
    }
    println!("{low:?} {high:?}");

    let mut one = String::from("one");
    let mut two = String::from("two");
    {
        let mut slot = &mut one;
        assigned(&mut slot, &mut two);
        slot.push('!');
    }
    println!("{one} {two}");

    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(0..3_u32);
    let mut other: Box<dyn Iterator<Item = u32>> = Box::new([40_u32, 41].into_iter());
    {
        let mut slot = &mut boxed;
        println!("{:?}", stepped(&mut slot, &mut other));
    }
    println!("{:?} {:?}", boxed.next(), other.next());
}
