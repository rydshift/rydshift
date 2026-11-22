//! Covers: fixtures::object_drop_steps.
//! A boxed `FnOnce` object called once, which drops what its closure holds where Rust does; a
//! trait reaching two iterator supertraits through supertraits of the crate's; an `IndexMut`
//! object upcast to its `Index`; objects of `FusedIterator` and `TrustedLen`, stepped and handed
//! to generic code bound by them and by `Iterator`.

use std::iter::{FusedIterator, TrustedLen};
use std::ops::{Index, IndexMut};

/// Says when it is dropped.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// What maps once, consumed.
trait Once: FnOnce(u8) -> String {}

impl<F: FnOnce(u8) -> String> Once for F {}

fn once() {
    let noisy = Noisy("held");
    let once: Box<dyn Once> = Box::new(move |value: u8| format!("{} {value}", noisy.0));
    println!("{}", once(1));
    println!("after");
}

/// What is stepped from the back.
trait Backward: DoubleEndedIterator<Item = u8> {}

/// What knows how much is left.
trait Measured: ExactSizeIterator<Item = u8> {}

/// Both, through supertraits of the crate's.
trait Both: Backward + Measured {}

impl Backward for std::vec::IntoIter<u8> {}

impl Measured for std::vec::IntoIter<u8> {}

impl Both for std::vec::IntoIter<u8> {}

fn both() {
    let mut items: Box<dyn Both> = Box::new(vec![1_u8, 2, 3, 4].into_iter());
    println!("{:?} {:?} {}", items.next(), items.next_back(), items.len());
}

fn indexed() {
    let mut values = vec![10_u8, 20, 30];
    let lent: &mut dyn IndexMut<usize, Output = u8> = &mut values;
    *lent.index_mut(1) += 5;
    let shared: &dyn Index<usize, Output = u8> = lent;
    println!("{}", shared.index(2));
    println!("{values:?}");
}

fn stepped<I: FusedIterator<Item = u8> + ?Sized>(items: &mut I) -> (Option<u8>, Option<u8>) {
    (items.next(), items.next())
}

fn first<I: Iterator<Item = u8> + ?Sized>(items: &mut I) -> Option<u8> {
    items.next()
}

fn measured<I: TrustedLen<Item = u8> + ?Sized>(items: &I) -> (usize, Option<usize>) {
    items.size_hint()
}

fn markers() {
    let mut fused: Box<dyn FusedIterator<Item = u8>> = Box::new(vec![5_u8, 6, 7].into_iter());
    println!("{:?} {:?}", stepped(&mut *fused), first(&mut *fused));
    println!("{:?} {:?}", fused.next(), fused.next());
    let mut range = 0_u8..3;
    let trusted: &mut dyn TrustedLen<Item = u8> = &mut range;
    println!("{:?} {:?}", measured(trusted), trusted.next());
    println!("{:?}", first(trusted));
}

pub fn main() {
    once();
    both();
    indexed();
    markers();
}
