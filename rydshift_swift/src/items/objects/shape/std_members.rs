//! The associated types a trait object names of its trait's supertraits of the standard
//! library's: the item of an `Iterator`, what a `Deref` dereferences to, and what an operator, an
//! index or a future gives.

use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::standard_kinds::Standard;
use super::supertraits::declaring;
use super::{ObjectAssociated, ObjectMember};
use crate::witnesses::associated::bound_member;

/// An associated type of a supertrait of the standard library's that a trait object names: the
/// item of an `Iterator`, what a `Deref` dereferences to.
pub(super) struct StdMember {
    pub(super) kind: StdAssociatedType,
    pub(super) name: &'static str,
    /// What the name is prefixed with until it is apart from the trait's own types.
    pub(super) prefix: &'static str,
    pub(super) needs_drop: bool,
    /// The members of the supertrait's impl that reach it.
    pub(super) through: &'static [&'static str],
}

impl StdMember {
    /// What `trait_item` binds it to of `supertrait`, where it does.
    pub(super) fn bound(&self, trait_item: &Trait, supertrait: &TraitRef) -> Option<Type> {
        let projection = Type::Projection {
            trait_ref: Box::new(supertrait.clone()),
            associated: AssociatedTypeId::Std(self.kind),
        };
        trait_item
            .generics
            .projections
            .iter()
            .find(|equality| equality.projection == projection)
            .map(|equality| equality.value.clone())
    }

    /// Adds it to `associated` once, of `supertrait`, the bound of `trait_item` at `index`, with
    /// what the trait binds it to where it does.
    pub(super) fn add(
        &self,
        associated: &mut Vec<ObjectAssociated>,
        trait_item: &Trait,
        supertrait: &TraitRef,
        index: usize,
    ) {
        let id = AssociatedTypeId::Std(self.kind);
        if associated
            .iter()
            .any(|member| member.id == ObjectMember::Associated(id.clone()))
        {
            return;
        }
        let mut name = self.name.to_owned();
        while associated.iter().any(|member| member.name == name) {
            name.insert_str(0, self.prefix);
        }
        let bound = self.bound(trait_item, supertrait);
        associated.push(ObjectAssociated {
            declaring: Some(declaring(supertrait)),
            id: ObjectMember::Associated(id),
            name,
            needs_drop: self.needs_drop,
            witness_path: std::iter::once(bound_member(index))
                .chain(self.through.iter().map(|member| (*member).to_owned()))
                .collect(),
            bound,
        });
    }
}

/// What a supertrait whose object only holds its value names of its associated types: what an
/// operator or an index gives, and what an `IntoIterator` yields and makes.
pub(super) fn held_members(std_trait: StdTrait) -> &'static [StdMember] {
    const OUTPUT: StdMember = StdMember {
        kind: StdAssociatedType::Output,
        name: "Output",
        prefix: "Held",
        needs_drop: false,
        through: &["Output"],
    };
    const ITERATED: [StdMember; 2] = [
        StdMember {
            kind: StdAssociatedType::Item,
            name: "Item",
            prefix: "IntoIterator",
            needs_drop: false,
            through: &["Item"],
        },
        StdMember {
            kind: StdAssociatedType::IntoIter,
            name: "IntoIter",
            prefix: "IntoIterator",
            needs_drop: false,
            through: &["IntoIter"],
        },
    ];
    match std_trait {
        StdTrait::Binary(_) | StdTrait::Unary(_) | StdTrait::SliceIndex => &[OUTPUT],
        StdTrait::IntoIterator => &ITERATED,
        StdTrait::Fmt(_)
        | StdTrait::Clone
        | StdTrait::Copy
        | StdTrait::PartialEq
        | StdTrait::Eq
        | StdTrait::PartialOrd
        | StdTrait::Ord
        | StdTrait::Hash
        | StdTrait::Hasher
        | StdTrait::FmtWrite
        | StdTrait::IoWrite
        | StdTrait::IoRead
        | StdTrait::BufRead
        | StdTrait::Seek
        | StdTrait::BuildHasher
        | StdTrait::Default
        | StdTrait::StructuralPartialEq
        | StdTrait::TrivialClone
        | StdTrait::Iterator
        | StdTrait::Freeze
        | StdTrait::Tuple
        | StdTrait::FusedIterator
        | StdTrait::TrustedLen
        | StdTrait::Sized
        | StdTrait::MetaSized
        | StdTrait::Assign(_)
        | StdTrait::Deref
        | StdTrait::DerefMut
        | StdTrait::Index
        | StdTrait::IndexMut
        | StdTrait::From
        | StdTrait::FromStr
        | StdTrait::TryFrom
        | StdTrait::Into
        | StdTrait::TryInto
        | StdTrait::FromIterator
        | StdTrait::Drop
        | StdTrait::Future
        | StdTrait::Try
        | StdTrait::FromResidual
        | StdTrait::Residual
        | StdTrait::Fn
        | StdTrait::FnMut
        | StdTrait::FnOnce
        | StdTrait::Error
        | StdTrait::Destruct
        | StdTrait::Send
        | StdTrait::Sync
        | StdTrait::UnwindSafe
        | StdTrait::RefUnwindSafe
        | StdTrait::Unpin
        | StdTrait::ConstParamTy
        | StdTrait::DerefPure
        | StdTrait::Any
        | StdTrait::View(_)
        | StdTrait::ToString
        | StdTrait::ToOwned
        | StdTrait::DoubleEndedIterator
        | StdTrait::ExactSizeIterator
        | StdTrait::Sum
        | StdTrait::Product
        | StdTrait::Extend
        | StdTrait::RangeBounds
        | StdTrait::Termination
        | StdTrait::Wake
        | StdTrait::LocalWake
        | StdTrait::Descriptor(_)
        | StdTrait::AtomicPrimitive => &[],
    }
}

/// What a supertrait the object views its value as gives, of those whose `Output` an object names
/// beside another's: an index's and a future's. And the hasher a `BuildHasher` makes.
pub(super) fn given_member(standard: Standard) -> Option<StdMember> {
    if standard == Standard::BuildHasher {
        return Some(StdMember {
            kind: StdAssociatedType::Hasher,
            name: "Hashed",
            prefix: "Made",
            needs_drop: true,
            through: &["Hashing", "Value"],
        });
    }
    let through: &'static [&'static str] = match standard {
        Standard::Index | Standard::Future => &["Output"],
        // A mutable index names it through its `Index`, its witness's first bound.
        Standard::IndexMut => &["Bound0", "Output"],
        Standard::Format(_)
        | Standard::Error
        | Standard::Hasher
        | Standard::IoWrite
        | Standard::IoRead
        | Standard::BufRead
        | Standard::Seek
        | Standard::FmtWrite
        | Standard::View(_)
        | Standard::ToString
        | Standard::Descriptor(_)
        | Standard::PartialEq
        | Standard::PartialOrd
        | Standard::Deref
        | Standard::DerefMut
        | Standard::Assign(_)
        | Standard::Any
        | Standard::BuildHasher
        | Standard::Auto => return None,
    };
    Some(StdMember {
        kind: StdAssociatedType::Output,
        name: "Output",
        prefix: "Given",
        needs_drop: standard == Standard::Future,
        through,
    })
}
