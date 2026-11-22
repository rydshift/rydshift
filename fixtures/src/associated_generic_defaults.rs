//! A trait's default of an associated type generic over a parameter of its own, taken by an impl
//! with more parameters than the trait has, the last named as the default's own: its layout read
//! through generic code and through a method the impl writes, and its value at a projection of a
//! known type.

use std::mem::size_of;

pub trait Pairing<Tag> {
    type Pair<Other> = (Tag, Other);

    fn pair_layout<Value>(&self) -> usize;
}

pub struct Triple<Left, Middle, Other>(pub Left, pub Middle, pub Other);

impl<Left, Middle, Other> Pairing<Left> for Triple<Left, Middle, Other> {
    fn pair_layout<Value>(&self) -> usize {
        size_of::<Self::Pair<Value>>()
    }
}

fn pair_size<Paired: Pairing<Tag>, Tag>() -> usize {
    size_of::<Paired::Pair<u64>>()
}

fn layout_through<Paired: Pairing<Tag>, Tag>(paired: &Paired) -> usize {
    paired.pair_layout::<u16>()
}

pub fn main() {
    let triple = Triple(1_u8, 2_u16, 3_u32);
    let pair: <Triple<u8, u16, u32> as Pairing<u8>>::Pair<char> = (triple.0, 'x');
    println!(
        "{pair:?} {} {} {} {} {}",
        triple.1,
        triple.2,
        pair_size::<Triple<u8, u16, u32>, u8>(),
        layout_through(&triple),
        triple.pair_layout::<u32>()
    );
}
