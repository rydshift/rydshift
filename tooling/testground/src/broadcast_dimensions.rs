//! Covers: fixtures::recursive_dimensions.
//! Dimensions shaped as ndarray's: a `Dimension` whose `Smaller` and `Larger` are dimensions
//! again, bound by sums and broadcasts whose outputs are fixed at those, and the blanket
//! `impl<D: Dimension> DimMax<D> for D`. Each bound of each associated type names more, so what
//! an impl's bounds fix is followed only where they fix it at a type of its own; generic code reads
//! `<D as DimAdd<Ix1>>::Output` as `D::Larger`, which the supertrait says it is.

use std::fmt::Debug;

pub trait DimAdd<Other: Dimension> {
    type Output: Dimension;
}

pub trait DimMax<Other: Dimension> {
    type Output: Dimension;
}

pub trait Dimension:
    Clone
    + Debug
    + Default
    + DimMax<Self, Output = Self>
    + DimMax<Self::Smaller, Output = Self>
    + DimMax<Self::Larger, Output = Self::Larger>
    + DimAdd<Self>
    + DimAdd<Self::Smaller>
    + DimAdd<Self::Larger>
    + DimAdd<Ix0, Output = Self>
    + DimAdd<Ix1, Output = Self::Larger>
    + DimAdd<IxDyn, Output = IxDyn>
{
    type Smaller: Dimension;
    type Larger: Dimension;
    fn ndim(&self) -> usize;
    fn zeros(ndim: usize) -> Self;
}

#[derive(Clone, Debug, Default)]
pub struct Ix0([usize; 0]);
#[derive(Clone, Debug, Default)]
pub struct Ix1([usize; 1]);
#[derive(Clone, Debug, Default)]
pub struct Ix2([usize; 2]);
#[derive(Clone, Debug, Default)]
pub struct IxDyn(Vec<usize>);

macro_rules! fixed {
    ($ty:ident, $smaller:ident, $larger:ident) => {
        impl Dimension for $ty {
            type Smaller = $smaller;
            type Larger = $larger;
            fn ndim(&self) -> usize {
                self.0.len()
            }
            fn zeros(_ndim: usize) -> Self {
                Self::default()
            }
        }
    };
}

fixed!(Ix0, Ix0, Ix1);
fixed!(Ix1, Ix0, Ix2);
fixed!(Ix2, Ix1, IxDyn);

impl Dimension for IxDyn {
    type Smaller = IxDyn;
    type Larger = IxDyn;
    fn ndim(&self) -> usize {
        self.0.len()
    }
    fn zeros(ndim: usize) -> Self {
        IxDyn(vec![0; ndim])
    }
}

macro_rules! add {
    ($left:ident + $right:ident = $output:ident) => {
        impl DimAdd<$right> for $left {
            type Output = $output;
        }
    };
}

add!(Ix0 + Ix0 = Ix0);
add!(Ix0 + Ix1 = Ix1);
add!(Ix0 + Ix2 = Ix2);
add!(Ix0 + IxDyn = IxDyn);
add!(Ix1 + Ix0 = Ix1);
add!(Ix1 + Ix1 = Ix2);
add!(Ix1 + Ix2 = IxDyn);
add!(Ix1 + IxDyn = IxDyn);
add!(Ix2 + Ix0 = Ix2);
add!(Ix2 + Ix1 = IxDyn);
add!(Ix2 + Ix2 = IxDyn);
add!(Ix2 + IxDyn = IxDyn);
add!(IxDyn + Ix0 = IxDyn);
add!(IxDyn + Ix1 = IxDyn);
add!(IxDyn + Ix2 = IxDyn);
add!(IxDyn + IxDyn = IxDyn);

/// Dimensions of the same type remain unchanged when broadcast together.
impl<D: Dimension> DimMax<D> for D {
    type Output = D;
}

macro_rules! max {
    ($smaller:ident, $larger:ident) => {
        impl DimMax<$larger> for $smaller {
            type Output = $larger;
        }
        impl DimMax<$smaller> for $larger {
            type Output = $larger;
        }
    };
}

max!(Ix0, Ix1);
max!(Ix0, Ix2);
max!(Ix1, Ix2);
max!(Ix0, IxDyn);
max!(Ix1, IxDyn);
max!(Ix2, IxDyn);

fn added<A: Dimension + DimAdd<B>, B: Dimension>(left: &A, right: &B) -> <A as DimAdd<B>>::Output {
    <A as DimAdd<B>>::Output::zeros(left.ndim() + right.ndim())
}

fn broadcast<A: Dimension + DimMax<B>, B: Dimension>(
    left: &A,
    right: &B,
) -> <A as DimMax<B>>::Output {
    <A as DimMax<B>>::Output::zeros(left.ndim().max(right.ndim()))
}

/// The sum with one axis is the larger dimension, as the supertrait fixes it.
fn grown<D: Dimension>(dimension: &D) -> D::Larger {
    added(dimension, &Ix1::default())
}

fn shrunk_back<D: Dimension>(dimension: &D) -> D {
    broadcast(dimension, &D::Smaller::default())
}

pub fn main() {
    println!("{:?}", added(&Ix1::default(), &Ix1::default()));
    println!("{:?}", added(&Ix2::default(), &Ix1::default()));
    println!("{:?}", broadcast(&Ix0::default(), &Ix2::default()));
    println!("{:?}", broadcast(&IxDyn(vec![1, 2, 3]), &Ix1::default()));
    println!("{:?}", broadcast(&Ix2::default(), &Ix2::default()));
    println!("{:?}", grown(&Ix0::default()));
    println!("{:?}", grown(&Ix2::default()));
    println!("{:?}", shrunk_back(&Ix1::default()));
    let larger = grown(&IxDyn(vec![4, 5]));
    println!("{larger:?} {}", larger.ndim());
}
