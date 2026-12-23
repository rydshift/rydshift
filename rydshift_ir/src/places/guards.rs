//! What lends a value of the standard library's that holds it: the guards of a `RefCell`, a lock
//! or a heap, whose deref lends the value in what the guard borrows, a counted pointer, whose deref
//! lends it in the allocation its clones share, and the entries of a map; and what only a bound says
//! lends a part of itself to change.

use super::roots::uncopied;
use crate::call::{Call, CallItem, TraitId, TraitMethodId};
use crate::expression::{Expression, ExpressionKind};
use crate::std_item::cell::CellFunction;
use crate::std_item::collection::CollectionKind;
use crate::std_item::item::StdItem;
use crate::std_item::once::OnceFunction;
use crate::std_item::traits::ViewTrait;
use crate::std_item::{StdTrait, StdType};
use crate::symbol::LocalId;
use crate::types::Type;

/// The reference to a guard of a `RefCell`, a lock or a heap, or to a counted pointer, that `call`
/// derefs, where it does.
pub fn dereferenced_guard<'ir>(
    call: &Call,
    arguments: &'ir [Expression],
) -> Option<&'ir Expression> {
    let derefs = matches!(
        call.item,
        CallItem::Std(StdItem::Cell(
            CellFunction::RefDeref | CellFunction::RefMutDeref | CellFunction::RcDeref
        )) | CallItem::TraitMethod {
            trait_id: TraitId::Std(StdTrait::Deref | StdTrait::DerefMut),
            ..
        }
    );
    let [guard] = arguments else {
        return None;
    };
    (derefs
        && matches!(
            guard.ty.peel_references(),
            Type::Std(
                StdType::Ref
                    | StdType::RefMut
                    | StdType::MutexGuard
                    | StdType::RwLockReadGuard
                    | StdType::RwLockWriteGuard
                    | StdType::PeekMut
                    | StdType::Rc,
                _
            )
        ))
    .then_some(guard)
}

/// The reference to a lazy cell or lock whose value `call` gives, making it where it was not.
pub fn forced_lazy<'ir>(call: &Call, arguments: &'ir [Expression]) -> Option<&'ir Expression> {
    let forces = matches!(
        call.item,
        CallItem::Std(StdItem::Once(
            OnceFunction::LazyForce | OnceFunction::LazyForceMut
        )) | CallItem::TraitMethod {
            trait_id: TraitId::Std(StdTrait::Deref | StdTrait::DerefMut),
            ..
        }
    );
    let [lazy] = arguments else {
        return None;
    };
    (forces
        && matches!(
            lazy.ty.peel_references(),
            Type::Std(StdType::LazyCell | StdType::LazyLock, _)
        ))
    .then_some(lazy)
}

/// The type parameter or the projection a part of which `call`, of `arguments`, lends to change, by
/// the impl of `IndexMut`, `DerefMut`, `AsMut` or `BorrowMut` a bound proves: the impl gives the part
/// where it lies in what generic code hands it.
pub fn lends_to_change_by_bound<'ir>(
    call: &Call,
    arguments: &'ir [Expression],
) -> Option<&'ir Type> {
    let CallItem::TraitMethod {
        method: TraitMethodId::Std(method),
        ..
    } = &call.item
    else {
        return None;
    };
    let lends = matches!(
        method.trait_id,
        StdTrait::IndexMut
            | StdTrait::DerefMut
            | StdTrait::View(ViewTrait::AsMut | ViewTrait::BorrowMut)
    );
    let holder = arguments.first()?.ty.peel_references();
    (lends && matches!(holder, Type::Parameter(_) | Type::Projection { .. })).then_some(holder)
}

/// The local that holds the guard a place is reached through where `inner` is its deref.
pub fn guard_local(inner: &Expression) -> Option<LocalId> {
    let ExpressionKind::Call { call, arguments } = &uncopied(inner).kind else {
        return None;
    };
    let ExpressionKind::Borrow { place, .. } = &uncopied(dereferenced_guard(call, arguments)?).kind
    else {
        return None;
    };
    if let ExpressionKind::Local(local) = &uncopied(place).kind {
        Some(*local)
    } else {
        None
    }
}

/// The kind of map `entry`, or what it refers to, is an entry of, and the map's type arguments.
pub fn entered_map(entry: &Type) -> Option<(CollectionKind, &[Type])> {
    let entry = entry.peel_references();
    if let Type::Std(StdType::HashEntry(_), parts) = entry {
        Some((CollectionKind::HashMap, parts))
    } else if let Type::Std(StdType::BTreeEntry(_), parts) = entry {
        Some((CollectionKind::BTreeMap, parts))
    } else {
        None
    }
}

/// What the `Cow` a value of `ty` is, or a shared reference to one refers to, borrows.
pub fn cow_borrowed(ty: &Type) -> Option<&Type> {
    let cow = match ty {
        Type::Reference {
            mutable: false,
            pointee,
        } => pointee.as_ref(),
        ty => ty,
    };
    match cow {
        Type::Std(StdType::Cow, parts) => parts.first(),
        _ => None,
    }
}

/// Whether `ty` is a `Cow` of what one of the code's type parameters is, or a shared reference to
/// one: generic code holds it of the value it borrows.
pub fn generic_cow(ty: &Type) -> bool {
    matches!(
        cow_borrowed(ty),
        Some(Type::Parameter(_) | Type::Projection { .. })
    )
}
