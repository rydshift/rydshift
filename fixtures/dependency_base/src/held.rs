//! A trait whose associated type is generic over a parameter of its own, which dependents
//! implement, and generic code that reads values of the type through its bound: each use of the
//! bound hands the identity of what it gives the parameter, by which an impl of another crate's
//! looks up in the program's table what it needs of it that this crate's uses do not hand.

use std::any::TypeId;

pub trait Measured {
    fn size(&self) -> usize;

    fn same(&self, other: TypeId) -> bool;
}

pub trait Holder {
    type Holding<V>: Measured
    where
        V: 'static;

    fn hold<V: 'static>(&self, value: V) -> Self::Holding<V>;
}

/// What a value of the type `holder` holds at `u16` and at `char` measures.
pub fn measured<H: Holder>(holder: &H) -> String {
    let small = holder.hold(7_u16);
    let other = holder.hold('x');
    format!(
        "{} {} {} {} {}",
        small.size(),
        small.same(TypeId::of::<(u16, u8)>()),
        small.same(TypeId::of::<u16>()),
        other.size(),
        other.same(TypeId::of::<(char, u8)>())
    )
}
