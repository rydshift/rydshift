//! Associated types selected by standard impls whose concrete self type identifies what they
//! give. The witness selection supports the same shapes.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::tried::standard_projection;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type, Tys};

use crate::SwiftCodegen;

impl SwiftCodegen<'_> {
    /// What a standard proof gives where its self type identifies the associated type.
    pub(super) fn standard_given_type(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
    ) -> Option<Type> {
        if matches!(
            proof.trait_ref.trait_id,
            TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
        ) && associated == StdAssociatedType::Target
        {
            return deref_target(&proof.trait_ref.self_ty);
        }
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned)
            && associated == StdAssociatedType::Owned
        {
            return owned_type(proof);
        }
        if matches!(
            proof.trait_ref.trait_id,
            TraitId::Std(StdTrait::Index | StdTrait::IndexMut)
        ) && associated == StdAssociatedType::Output
        {
            return indexed_type(&proof.trait_ref.self_ty, proof.trait_ref.types().next());
        }
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::SliceIndex)
            && associated == StdAssociatedType::Output
        {
            let indexed = proof.trait_ref.types().next()?;
            return indexed_type(indexed, Some(&proof.trait_ref.self_ty));
        }
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
            && associated == StdAssociatedType::Hasher
        {
            return hasher_type(&proof.trait_ref.self_ty);
        }
        // A `CString` parsed from text, and a `String` made of one, fail with an error of the
        // C string's.
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::FromStr)
            && associated == StdAssociatedType::Err
            && is_c_str(&proof.trait_ref.self_ty, CStrType::CString)
        {
            return Some(c_str(CStrType::NulError));
        }
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::TryFrom)
            && associated == StdAssociatedType::Error
            && matches!(proof.trait_ref.self_ty, Type::Std(StdType::String, _))
            && proof
                .trait_ref
                .types()
                .next()
                .is_some_and(|source| is_c_str(source, CStrType::CString))
        {
            return Some(c_str(CStrType::IntoStringError));
        }
        // `Option`, `Result`, `ControlFlow` and the polls of a `Result` go on with and stop at
        // what their family says.
        if matches!(
            proof.trait_ref.trait_id,
            TraitId::Std(StdTrait::Try | StdTrait::Residual)
        ) {
            return standard_projection(&proof.trait_ref, &AssociatedTypeId::Std(associated));
        }
        None
    }
}

/// The C string type `kind`.
fn c_str(kind: CStrType) -> Type {
    Type::Std(StdType::CStr(kind), Tys::new(Vec::new()))
}

/// Whether `ty` is the C string type `kind`.
fn is_c_str(ty: &Type, kind: CStrType) -> bool {
    matches!(ty, Type::Std(StdType::CStr(held), _) if *held == kind)
}

