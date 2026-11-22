//! Covers: fixtures::held_supertrait_objects.
//! Trait objects of traits whose supertrait's methods take the value by value: an index, an
//! operator, `Not` left open by the trait, `Termination` and `IntoIterator`, directly and through
//! another trait. Each calls its own methods, is upcast behind a reference, a box and an `Rc`, is
//! handed to generic code bound by the supertrait and by its own trait, and is dropped.

use std::ops::{Neg, Not, Range, Sub};
use std::process::{ExitCode, Termination};
use std::rc::Rc;
use std::slice::SliceIndex;

trait Picker: SliceIndex<str, Output = str> {
    fn label(&self) -> char;
}

impl Picker for Range<usize> {
    fn label(&self) -> char {
        'p'
    }
}

/// A number that says when it is dropped.
struct Loud(i64);

impl Neg for Loud {
    type Output = i64;

    fn neg(self) -> i64 {
        -self.0
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Negated: Neg<Output = i64> {
    fn base(&self) -> i64;
}

impl Negated for Loud {
    fn base(&self) -> i64 {
        self.0
    }
}

trait Lessened: Sub<u8, Output = u8> {
    fn half(&self) -> u8;
}

impl Lessened for u8 {
    fn half(&self) -> u8 {
        *self / 2
    }
}

trait Flipped: Not {
    fn held(&self) -> bool;
}

impl Flipped for bool {
    fn held(&self) -> bool {
        *self
    }
}

trait Ended: Termination {
    fn code(&self) -> u8;
}

impl Ended for ExitCode {
    fn code(&self) -> u8 {
        1
    }
}

trait Listed: IntoIterator<Item = char, IntoIter = std::vec::IntoIter<char>> {
    fn count(&self) -> usize;
}

impl Listed for Vec<char> {
    fn count(&self) -> usize {
        self.len()
    }
}

trait Deep: Listed {}

impl Deep for Vec<char> {}

fn size<T: ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn picked<I: SliceIndex<str> + ?Sized>(index: &I) -> usize {
    size(index)
}

fn labeled<P: Picker + ?Sized>(picker: &P) -> (char, usize) {
    (picker.label(), picked(picker))
}

fn negatable<T: Neg<Output = i64> + ?Sized>(value: &T) -> usize {
    size(value)
}

fn based<T: Negated + ?Sized>(value: &T) -> (i64, usize) {
    (value.base(), negatable(value))
}

fn lessened<T: Sub<u8, Output = u8> + ?Sized>(value: &T) -> usize {
    size(value)
}

fn flippable<T: Not<Output = bool> + ?Sized>(value: &T) -> usize {
    size(value)
}

fn ending<T: Termination + ?Sized>(value: &T) -> usize {
    size(value)
}

fn stepped<T: IntoIterator<Item = char> + ?Sized>(value: &T, iterator: T::IntoIter) -> String {
    format!("{} {}", size(value), iterator.collect::<String>())
}

fn counted<T: Listed + ?Sized>(value: &T, iterator: std::vec::IntoIter<char>) -> String {
    format!("{} {}", value.count(), stepped(value, iterator))
}

pub fn main() {
    let picker: Box<dyn Picker> = Box::new(1..2);
    println!("{} {:?}", picker.label(), labeled(&*picker));
    let picker_up: Box<dyn SliceIndex<str, Output = str>> = picker;
    println!("{}", picked(&*picker_up));
    let loud: Box<dyn Negated> = Box::new(Loud(3));
    println!("{:?}", based(&*loud));
    let loud_up: Box<dyn Neg<Output = i64>> = loud;
    println!("{}", negatable(&*loud_up));
    drop(loud_up);
    let shared: Rc<dyn Negated> = Rc::new(Loud(4));
    let shared_up: Rc<dyn Neg<Output = i64>> = shared.clone();
    drop(shared);
    println!("{}", negatable(&*shared_up));
    drop(shared_up);
    let lessened_value: &dyn Lessened = &9;
    let lessened_up: &dyn Sub<u8, Output = u8> = lessened_value;
    println!("{} {}", lessened_value.half(), lessened(lessened_up));
    let flipped: &dyn Flipped<Output = bool> = &false;
    let flipped_up: &dyn Not<Output = bool> = flipped;
    println!("{} {}", flipped.held(), flippable(flipped_up));
    let ended: &dyn Ended = &ExitCode::FAILURE;
    let ended_up: &dyn Termination = ended;
    println!("{} {}", ended.code(), ending(ended_up));
    let deep: Box<dyn Deep> = Box::new(vec!['a', 'b']);
    println!("{}", counted(&*deep, vec!['c'].into_iter()));
    let listed: &dyn Listed = &*deep;
    println!("{}", counted(listed, vec!['d', 'e'].into_iter()));
}
