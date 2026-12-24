//! What generating a crate asked of the types it addresses and was told no of: a crate generated
//! again with more of them addressed comes out as it was unless it asked about one of those.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

use crate::std_item::StdType;
use crate::symbol::CrateKey;
use crate::types::Type;

use super::Addressed;
use super::addressed::names_known;

/// A kind of type a generation asks whether it addresses any of.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug,
)]
pub enum AddressedKind {
    /// A type parameter or a projection.
    Generic,
    Box,
}

impl AddressedKind {
    pub(super) fn has(self, ty: &Type) -> bool {
        match self {
            AddressedKind::Generic => {
                matches!(ty, Type::Parameter(_) | Type::Projection { .. })
            }
            AddressedKind::Box => matches!(ty, Type::Std(StdType::Box, _)),
        }
    }
}

/// The types a generation of a crate found not addressed.
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    /// Those it asked whether references to are addressed, or made a pointer to of a place it
    /// could not name.
    held: Vec<Type>,
    /// Those whose boxes it asked whether are cells.
    cells: Vec<Type>,
    /// The kinds it asked whether it addresses any type of.
    kinds: BTreeSet<AddressedKind>,
    /// Whether it made such a pointer to a type parameter's value, which may be of any type.
    any: bool,
    /// The crate and those it links: a type that names a type parameter of another is none of the
    /// crate's code, which leaves it out of what it addresses.
    crates: BTreeSet<CrateKey>,
}

impl Asked {
    /// Whether the crate, which addressed `kept`, comes out otherwise where it addresses `more`
    /// too.
    pub fn meets(&self, kept: &Addressed, more: &Addressed) -> bool {
        let mut added = more
            .every()
            .filter(|ty| !kept.holds(ty) && names_known(ty, &self.crates))
            .peekable();
        if self.any && added.peek().is_some() {
            return true;
        }
        added.any(|ty| self.held.contains(ty) || self.kinds.iter().any(|kind| kind.has(ty)))
            || more.cells().iter().any(|held| {
                !kept.cells_box(held)
                    && self.cells.contains(held)
                    && names_known(held, &self.crates)
            })
    }

    /// This with the pointers `made` of places the generation could not name, and whether one is to
    /// a value of `any` type.
    #[must_use]
    pub fn with_made(mut self, (made, any): (Vec<Type>, bool)) -> Asked {
        for ty in made {
            if !self.held.contains(&ty) {
                self.held.push(ty);
            }
        }
        self.any |= any;
        self
    }
}

/// What is asked as a generation goes, which only the generation's own thread does.
#[derive(Default, Clone, Debug)]
pub(super) struct Asking {
    held: RefCell<HashSet<Type>>,
    cells: RefCell<HashSet<Type>>,
    kinds: RefCell<BTreeSet<AddressedKind>>,
    crates: BTreeSet<CrateKey>,
}

impl Asking {
    /// What generating a crate that knows `crates` asks.
    pub(super) fn of(crates: BTreeSet<CrateKey>) -> Asking {
        Asking {
            crates,
            ..Asking::default()
        }
    }

    pub(super) fn held(&self, ty: &Type) {
        note(&self.held, ty);
    }

    pub(super) fn cell(&self, held: &Type) {
        note(&self.cells, held);
    }

    pub(super) fn kind(&self, kind: AddressedKind) {
        self.kinds.borrow_mut().insert(kind);
    }

    pub(super) fn asked(&self) -> Asked {
        let each = |noted: &RefCell<HashSet<Type>>| noted.borrow().iter().cloned().collect();
        Asked {
            held: each(&self.held),
            cells: each(&self.cells),
            kinds: self.kinds.borrow().clone(),
            any: false,
            crates: self.crates.clone(),
        }
    }
}

fn note(noted: &RefCell<HashSet<Type>>, ty: &Type) {
    if !noted.borrow().contains(ty) {
        noted.borrow_mut().insert(ty.clone());
    }
}
