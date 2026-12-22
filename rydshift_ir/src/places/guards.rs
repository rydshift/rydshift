//! The guards of a `RefCell`, whose deref lends the value in the cell the guard borrows.

use super::roots::uncopied;
use crate::call::{Call, CallItem, TraitId};
use crate::expression::{Expression, ExpressionKind};
use crate::std_item::cell::CellFunction;
use crate::std_item::item::StdItem;
use crate::std_item::{StdTrait, StdType};
use crate::symbol::LocalId;
use crate::types::Type;

/// The reference to a guard of a `RefCell` that `call` derefs, where it does.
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
            Type::Std(StdType::Ref | StdType::RefMut, _)
        ))
    .then_some(guard)
}

/// The local that holds the guard a place is reached through where `inner` is its deref.
pub fn guard_local(inner: &Expression) -> Option<LocalId> {
    let ExpressionKind::Call { call, arguments } = &uncopied(inner).kind else {
        return None;
    };
    let ExpressionKind::Borrow { place, .. } =
        &uncopied(dereferenced_guard(call, arguments)?).kind
    else {
        return None;
    };
    match &uncopied(place).kind {
        ExpressionKind::Local(local) => Some(*local),
        _ => None,
    }
}
