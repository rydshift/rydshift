//! The ranges of rows of elements an index reads: each a window of where the row lies.

use crate::call::std_methods::StdTraitMethodName;
use crate::call::{Call, CallItem, TraitMethodId};
use crate::coercion::CoercionKind;
use crate::expression::{Expression, ExpressionKind};
use crate::std_item::StdType;
use crate::std_item::item::StdItem;
use crate::std_item::num::NumFunction;
use crate::std_item::ops::OpsFunction;
use crate::types::Type;

/// Whether `call` is a shared index, of the standard library's `Index`.
pub fn indexes(call: &Call) -> bool {
    match &call.item {
        CallItem::Std(StdItem::Ops(OpsFunction::Index)) => true,
        CallItem::TraitMethod {
            method: TraitMethodId::Std(method),
            ..
        } => method.method == StdTraitMethodName::Index,
        CallItem::Std(_)
        | CallItem::Host(_)
        | CallItem::Function(_)
        | CallItem::TraitMethod { .. } => false,
    }
}

/// The reference to the slice, the vector or the array `expression` gives a range of, where it is
/// a call that indexes one.
pub(super) fn ranged_row(expression: &Expression) -> Option<&Expression> {
    let ExpressionKind::Call { call, arguments } = &expression.kind else {
        return None;
    };
    let [row, index] = arguments.as_slice() else {
        return None;
    };
    let Type::Reference { pointee, .. } = &row.ty else {
        return None;
    };
    let held = matches!(
        **pointee,
        Type::Slice(_) | Type::Array { .. } | Type::Std(StdType::Vec, _)
    );
    (held && indexes(call) && !matches!(index.ty.peel_references(), Type::Int(_))).then_some(row)
}

/// The reference to an array `expression` makes a slice of, whole, a range of it or what a `Cow`
/// converted from it borrows, where `addressed` says the crate reads the address of such a slice,
/// which lies where the array does.
pub(super) fn sliced_array<'ir>(
    expression: &'ir Expression,
    addressed: &dyn Fn(&Type) -> bool,
) -> Option<&'ir Expression> {
    let array = if let ExpressionKind::Coerce {
        kind: CoercionKind::Unsize,
        operand,
    } = &expression.kind
    {
        operand
    } else if let Some(converted) = converted_row(expression) {
        converted
    } else {
        ranged_row(expression)?
    };
    match &array.ty {
        Type::Reference { pointee, .. }
            if let Type::Array { element, .. } = &**pointee
                && addressed(&Type::Slice(element.clone())) =>
        {
            Some(array)
        }
        _ => None,
    }
}

/// The reference `expression` converts to a `Cow` of a slice, where it is `From` or `Into` of one:
/// the `Cow` borrows what the reference refers to.
fn converted_row(expression: &Expression) -> Option<&Expression> {
    let ExpressionKind::Call { call, arguments } = &expression.kind else {
        return None;
    };
    let converts = match &call.item {
        CallItem::Std(StdItem::Num(NumFunction::From)) => true,
        CallItem::TraitMethod {
            method: TraitMethodId::Std(method),
            ..
        } => matches!(
            method.method,
            StdTraitMethodName::From | StdTraitMethodName::Into
        ),
        CallItem::Std(_)
        | CallItem::Host(_)
        | CallItem::Function(_)
        | CallItem::TraitMethod { .. } => false,
    };
    let [source] = arguments.as_slice() else {
        return None;
    };
    let borrows_row = matches!(&expression.ty, Type::Std(StdType::Cow, parts)
        if matches!(parts.first(), Some(Type::Slice(_))));
    (converts && borrows_row).then_some(source)
}
