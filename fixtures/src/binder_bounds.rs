//! Generic code whose bounds rustc reads through a binder or a generic associated type: impls
//! of a trait over every lifetime at a const parameter and over tuples, whose associated types
//! project through such a bound, and the impl of a generic associated type bounded by
//! `Iterator`.

use std::fmt::Debug;

/// What a value is seen as for the lifetime `'a` of a borrow of it.
pub trait Shaped<'a> {
    type Output: Debug;

    fn shape(&'a self) -> Self::Output;

    fn described(&'a self) -> String;
}

/// What `f` makes of the shape of `value`, through a bound that names it.
fn with_shape<'a, Y: Shaped<'a>, F: FnOnce(&Y::Output) -> R, R>(value: &'a Y, f: F) -> R {
    f(&value.shape())
}

impl<'a> Shaped<'a> for u8 {
    type Output = u16;

    fn shape(&'a self) -> u16 {
        u16::from(*self) * 2
    }

    fn described(&'a self) -> String {
        format!("byte {self}")
    }
}

impl<'a, T: 'static + for<'b> Shaped<'b>, const N: usize> Shaped<'a> for [T; N] {
    type Output = (usize, Option<<T as Shaped<'a>>::Output>);

    fn shape(&'a self) -> Self::Output {
        (N, self.first().map(Shaped::shape))
    }

    fn described(&'a self) -> String {
        with_shape(self, |shape| format!("{N} of {shape:?}"))
    }
}

impl<'a, First: 'static + for<'b> Shaped<'b>, Second: 'static + for<'b> Shaped<'b>> Shaped<'a>
    for (First, Second)
{
    type Output = (
        <First as Shaped<'a>>::Output,
        <Second as Shaped<'a>>::Output,
    );

    fn shape(&'a self) -> Self::Output {
        (self.0.shape(), self.1.shape())
    }

    fn described(&'a self) -> String {
        with_shape(self, |shape| format!("pair of {shape:?}"))
    }
}

fn shown<T: 'static + for<'b> Shaped<'b>>(value: &T) -> String {
    format!("{:?}", value.shape())
}

/// What hands out the bytes it holds for as long as it is borrowed.
pub trait Source {
    type Bytes<'s>: Iterator<Item = u8>
    where
        Self: 's;

    fn bytes(&self) -> Self::Bytes<'_>;
}

struct Held(Vec<u8>);

impl Source for Held {
    type Bytes<'s> = std::iter::Copied<std::slice::Iter<'s, u8>>;

    fn bytes(&self) -> Self::Bytes<'_> {
        self.0.iter().copied()
    }
}

fn first<S: Source>(source: &S) -> Option<u8> {
    source.bytes().next()
}

pub fn main() {
    println!("{:?}", 7_u8.shape());
    println!("{:?}", [3_u8, 4, 5].shape());
    println!("{:?}", (1_u8, [2_u8, 6]).shape());
    println!("{}", shown(&[9_u8; 2]));
    println!("{}", shown(&(4_u8, 8_u8)));
    println!("{}", [3_u8, 1].described());
    println!("{}", (5_u8, [7_u8]).described());
    let held = Held(vec![1, 2, 3, 250]);
    println!("{:?}", first(&held));
    println!("{:?}", held.bytes().rev().collect::<Vec<u8>>());
}
