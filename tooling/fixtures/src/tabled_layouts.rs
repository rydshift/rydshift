//! A method of an impl reading the layout of a projection built of its impl's type parameter and
//! its own both, which neither the impl's record nor a call through the trait knows whole: its
//! size, its identity and the growth of a vector of it, directly, through a bound, and from
//! generic code at several instances of each; and of one built of a const parameter of the
//! method's own.

use std::any::TypeId;

pub trait Pair<U> {
    type Out;
}

impl<U> Pair<U> for u16 {
    type Out = (u16, U, u64);
}

impl<U> Pair<U> for u8 {
    type Out = Option<U>;
}

pub trait Gather {
    type Inner;

    fn gather<U: 'static>(&self) -> String
    where
        Self::Inner: Pair<U>,
        <Self::Inner as Pair<U>>::Out: 'static;
}

pub struct Holder<T>(pub T);

impl<T> Gather for Holder<T> {
    type Inner = T;

    fn gather<U: 'static>(&self) -> String
    where
        T: Pair<U>,
        <T as Pair<U>>::Out: 'static,
    {
        let mut grown: Vec<<T as Pair<U>>::Out> = Vec::new();
        grown.reserve(3);
        format!(
            "{} {} {}",
            size_of::<<T as Pair<U>>::Out>(),
            TypeId::of::<<T as Pair<U>>::Out>() == TypeId::of::<Option<u32>>(),
            grown.capacity()
        )
    }
}

fn through<G: Gather>(gathered: &G) -> String
where
    G::Inner: Pair<u32> + Pair<u8>,
    <G::Inner as Pair<u32>>::Out: 'static,
    <G::Inner as Pair<u8>>::Out: 'static,
{
    format!("{} | {}", gathered.gather::<u32>(), gathered.gather::<u8>())
}

pub trait Lane<const N: usize> {
    type Out;
}

impl<const N: usize> Lane<N> for u16 {
    type Out = [u16; N];
}

impl<const N: usize> Lane<N> for u8 {
    type Out = ([u8; N], u32);
}

pub trait Lanes {
    type Inner;

    fn lanes<const N: usize>(&self) -> usize
    where
        Self::Inner: Lane<N>;
}

impl<T> Lanes for Holder<T> {
    type Inner = T;

    fn lanes<const N: usize>(&self) -> usize
    where
        T: Lane<N>,
    {
        size_of::<<T as Lane<N>>::Out>()
    }
}

fn laned<L: Lanes>(laned: &L) -> String
where
    L::Inner: Lane<3> + Lane<5>,
{
    format!("{} {}", laned.lanes::<3>(), laned.lanes::<5>())
}

pub fn main() {
    println!("{}", Holder(1_u16).gather::<u32>());
    println!("{}", through(&Holder(1_u16)));
    println!("{}", through(&Holder(2_u8)));
    println!("{} | {}", laned(&Holder(1_u16)), laned(&Holder(2_u8)));
}
