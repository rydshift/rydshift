//! Trait objects of traits of the crate's whose supertrait is a trait of the standard library's
//! whose methods take the value by value: an index, an operator, `Not` left open by the trait,
//! `Termination` and `IntoIterator`, directly and through another trait. Each object calls its
//! own methods, is upcast to the supertrait's object behind a reference, a box and an `Rc`, is
//! handed to generic code bound by the supertrait and by its own trait, which hands it on to the
//! first, and is dropped. Rust calls no method of the supertrait through the object.

use std::ops::{Add, Neg, Not, Range};
use std::process::{ExitCode, Termination};
use std::rc::Rc;
use std::slice::SliceIndex;

/// What picks bytes out of a slice.
trait Picker: SliceIndex<[u8], Output = [u8]> {
    fn label(&self) -> char;
}

impl Picker for Range<usize> {
    fn label(&self) -> char {
        'r'
    }
}

/// What negates to a number, and has one.
trait Negated: Neg<Output = i32> {
    fn base(&self) -> i32;
}

impl Negated for i32 {
    fn base(&self) -> i32 {
        *self
    }
}

/// A number that says when it is dropped.
struct Loud(i32);

impl Neg for Loud {
    type Output = i32;

    fn neg(self) -> i32 {
        -self.0
    }
}

impl Negated for Loud {
    fn base(&self) -> i32 {
        self.0
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop loud {}", self.0);
    }
}

/// What adds a number to itself.
trait Summed: Add<i32, Output = i32> {
    fn twice(&self) -> i32;
}

impl Summed for i32 {
    fn twice(&self) -> i32 {
        *self * 2
    }
}

/// What flips, to whatever its object says.
trait Flipped: Not {
    fn held(&self) -> bool;
}

impl Flipped for bool {
    fn held(&self) -> bool {
        *self
    }
}

/// What ends a process with a code.
trait Ended: Termination {
    fn code(&self) -> u8;
}

impl Ended for ExitCode {
    fn code(&self) -> u8 {
        3
    }
}

/// What makes an iterator of bytes.
trait Listed: IntoIterator<Item = u8, IntoIter = std::vec::IntoIter<u8>> {
    fn count(&self) -> usize;
}

impl Listed for Vec<u8> {
    fn count(&self) -> usize {
        self.len()
    }
}

/// A listing by another name.
trait Deep: Listed {}

impl Deep for Vec<u8> {}

fn measured<I: SliceIndex<[u8]> + ?Sized>(index: &I) -> usize {
    std::mem::size_of_val(index)
}

fn labeled<P: Picker + ?Sized>(picker: &P) -> (char, usize) {
    (picker.label(), measured(picker))
}

fn negatable<T: Neg<Output = i32> + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn based<T: Negated + ?Sized>(value: &T) -> (i32, usize) {
    (value.base(), negatable(value))
}

fn addable<T: Add<i32, Output = i32> + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn flippable<T: Not<Output = bool> + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn ending<T: Termination + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn listing<T: IntoIterator<Item = u8> + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

/// What the iterator an `IntoIterator` makes steps, given in its place.
fn stepped<T: IntoIterator<Item = u8> + ?Sized>(_value: &T, iterator: T::IntoIter) -> Vec<u8> {
    iterator.collect()
}

fn counted<T: Listed + ?Sized>(value: &T) -> (usize, usize) {
    (value.count(), listing(value))
}

fn pickers() {
    let picker: &dyn Picker = &(1..3);
    println!("{} {:?}", picker.label(), labeled(picker));
    let up: &dyn SliceIndex<[u8], Output = [u8]> = picker;
    println!("{}", measured(up));
    let boxed: Box<dyn Picker> = Box::new(0..1);
    println!("{:?}", labeled(&*boxed));
    let boxed_up: Box<dyn SliceIndex<[u8], Output = [u8]>> = boxed;
    println!("{}", measured(&*boxed_up));
}

fn operators() {
    let negated: &dyn Negated = &5;
    println!(
        "{} {:?} {}",
        negated.base(),
        based(negated),
        negatable(negated)
    );
    let negated_up: &dyn Neg<Output = i32> = negated;
    println!("{}", negatable(negated_up));
    let loud: Box<dyn Negated> = Box::new(Loud(7));
    println!("{:?}", based(&*loud));
    let loud_up: Box<dyn Neg<Output = i32>> = loud;
    println!("{}", negatable(&*loud_up));
    drop(loud_up);
    let shared: Rc<dyn Negated> = Rc::new(Loud(8));
    let shared_up: Rc<dyn Neg<Output = i32>> = shared.clone();
    println!("{} {}", Rc::strong_count(&shared), negatable(&*shared_up));
    drop(shared);
    println!("kept");
    drop(shared_up);
    let summed: Box<dyn Summed> = Box::new(4);
    println!("{} {}", summed.twice(), addable(&*summed));
    let summed_up: Box<dyn Add<i32, Output = i32>> = summed;
    println!("{}", addable(&*summed_up));
    let flipped: &dyn Flipped<Output = bool> = &true;
    println!("{} {}", flipped.held(), flippable(flipped));
    let flipped_up: &dyn Not<Output = bool> = flipped;
    println!("{}", flippable(flipped_up));
}

fn ends() {
    let ended: Box<dyn Ended> = Box::new(ExitCode::SUCCESS);
    println!("{} {}", ended.code(), ending(&*ended));
    let ended_up: &dyn Termination = &*ended;
    println!("{}", ending(ended_up));
}

fn lists() {
    let listed: &dyn Listed = &vec![1_u8, 2];
    println!(
        "{} {:?} {}",
        listed.count(),
        counted(listed),
        listing(listed)
    );
    println!("{:?}", stepped(listed, vec![3, 4].into_iter()));
    let listed_up: &dyn IntoIterator<Item = u8, IntoIter = std::vec::IntoIter<u8>> = listed;
    println!("{}", listing(listed_up));
    let deep: Box<dyn Deep> = Box::new(vec![5, 6, 7]);
    println!("{:?} {}", counted(&*deep), listing(&*deep));
    println!("{:?}", stepped(&*deep, vec![8].into_iter()));
}

pub fn main() {
    pickers();
    operators();
    ends();
    lists();
}
