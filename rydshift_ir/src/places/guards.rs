//! What lends a value of the standard library's that holds it: the guards of a `RefCell`, a lock
//! or a heap, whose deref lends the value in what the guard borrows, and the entries of a map.

use super::roots::uncopied;
use crate::call::{Call, CallItem, TraitId};
use crate::expression::{Expression, ExpressionKind};
use crate::std_item::cell::CellFunction;
use crate::std_item::collection::CollectionKind;
use crate::std_item::item::StdItem;
use crate::std_item::{StdTrait, StdType};
use crate::symbol::LocalId;
use crate::types::Type;

/// The reference to a guard of a `RefCell`, a lock or a heap that `call` derefs, where it does.
pub fn dereferenced_guard<'ir>(
    call: &Call,
    arguments: &'ir [Expression],
) -> Option<&'ir Expression> {
    let derefs = matches!(
        call.item,
        CallItem::Std(StdItem::Cell(
            CellFunction::RefDeref | CellFunction::RefMutDeref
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
                    | StdType::PeekMut,
                _
            )
        ))
    .then_some(guard)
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
