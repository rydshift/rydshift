//! Impls whose associated types are bound by their own trait and given as types the same impl
//! is selected for: at its own parameters, which is the impl's own record, and at other
//! constants or other types, which is a record of the impl at those.

use std::fmt::Debug;

trait Shape: Debug + Default {
    type Next: Shape;

    fn rank() -> usize;

    fn next_rank() -> usize {
        <Self::Next as Shape>::rank()
    }

    fn next() -> Self::Next {
        Self::Next::default()
    }
}

#[derive(Debug, Default)]
struct Fixed<const N: usize>;

impl<const N: usize> Shape for Fixed<N> {
    type Next = Fixed<0>;

    fn rank() -> usize {
        N
    }
}

#[derive(Debug, Default)]
struct Same<const N: usize>;

impl<const N: usize> Shape for Same<N> {
    type Next = Self;

    fn rank() -> usize {
        N
    }
}

#[derive(Debug, Default)]
struct Wrapped<T>(T);

impl<T: Shape> Shape for Wrapped<T> {
    type Next = Wrapped<T::Next>;

    fn rank() -> usize {
        T::rank() + 1
    }
}

#[derive(Debug, Default)]
struct Dynamic;

impl Shape for Dynamic {
    type Next = Dynamic;

    fn rank() -> usize {
        7
    }
}

fn describe<S: Shape>() {
    println!(
        "{:?} rank {} next {:?} rank {}",
        S::default(),
        S::rank(),
        S::next(),
        S::next_rank()
    );
}

pub fn main() {
    describe::<Fixed<3>>();
    describe::<Fixed<0>>();
    describe::<Same<4>>();
    describe::<Wrapped<Fixed<2>>>();
    describe::<Wrapped<Wrapped<Same<1>>>>();
    describe::<Dynamic>();
}
