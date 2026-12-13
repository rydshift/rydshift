//! Covers: fixtures_dependent::across_associated, fixtures_dependent::sealed_across,
//! fixtures_dependency_base::held, fixtures_dependency_base::sealed.
//! An impl of a dependency's trait whose associated type is generic over a parameter of its own,
//! whose proofs of the type's bounds need the identity of a type built of that parameter, which
//! the dependency's generic code that uses the bound does not hand: looked up in the program's
//! table by the identity of the parameter, which every use of the bound hands. An impl of a trait
//! whose supertrait the dependency keeps to itself holds the supertrait's record, which nothing
//! else of the program names.

use std::any::TypeId;

use fixtures_dependency_base::held::{Holder, Measured, measured};
use fixtures_dependency_base::sealed::{Reach, found, shown};

struct Tagged<V>(V);

impl<V: 'static> Measured for Tagged<V> {
    fn size(&self) -> usize {
        std::mem::size_of::<V>()
    }

    fn same(&self, other: TypeId) -> bool {
        TypeId::of::<V>() == other
    }
}

/// An impl of the dependency's trait whose type's identity, built of the type's own parameter, the
/// dependency's uses of the bound do not hand.
struct Local;

impl Holder for Local {
    type Holding<V>
        = Tagged<(V, u8)>
    where
        V: 'static;

    fn hold<V: 'static>(&self, value: V) -> Tagged<(V, u8)> {
        Tagged((value, 3))
    }
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what is handed on"
)]
pub fn main() {
    println!("{}", measured(&Local));
    println!("{}", Local.hold(1_u8).0.1);
    println!("{}", found("sealed", &Reach { start: 2, end: 5 }));
    println!("{}", shown(&vec![4_u8, 5]));
}
