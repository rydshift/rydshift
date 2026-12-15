//! Covers: fixtures::lent_slices.
//! A slice a generic wrapper lends through `DerefMut` of what it holds, written an element at a
//! time, by range, sorted, swapped and iterated: each write reaches the one vector, however many
//! wrappers stand between.

use std::ops::{Deref, DerefMut};

struct Counted<Held> {
    held: Held,
    lent: u32,
}

impl<Held: Deref> Deref for Counted<Held> {
    type Target = Held::Target;

    fn deref(&self) -> &Held::Target {
        &self.held
    }
}

impl<Held: DerefMut> DerefMut for Counted<Held> {
    fn deref_mut(&mut self) -> &mut Held::Target {
        self.lent += 1;
        &mut self.held
    }
}

fn counted<Held>(held: Held) -> Counted<Held> {
    Counted { held, lent: 0 }
}

fn filled<Lender: DerefMut<Target = [u32]>>(lender: &mut Lender) -> u32 {
    let lent = &mut **lender;
    for (index, place) in (0_u32..).zip(lent.iter_mut()) {
        *place = index * index % 7;
    }
    lent[0] = 50;
    lent.swap(0, 2);
    lent[1..4].copy_from_slice(&[9, 8, 7]);
    lent.sort_unstable();
    lent.iter().sum()
}

pub fn main() {
    let mut wrapped = counted(vec![0_u32; 8].into_boxed_slice());
    println!("{} {}", filled(&mut wrapped), wrapped.lent);
    println!("{:?}", wrapped.held);
    let mut twice = counted(counted(&mut *wrapped.held));
    println!("{} {}", filled(&mut twice), twice.lent);
    twice[7] = 1000;
    println!("{:?} {}", &twice[5..], twice.held.lent);
    let mut vector = counted(vec![3_u32, 1, 2]);
    vector.held.push(0);
    vector.sort_unstable();
    for place in vector.iter_mut() {
        *place += 1;
    }
    println!("{:?} {}", vector.held, vector.lent);
    let mut large = counted(vec![1_u32; 2000].into_boxed_slice());
    for index in 0..large.len() {
        large[index] += u32::try_from(index).unwrap_or(0);
    }
    println!("{} {}", large.iter().sum::<u32>(), large.lent);
}
