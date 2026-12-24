//! Covers: fixtures::framed_layouts.
//! Methods of the program's impls of the standard library's traits that read what their own type
//! parameters are, reached through the library's own calls of them, which hand no layout of
//! those: `count`, `sum` and `last` calling the program's `fold`, a set's hashing calling the
//! program's `hash`, and the same from generic code at each of its instances.

use std::any::type_name;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

struct Countdown<Item> {
    left: u8,
    each: Item,
}

impl<Item: Copy> Iterator for Countdown<Item> {
    type Item = Item;

    fn next(&mut self) -> Option<Item> {
        let next = self.left.checked_sub(1)?;
        self.left = next;
        Some(self.each)
    }

    #[expect(
        clippy::while_let_on_iterator,
        reason = "the fold calls `next` through the iterator it measures, as written"
    )]
    fn fold<Folded, Step>(mut self, init: Folded, mut step: Step) -> Folded
    where
        Step: FnMut(Folded, Item) -> Folded,
    {
        println!(
            "fold into {} {}",
            type_name::<Folded>(),
            std::mem::size_of::<Folded>()
        );
        let mut accumulated = init;
        while let Some(item) = self.next() {
            accumulated = step(accumulated, item);
        }
        accumulated
    }
}

#[derive(PartialEq, Eq)]
struct Key {
    id: u8,
}

impl Hash for Key {
    fn hash<Hashing: Hasher>(&self, state: &mut Hashing) {
        println!("hash with {}", type_name::<Hashing>());
        state.write_u8(self.id);
    }
}

fn summed<Total: Copy + std::iter::Sum<Total>>(each: Total) -> Total {
    Countdown { left: 3, each }.sum::<Total>()
}

pub fn main() {
    println!(
        "count {}",
        Countdown {
            left: 3,
            each: 1_u8
        }
        .count()
    );
    println!(
        "sum {}",
        Countdown {
            left: 4,
            each: 2_u8
        }
        .sum::<u8>()
    );
    println!("last {:?}", Countdown { left: 2, each: 'x' }.last());
    let mut keys = HashSet::new();
    println!("inserted {}", keys.insert(Key { id: 1 }));
    println!("again {}", keys.insert(Key { id: 1 }));
    println!("summed {}", summed(5_u8));
    println!("summed {}", summed(7_u32));
}
