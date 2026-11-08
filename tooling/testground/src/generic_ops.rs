//! Covers: fixtures::operator_traits, fixtures::generic_references.
//! Operators of the crate's types (arithmetic, bitwise, shifts, negation, compound assignment),
//! direct and through generic code at numbers and the crate's types; and a `&mut` of a type
//! parameter whatever the caller holds there, a number or a struct: assigned, bumped through a
//! trait, swapped, replaced, taken, filled, chosen between, and reached through an associated
//! type that is a slice.

use std::ops::{
    Add, AddAssign, BitAnd, BitOr, BitXor, BitXorAssign, Div, DivAssign, Mul, MulAssign, Neg, Not,
    Rem, Shl, Shr, Sub, SubAssign,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vector {
    x: i32,
    y: i32,
}

impl Add for Vector {
    type Output = Vector;

    fn add(self, other: Vector) -> Vector {
        Vector {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Vector {
    type Output = Vector;

    fn sub(self, other: Vector) -> Vector {
        Vector {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Mul<i32> for Vector {
    type Output = Vector;

    fn mul(self, scale: i32) -> Vector {
        Vector {
            x: self.x * scale,
            y: self.y * scale,
        }
    }
}

impl Div<i32> for Vector {
    type Output = Vector;

    fn div(self, scale: i32) -> Vector {
        Vector {
            x: self.x / scale,
            y: self.y / scale,
        }
    }
}

impl Rem<i32> for Vector {
    type Output = Vector;

    fn rem(self, modulus: i32) -> Vector {
        Vector {
            x: self.x % modulus,
            y: self.y % modulus,
        }
    }
}

impl Neg for Vector {
    type Output = Vector;

    fn neg(self) -> Vector {
        Vector {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl SubAssign for Vector {
    fn sub_assign(&mut self, other: Vector) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl MulAssign<i32> for Vector {
    fn mul_assign(&mut self, scale: i32) {
        self.x *= scale;
        self.y *= scale;
    }
}

impl DivAssign<i32> for Vector {
    fn div_assign(&mut self, scale: i32) {
        self.x /= scale;
        self.y /= scale;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Flags(u8);

impl BitAnd for Flags {
    type Output = Flags;

    fn bitand(self, other: Flags) -> Flags {
        Flags(self.0 & other.0)
    }
}

impl BitOr for Flags {
    type Output = Flags;

    fn bitor(self, other: Flags) -> Flags {
        Flags(self.0 | other.0)
    }
}

impl BitXor for Flags {
    type Output = Flags;

    fn bitxor(self, other: Flags) -> Flags {
        Flags(self.0 ^ other.0)
    }
}

impl Not for Flags {
    type Output = Flags;

    fn not(self) -> Flags {
        Flags(!self.0)
    }
}

impl Shl<u32> for Flags {
    type Output = Flags;

    fn shl(self, amount: u32) -> Flags {
        Flags(self.0 << amount)
    }
}

impl Shr<u32> for Flags {
    type Output = Flags;

    fn shr(self, amount: u32) -> Flags {
        Flags(self.0 >> amount)
    }
}

impl BitXorAssign for Flags {
    fn bitxor_assign(&mut self, other: Flags) {
        self.0 ^= other.0;
    }
}

fn difference<T: Sub<Output = T>>(left: T, right: T) -> T {
    left - right
}

fn quotient<T: Div<Output = T> + Rem<Output = T> + Copy>(left: T, right: T) -> (T, T) {
    (left / right, left % right)
}

fn masked<T: BitAnd<Output = T> + BitOr<Output = T> + BitXor<Output = T> + Copy>(
    left: T,
    right: T,
) -> (T, T, T) {
    (left & right, left | right, left ^ right)
}

fn shifted<T: Shl<u32, Output = T> + Shr<u32, Output = T> + Copy>(value: T) -> (T, T) {
    (value << 2, value >> 1)
}

fn inverted<T: Not<Output = T>>(value: T) -> T {
    !value
}

fn negated<T: Neg<Output = T>>(value: T) -> T {
    -value
}

fn accumulate<T: AddAssign + SubAssign + MulAssign + Copy>(start: T, step: T) -> T {
    let mut total = start;
    total += step;
    total *= step;
    total -= start;
    total
}

fn operators() {
    let first = Vector { x: 7, y: -4 };
    let second = Vector { x: 2, y: 3 };
    println!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        first + second,
        first - second,
        -first,
        first * 3,
        first / 2,
        first % 3
    );
    let mut changed = first;
    changed -= second;
    changed *= 4;
    changed /= 3;
    let low = Flags(0b0011);
    let high = Flags(0b0110);
    let mut toggled = low;
    toggled ^= high;
    println!(
        "{changed:?} {:?} {:?} {:?} {:?} {:?} {:?} {toggled:?}",
        low & high,
        low | high,
        low ^ high,
        !low,
        low << 2,
        high >> 1
    );
    println!(
        "{} {:?} {:?} {:?} {:?}",
        difference(9, 4),
        difference(first, second),
        difference(2.5, 1.0),
        quotient(17, 5),
        quotient(7.5, 2.0)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        masked(0b1100u8, 0b1010u8),
        masked(low, high),
        shifted(5u32),
        shifted(high)
    );
    println!(
        "{} {} {:?} {} {} {:?}",
        inverted(0b1010u8),
        inverted(true),
        inverted(low),
        negated(4),
        negated(-2.5),
        negated(first)
    );
    println!("{} {}", accumulate(3, 4), accumulate(1.5, 2.0));
}

trait Bump {
    fn bump(&mut self);
    fn level(&self) -> i32;

    fn bump_twice(&mut self) {
        self.bump();
        self.bump();
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Counter {
    count: i32,
    label: String,
}

impl Bump for Counter {
    fn bump(&mut self) {
        self.count += 1;
    }

    fn level(&self) -> i32 {
        self.count
    }
}

impl Bump for i32 {
    fn bump(&mut self) {
        *self += 10;
    }

    fn level(&self) -> i32 {
        *self
    }
}

fn replace_with<T>(slot: &mut T, value: T) {
    *slot = value;
}

fn bump_through<T: Bump>(value: &mut T) -> i32 {
    value.bump();
    value.bump_twice();
    value.level()
}

fn make_and_bump<T: Bump + Default>() -> T {
    let mut made = T::default();
    made.bump();
    bump_through(&mut made);
    made
}

fn first_of<T>(pair: &mut (T, T)) -> &mut T {
    &mut pair.0
}

fn pick<'a, T>(left: &'a mut T, right: &'a mut T, first: bool) -> &'a mut T {
    if first { left } else { right }
}

fn swap_them<T>(left: &mut T, right: &mut T) {
    std::mem::swap(left, right);
}

fn replace_it<T>(slot: &mut T, value: T) -> T {
    std::mem::replace(slot, value)
}

fn take_it<T: Default>(slot: &mut T) -> T {
    std::mem::take(slot)
}

fn fill<T: Clone>(items: &mut [T], value: &T) {
    for item in items.iter_mut() {
        *item = value.clone();
    }
}

fn set_first<T>(items: &mut [T], value: T) -> bool {
    match items.first_mut() {
        Some(first) => {
            *first = value;
            true
        }
        None => false,
    }
}

fn twice<T>(value: &mut T, mut change: impl FnMut(&mut T)) {
    change(value);
    change(value);
}

trait Select {
    type Item;

    fn select<'a>(&self, value: &'a mut Self::Item) -> &'a mut Self::Item;
}

struct Selected;

impl Select for Selected {
    type Item = Vec<i32>;

    fn select<'a>(&self, value: &'a mut Vec<i32>) -> &'a mut Vec<i32> {
        value
    }
}

fn replace_selected<S: Select<Item = Vec<i32>>>(select: &S, value: &mut Vec<i32>) {
    *select.select(value) = vec![7, 8];
}

trait ChangeSlice<T: ?Sized> {
    fn change(&self, value: &mut T);
}

struct FirstSlice;

impl ChangeSlice<[i32]> for FirstSlice {
    fn change(&self, value: &mut [i32]) {
        value[0] = 9;
    }
}

fn change_slice<C: ChangeSlice<[i32]>>(change: &C, value: &mut [i32]) {
    change.change(value);
}

trait SliceValue {
    type Item: ?Sized;

    fn value(&mut self) -> &mut Self::Item;
}

struct SliceArray([i32; 3]);

impl SliceValue for SliceArray {
    type Item = [i32];

    fn value(&mut self) -> &mut [i32] {
        &mut self.0
    }
}

fn change_slice_value<V: SliceValue<Item = [i32]>>(value: &mut V) {
    value.value()[1] = 8;
}

fn counter(count: i32, label: &str) -> Counter {
    Counter {
        count,
        label: label.to_owned(),
    }
}

fn references() {
    let mut number = 1;
    replace_with(&mut number, 2);
    let mut held = counter(1, "held");
    replace_with(&mut held, counter(2, "replaced"));
    let mut text = String::from("before");
    replace_with(&mut text, String::from("after"));
    println!("{number} {held:?} {text}");
    let mut level = 5;
    let mut bumped = counter(0, "bumped");
    println!(
        "{} {level} {} {bumped:?}",
        bump_through(&mut level),
        bump_through(&mut bumped)
    );
    let made_counter: Counter = make_and_bump();
    let made_number: i32 = make_and_bump();
    println!("made {made_counter:?} {made_number}");
    let mut numbers = (1, 2);
    *first_of(&mut numbers) = 7;
    *first_of(&mut numbers) += 1;
    let mut counters = (counter(1, "first"), counter(2, "second"));
    first_of(&mut counters).count = 70;
    *first_of(&mut counters) = counter(71, "swapped in");
    first_of(&mut counters).bump();
    println!("{numbers:?} {counters:?}");
    let (mut left, mut right) = (1, 2);
    *pick(&mut left, &mut right, false) = 20;
    let (mut left_counter, mut right_counter) = (counter(1, "left"), counter(2, "right"));
    pick(&mut left_counter, &mut right_counter, true)
        .label
        .push_str(" picked");
    println!("picked {left} {right} {left_counter:?} {right_counter:?}");
    let (mut first_number, mut second_number) = (1, 2);
    swap_them(&mut first_number, &mut second_number);
    let mut replaced_number = 3;
    println!(
        "{first_number} {second_number} {} {replaced_number}",
        replace_it(&mut replaced_number, 4)
    );
    let (mut one, mut two) = (counter(1, "one"), counter(2, "two"));
    swap_them(&mut one, &mut two);
    let mut slot = counter(3, "old");
    let old = replace_it(&mut slot, counter(4, "new"));
    let mut number_slot = 8;
    println!(
        "{one:?} {two:?} {old:?} {slot:?} {} {number_slot}",
        take_it(&mut number_slot)
    );
    let taken = take_it(&mut slot);
    println!("took {taken:?} left {slot:?}");
    let mut array = [1, 2, 3];
    fill(&mut array, &0);
    let mut filled = vec![counter(1, "a"), counter(2, "b")];
    fill(&mut filled, &counter(9, "same"));
    filled[0].bump();
    let mut none: Vec<i32> = Vec::new();
    println!(
        "{} {} {}",
        set_first(&mut array, 5),
        set_first(&mut filled, counter(5, "first")),
        set_first(&mut none, 5)
    );
    println!("{array:?} {filled:?}");
    let mut number = 1;
    twice(&mut number, |value| *value *= 3);
    let mut held = counter(1, "twice");
    twice(&mut held, |value| value.count *= 3);
    twice(&mut held, Counter::bump);
    let mut selected = vec![1, 2, 3];
    replace_selected(&Selected, &mut selected);
    let mut sliced = [1, 2, 3];
    change_slice(&FirstSlice, &mut sliced);
    let mut returned = SliceArray([4, 5, 6]);
    change_slice_value(&mut returned);
    println!("{number} {held:?} {selected:?} {sliced:?} {:?}", returned.0);
}

pub fn main() {
    operators();
    references();
}
