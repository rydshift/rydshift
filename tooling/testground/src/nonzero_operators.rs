//! Covers: fixtures::non_zero_operators.
//! `NonZero`'s operators by value, through references and generically, its compound assignment
//! evaluating the place before the operand, and their panics.

use std::fmt::Display;
use std::num::NonZero;
use std::ops::{BitOr, BitOrAssign, Neg};

struct Holder {
    value: NonZero<u32>,
}

fn negated<T: Neg<Output = T>>(value: T) -> T {
    -value
}

fn negated_through<'a, T>(value: &'a T) -> T
where
    &'a T: Neg<Output = T>,
{
    -value
}

fn operators_ored<T: BitOr<U, Output = O>, U, O: Display>(lhs: T, rhs: U) -> String {
    format!("{}", lhs | rhs)
}

fn or_assigned<T: BitOrAssign<U> + Display, U>(mut place: T, rhs: U) -> String {
    place |= rhs;
    format!("{place}")
}

fn position(at: usize) -> usize {
    println!("place {at}");
    at
}

fn operand<T>(value: T) -> T {
    println!("operand");
    value
}

fn slot(holder: &mut Holder) -> &mut NonZero<u32> {
    println!("slot");
    &mut holder.value
}

/// Rust evaluates the place of `NonZero`'s compound assignment before its operand.
fn computed() {
    let one = NonZero::<u32>::MIN;
    let mut values = [
        one,
        NonZero::new(2).unwrap_or(one),
        NonZero::new(4).unwrap_or(one),
    ];
    values[position(1)] |= operand(NonZero::new(8).unwrap_or(one));
    values[position(2)] |= operand(1);
    println!("operators_ored at an index {values:?}");
    let mut holder = Holder { value: one };
    *slot(&mut holder) |= operand(6);
    println!("operators_ored through a call {}", holder.value);
    let mut counts = vec![40_u64, 90];
    let divisor = NonZero::new(3_u64).unwrap_or(NonZero::<u64>::MIN);
    counts[position(0)] /= operand(divisor);
    counts[position(1)] %= operand(divisor);
    println!("divided at an index {counts:?}");
    let mut grid = [[7_u8; 2]; 2];
    let by = NonZero::new(2_u8).unwrap_or(NonZero::<u8>::MIN);
    grid[position(1)][position(0)] /= operand(by);
    println!("divided in a nested index {grid:?}");
}

fn referred() {
    let signed = NonZero::new(-5_i32).unwrap_or(NonZero::<i32>::MIN);
    println!("negated through a reference {}", -&signed);
    let wide = NonZero::new(i128::MAX).unwrap_or(NonZero::<i128>::MIN);
    println!("negated wide through a reference {}", -&wide);
    let mut holder = Holder {
        value: NonZero::new(6).unwrap_or(NonZero::<u32>::MIN),
    };
    holder.value |= NonZero::new(1).unwrap_or(NonZero::<u32>::MIN);
    holder.value |= 16;
    println!("or-assigned on a field {}", holder.value);
}

fn generic() {
    let small = NonZero::new(-7_i8).unwrap_or(NonZero::<i8>::MIN);
    println!("negated generically {}", negated(small));
    println!("negated generically back {}", negated(negated(small)));
    println!(
        "negated generically through a reference {}",
        negated_through(&small)
    );
    let size = NonZero::new(3_isize).unwrap_or(NonZero::<isize>::MIN);
    println!("negated isize generically {}", negated(size));
    let byte = NonZero::new(4_u8).unwrap_or(NonZero::<u8>::MIN);
    println!(
        "operators_ored generically {}",
        operators_ored(byte, NonZero::new(1_u8).unwrap_or(byte))
    );
    println!(
        "operators_ored with an integer generically {}",
        operators_ored(byte, 2_u8)
    );
    println!(
        "an integer operators_ored generically {}",
        operators_ored(8_u8, byte)
    );
    println!("or-assigned generically {}", or_assigned(byte, 3_u8));
    println!("or-assigned of two generically {}", or_assigned(byte, byte));
}

fn radix() {
    println!("{:?}", NonZero::<u8>::from_str_radix("A", 16));
    println!("{:?}", NonZero::<i16>::from_str_radix("-z", 36));
    println!("{:?}", NonZero::<u32>::from_str_radix("00", 2));
    println!("{:?}", NonZero::<i8>::from_str_radix("-0", 8));
    println!("{:?}", NonZero::<u8>::from_str_radix("1 ", 10));
    println!("{:?}", NonZero::<u8>::from_str_radix("100", 16));
    println!("{:?}", NonZero::<i64>::from_str_radix("", 10));
    println!("{:?}", NonZero::<u128>::from_str_radix("+ff", 16));
    println!("{:?}", NonZero::<usize>::from_str_radix("-1", 10));
}

fn operators() {
    referred();
    computed();
    generic();
    radix();
}

pub fn panic_case_neg_of_min_through_reference() {
    let lowest = NonZero::<i32>::MIN;
    println!("{}", -&lowest);
}

pub fn panic_case_neg_of_min_generically() {
    println!("{}", negated(NonZero::<i64>::MIN));
}

pub fn panic_case_neg_of_min_generically_through_reference() {
    let lowest = NonZero::<i16>::MIN;
    println!("{}", negated_through(&lowest));
}

pub fn panic_case_from_str_radix_out_of_range() {
    println!("{:?}", NonZero::<u16>::from_str_radix("1", 37));
}

pub fn main() {
    operators();
}