/// The target of a standard `Deref` impl.
pub(super) fn deref_target(ty: &Type) -> Option<Type> {
    match ty {
        // A `CString` dereferences to the `CStr` it owns.
        Type::Std(StdType::CStr(CStrType::CString), _) => Some(c_str(CStrType::CStr)),
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            Some((**pointee).clone())
        }
        Type::Std(StdType::Vec, arguments) => arguments
            .first()
            .map(|element| Type::Slice(Ty::new(element.clone()))),
        Type::Std(StdType::String, _) => Some(Type::Str),
        // A pointer, a guard, a `Cow` and a `ManuallyDrop` dereference to what they hold.
        Type::Std(
            StdType::Box
            | StdType::Rc
            | StdType::AssertUnwindSafe
            | StdType::Ref
            | StdType::RefMut
            | StdType::MutexGuard
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard
            | StdType::PeekMut
            | StdType::ManuallyDrop
            | StdType::Cow
            | StdType::LazyCell
            | StdType::LazyLock,
            arguments,
        ) => arguments.first().cloned(),
        // A pin dereferences to what the pointer it pins does.
        Type::Std(StdType::Pin, arguments) => arguments.first().and_then(deref_target),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

/// What a standard `ToOwned` impl owns: text and slices have their collection types, while the
/// blanket impl owns another value of its cloned self type.
/// The path type `kind`, which takes no type arguments.
fn path(kind: PathType) -> Type {
    Type::Std(StdType::Path(kind), Tys::new(Vec::new()))
}

fn owned_type(proof: &Proof) -> Option<Type> {
    match &proof.trait_ref.self_ty {
        Type::Str => Some(Type::Std(StdType::String, Tys::new(Vec::new()))),
        Type::Slice(element) => Some(Type::Std(StdType::Vec, Tys::new(vec![(**element).clone()]))),
        Type::Std(StdType::CStr(CStrType::CStr), _) => Some(c_str(CStrType::CString)),
        // Operating-system text and a path own their bytes in the buffer of the same kind.
        Type::Std(StdType::Path(PathType::OsStr), _) => Some(path(PathType::OsString)),
        Type::Std(StdType::Path(PathType::Path), _) => Some(path(PathType::PathBuf)),
        self_ty
            if proof.nested.iter().any(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
                    && nested.trait_ref.self_ty == *self_ty
            }) =>
        {
            Some(self_ty.clone())
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

/// What a standard `Index` of `ty` by `index` gives: an element at a position, a slice or text at
/// a range, and the value of a key.
pub(super) fn indexed_type(ty: &Type, index: Option<&Type>) -> Option<Type> {
    let ranged = index.is_some_and(range_index);
    // What an index generic code is handed reaches is what its `SliceIndex` says.
    if let Some(index @ (Type::Parameter(_) | Type::Projection { .. })) = index {
        let row = match ty {
            Type::Std(StdType::Vec, arguments) => Type::Slice(Ty::new(arguments.first()?.clone())),
            Type::Array { element, .. } => Type::Slice(element.clone()),
            Type::Slice(_) => ty.clone(),
            Type::Str | Type::Std(StdType::String, _) => Type::Str,
            _ => return None,
        };
        return Some(Type::Projection {
            trait_ref: Box::new(TraitRef::of_types(
                TraitId::Std(StdTrait::SliceIndex),
                index.clone(),
                vec![row],
            )),
            associated: AssociatedTypeId::Std(StdAssociatedType::Output),
        });
    }
    match ty {
        Type::Std(StdType::Vec, arguments) => {
            let element = arguments.first()?;
            Some(if ranged {
                Type::Slice(Ty::new(element.clone()))
            } else {
                element.clone()
            })
        }
        Type::Array { element, .. } | Type::Slice(element) => Some(if ranged {
            Type::Slice(element.clone())
        } else {
            (**element).clone()
        }),
        Type::Std(StdType::VecDeque, arguments) => arguments.first().cloned(),
        Type::Std(StdType::HashMap | StdType::BTreeMap, arguments) => arguments.get(1).cloned(),
        Type::Str | Type::Std(StdType::String, _) if ranged => Some(Type::Str),
        // A `CString` by `..` and a `CStr` from a position give a `CStr`.
        Type::Std(StdType::CStr(CStrType::CString | CStrType::CStr), _) if ranged => {
            Some(c_str(CStrType::CStr))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

/// Whether `index` is a range a slice or text is indexed by: one of the range types, or a pair
/// of bounds.
fn range_index(index: &Type) -> bool {
    match index {
        Type::Std(
            StdType::Range
            | StdType::RangeInclusive
            | StdType::RangeFrom
            | StdType::RangeTo
            | StdType::RangeToInclusive
            | StdType::RangeFull,
            _,
        ) => true,
        Type::Tuple(ends) => matches!(
            ends.as_slice(),
            [Type::Std(StdType::Bound, _), Type::Std(StdType::Bound, _)]
        ),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => false,
    }
}

/// The hasher a supported standard `BuildHasher` impl makes.
fn hasher_type(ty: &Type) -> Option<Type> {
    match ty {
        Type::Std(StdType::RandomState, _) => {
            Some(Type::Std(StdType::DefaultHasher, Tys::new(Vec::new())))
        }
        Type::Std(StdType::BuildHasherDefault, arguments) => arguments.first().cloned(),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}
