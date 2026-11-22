//! A trait's default of an associated type generic over a parameter of its own, bounded by
//! `Clone` and `Debug`, which hold through a where-clause of its own parameter and a bound of the
//! trait's argument, taken by an impl whose parameter that argument is: the impl's value meets the
//! bounds through the impl's bound and the type's own, and a value of it is cloned and written.

use std::fmt::Debug;
use std::mem::size_of;

pub trait Labelled<Tag: Clone + Debug> {
    type Pair<Value>: Clone + Debug
        = (Tag, Value)
    where
        Value: Clone + Debug;

    fn tag(&self) -> Tag;
}

pub struct Tagged<Name, Count>(pub Name, pub Count);

impl<Name: Clone + Debug, Count> Labelled<Name> for Tagged<Name, Count> {
    fn tag(&self) -> Name {
        self.0.clone()
    }
}

fn pair_of(
    tagged: &Tagged<String, u8>,
    value: char,
) -> <Tagged<String, u8> as Labelled<String>>::Pair<char> {
    (tagged.tag(), value)
}

fn pair_size<Paired: Labelled<Tag>, Tag: Clone + Debug>() -> usize {
    size_of::<Paired::Pair<u32>>()
}

pub fn main() {
    let tagged = Tagged(String::from("name"), 4_u8);
    let pair = pair_of(&tagged, 'x');
    let copy = pair.clone();
    println!(
        "{pair:?} {copy:?} {} {}",
        tagged.1,
        pair_size::<Tagged<u16, u8>, u16>()
    );
}
