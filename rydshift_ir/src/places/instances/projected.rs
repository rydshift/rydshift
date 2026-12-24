//! A projection that the instances of the parameters it names make of known types, written as the
//! type it is: the target of `Deref` and what `Index` gives, of the standard library's impls and of
//! the crate's own of no parameters, and what `SliceIndex` gives. Any other stays a projection,
//! which may be any type.

use crate::Crate;
use crate::call::TraitId;
use crate::item::Item;
use crate::std_item::{StdTrait, StdType};
use crate::types::{AssociatedTypeId, IntType, StdAssociatedType, Ty, Type};

/// How many projections deep a type is resolved: each pass resolves those whose own types are
/// resolved already.
const MOST_PASSES: usize = 16;

/// The crate's own impls of `Deref` and `Index` of no parameters: the type, the trait's arguments
/// and what the impl's associated type is.
#[derive(Clone, Default)]
pub(in crate::places) struct Targets {
    own: Vec<(TraitId, Type, Vec<Type>, Type)>,
}

impl Targets {
    pub(in crate::places) fn of(krate: &Crate) -> Self {
        let own = krate
            .modules
            .iter()
            .flat_map(|module| module.items.iter())
            .filter_map(|item| {
                let Item::Impl(implementation) = item else {
                    return None;
                };
                let trait_ref = implementation.trait_ref.as_ref()?;
                let associated = match trait_ref.trait_id {
                    TraitId::Std(StdTrait::Deref) => StdAssociatedType::Target,
                    TraitId::Std(StdTrait::Index) => StdAssociatedType::Output,
                    _ => return None,
                };
                let arguments: Vec<Type> = trait_ref.types().cloned().collect();
                if implementation.self_ty.mentions_parameters()
                    || arguments.iter().any(Type::mentions_parameters)
                {
                    return None;
                }
                let value = implementation
                    .associated_types
                    .iter()
                    .find(|value| value.id == AssociatedTypeId::Std(associated))?;
                Some((
                    trait_ref.trait_id,
                    implementation.self_ty.clone(),
                    arguments,
                    value.ty.clone(),
                ))
            })
            .collect();
        Targets { own }
    }

    /// `ty` with each projection it names of known types written as the type it is.
    pub(in crate::places) fn resolved(&self, ty: &Type) -> Type {
        let mut current = ty.clone();
        for _ in 0..MOST_PASSES {
            let next = current.replaced(&|part| self.projected(part));
            if next == current {
                return current;
            }
            current = next;
        }
        current
    }

    /// What `part`, a projection of types that name no parameter, is.
    fn projected(&self, part: &Type) -> Option<Type> {
        let Type::Projection {
            trait_ref,
            associated,
        } = part
        else {
            return None;
        };
        if trait_ref.self_ty.mentions_parameters() {
            return None;
        }
        let arguments: Vec<Type> = trait_ref.types().cloned().collect();
        let argument = arguments.first();
        if let Some((.., given)) = self.own.iter().find(|(trait_id, own, written, _)| {
            *trait_id == trait_ref.trait_id && *own == trait_ref.self_ty && *written == arguments
        }) {
            return Some(given.clone());
        }
        match (trait_ref.trait_id, associated) {
            (TraitId::Std(StdTrait::Deref), AssociatedTypeId::Std(StdAssociatedType::Target)) => {
                deref_target(&trait_ref.self_ty)
            }
            (TraitId::Std(StdTrait::Index), AssociatedTypeId::Std(StdAssociatedType::Output)) => {
                indexed(&trait_ref.self_ty, argument?)
            }
            (
                TraitId::Std(StdTrait::SliceIndex),
                AssociatedTypeId::Std(StdAssociatedType::Output),
            ) => indexed(argument?, &trait_ref.self_ty),
            _ => None,
        }
    }
}

/// What `*pointer` is, of a pointer of the standard library's.
fn deref_target(pointer: &Type) -> Option<Type> {
    match pointer {
        Type::Reference { pointee, .. } => Some(pointee.as_ref().clone()),
        Type::Std(StdType::Vec, held) => held
            .first()
            .map(|element| Type::Slice(Ty::new(element.clone()))),
        Type::Std(StdType::String, _) => Some(Type::Str),
        Type::Std(
            StdType::Box
            | StdType::Rc
            | StdType::Cow
            | StdType::LazyCell
            | StdType::LazyLock
            | StdType::MutexGuard
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard
            | StdType::Ref
            | StdType::RefMut
            | StdType::PeekMut
            | StdType::ManuallyDrop
            | StdType::AssertUnwindSafe,
            held,
        ) => held.first().cloned(),
        // A pin derefs to what the pointer it pins does.
        Type::Std(StdType::Pin, pinned) => deref_target(pinned.first()?),
        _ => None,
    }
}

/// What `container[index]` is, of a vector, a slice, an array or text indexed by a position or a
/// range.
fn indexed(container: &Type, index: &Type) -> Option<Type> {
    let ranged = matches!(
        index,
        Type::Std(
            StdType::Range
                | StdType::RangeFrom
                | StdType::RangeTo
                | StdType::RangeFull
                | StdType::RangeInclusive
                | StdType::RangeToInclusive,
            _
        )
    );
    let element = match container {
        // A map gives the value of a key it is handed a reference to.
        Type::Std(StdType::HashMap | StdType::BTreeMap, held)
            if matches!(index, Type::Reference { .. }) =>
        {
            return held.get(1).cloned();
        }
        Type::Std(StdType::Vec, held) => held.first()?.clone(),
        Type::Std(StdType::VecDeque, held) => {
            return (*index == Type::Int(IntType::Usize))
                .then(|| held.first().cloned())
                .flatten();
        }
        Type::Slice(element) | Type::Array { element, .. } => element.as_ref().clone(),
        Type::Std(StdType::String, _) | Type::Str => return ranged.then_some(Type::Str),
        _ => return None,
    };
    if ranged {
        return Some(Type::Slice(Ty::new(element)));
    }
    (*index == Type::Int(IntType::Usize)).then_some(element)
}
