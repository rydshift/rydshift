//! What a `DerefMut`, an `IndexMut` or a `SliceIndex` lends where generic code names it by the
//! bound alone: written whole, written into, lent again by a wrapper of the program's, and held by
//! code that knows the type it is.

use std::cell::RefCell;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::slice::SliceIndex;

/// A pointer of the program's to a value it holds.
struct Guard<T> {
    held: T,
    lent: u32,
}

impl<T> Guard<T> {
    fn new(held: T) -> Self {
        Guard { held, lent: 0 }
    }
}

impl<T> Deref for Guard<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.held
    }
}

impl<T> DerefMut for Guard<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.lent += 1;
        &mut self.held
    }
}

/// A pointer to what another pointer reaches.
struct Wrap<P> {
    inner: P,
    lent: u32,
}

impl<P: Deref> Deref for Wrap<P> {
    type Target = P::Target;

    fn deref(&self) -> &P::Target {
        &self.inner
    }
}

impl<P: DerefMut> DerefMut for Wrap<P> {
    fn deref_mut(&mut self) -> &mut P::Target {
        self.lent += 1;
        &mut self.inner
    }
}

fn wrap<P>(inner: P) -> Wrap<P> {
    Wrap { inner, lent: 0 }
}

/// A container that counts what it lends of another.
struct Tallied<C> {
    inner: C,
    lent: u32,
}

impl<K, C: Index<K>> Index<K> for Tallied<C> {
    type Output = C::Output;

    fn index(&self, key: K) -> &C::Output {
        &self.inner[key]
    }
}

impl<K, C: IndexMut<K>> IndexMut<K> for Tallied<C> {
    fn index_mut(&mut self, key: K) -> &mut C::Output {
        self.lent += 1;
        &mut self.inner[key]
    }
}

fn reset<P: DerefMut<Target: Default + Sized>>(mut pointer: P) -> P {
    *pointer = Default::default();
    pointer
}

fn taken<P: DerefMut<Target: Default + Sized>>(pointer: &mut P) -> P::Target {
    std::mem::take(&mut **pointer)
}

fn put<T, P: DerefMut<Target = T>>(pointer: &mut P, value: T) -> T {
    std::mem::replace(pointer.deref_mut(), value)
}

fn pushed(pointer: &mut impl DerefMut<Target = Vec<u8>>, value: u8) -> usize {
    pointer.push(value);
    pointer.len()
}

fn doubled(pointer: &mut impl DerefMut<Target = [u32]>) -> u32 {
    for value in pointer.iter_mut() {
        *value *= 2;
    }
    pointer.swap(0, 1);
    pointer.iter().sum()
}

fn cleared<K, C: IndexMut<K, Output: Default + Sized>>(container: &mut C, key: K) {
    container[key] = Default::default();
}

fn stored<K, V, C: IndexMut<K, Output = V>>(container: &mut C, key: K, value: V) -> V {
    std::mem::replace(&mut container[key], value)
}

fn reached<I: SliceIndex<[u32], Output = u32>>(values: &mut [u32], index: I) -> Option<u32> {
    let value = values.get_mut(index)?;
    *value += 100;
    Some(*value)
}

fn emptied<T, I: SliceIndex<[T], Output: Default + Sized>>(values: &mut [T], index: I) -> bool {
    match values.get_mut(index) {
        Some(value) => {
            *value = Default::default();
            true
        }
        None => false,
    }
}

fn length<T, I: SliceIndex<[T], Output = [T]>>(values: &mut [T], index: I) -> usize {
    let part = &mut values[index];
    part.reverse();
    part.len()
}

fn optional<P: DerefMut<Target: Default + Sized>>(pointer: &mut Option<P>) -> bool {
    match pointer.as_deref_mut() {
        Some(value) => {
            *value = Default::default();
            true
        }
        None => false,
    }
}

pub fn main() {
    println!(
        "{:?} {}",
        *reset(Box::new(7)),
        *reset(Box::new(String::from("text")))
    );
    println!("{:?}", *reset(Guard::new(vec![1, 2])));
    println!("{:?}", *reset(wrap(Guard::new((1, 'a')))));
    let cell = RefCell::new(vec![String::from("held")]);
    println!("{:?}", reset(cell.borrow_mut()).len());
    println!("{:?}", cell.borrow());

    let mut guard = Guard::new(vec![1_u8, 2]);
    println!("{:?} {:?} {}", taken(&mut guard), guard.held, guard.lent);
    println!("{:?} {:?}", put(&mut guard, vec![9]), guard.held);
    println!("{} {:?} {}", pushed(&mut guard, 8), guard.held, guard.lent);
    let mut boxed = Box::new(vec![4_u8]);
    println!(
        "{:?} {} {boxed:?}",
        put(&mut boxed, vec![5]),
        pushed(&mut boxed, 6)
    );
    let mut nested = wrap(guard);
    println!("{} {:?}", pushed(&mut nested, 7), put(&mut nested, vec![0]));
    nested.push(1);
    let lent: &mut Vec<u8> = &mut nested;
    lent.push(2);
    println!("{:?} {} {}", *nested, nested.lent, nested.inner.lent);

    let mut slices = wrap(vec![1_u32, 2, 3]);
    println!("{} {:?}", doubled(&mut slices), slices.inner);
    slices[2] = 10;
    slices.sort_unstable();
    let (first, rest) = slices.split_at_mut(1);
    first.copy_from_slice(&rest[1..]);
    println!("{:?} {}", slices.inner, slices.lent);
    println!(
        "{} {}",
        doubled(&mut wrap(slices)),
        doubled(&mut vec![5, 6])
    );

    let mut words = Tallied {
        inner: vec![String::from("one"), String::from("two")],
        lent: 0,
    };
    cleared(&mut words, 0);
    println!(
        "{:?} {:?}",
        stored(&mut words, 1, String::from("three")),
        words.inner
    );
    words[0].push('!');
    words[0..2].reverse();
    println!("{:?} {}", words.inner, words.lent);
    let mut numbers = Tallied {
        inner: [1, 2, 3],
        lent: 0,
    };
    cleared(&mut numbers, 1);
    println!("{} {:?}", stored(&mut numbers, 2, 8), numbers.inner);
    let mut table = vec![vec![1], vec![2, 3]];
    cleared(&mut table, 1);
    println!("{table:?}");

    let mut values = [1, 2, 3, 4];
    println!(
        "{:?} {:?} {values:?}",
        reached(&mut values, 1),
        reached(&mut values, 9)
    );
    println!("{} {values:?}", emptied(&mut values, 0));
    println!("{} {values:?}", length(&mut values, 1..));
    let mut texts = vec![String::from("a"), String::from("b")];
    println!(
        "{} {} {texts:?}",
        emptied(&mut texts, 1),
        length(&mut texts, ..)
    );

    let mut held = Some(Guard::new(vec![3]));
    println!("{} {:?}", optional(&mut held), held.map(|guard| guard.held));
    println!("{}", optional::<Box<u8>>(&mut None));
}
