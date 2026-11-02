//! A `&mut` parameter whose borrow ends with the call is Swift's `inout`: the caller hands its
//! place, which the function reads and writes as Rust's does through the reference, and which
//! Swift's exclusivity holds to Rust's borrow rule.

use rydshift_ir::item::{Code, Function};
use rydshift_ir::types::Type;

use crate::swift::Expression as SwiftExpression;
use crate::types::changed_in_place;

/// The type of the place the parameter at `position` of `function`, a function of a module or of
/// a type's own impl, is handed `inout`. None where it takes a reference: it is no `&mut` the call
/// only passes, or what it refers to is an object Swift changes in place, a slice, or a type the
/// function is generic at.
pub(crate) fn passed_place(function: &Function, position: usize) -> Option<&Type> {
    let Code::Body { params, .. } = &function.code else {
        return None;
    };
    if !function
        .lending
        .get(position)
        .is_some_and(|lending| lending.passed())
    {
        return None;
    }
    let Type::Reference {
        mutable: true,
        pointee,
    } = &params.get(position)?.ty
    else {
        return None;
    };
    held_as_value(pointee).then_some(&**pointee)
}

/// Whether a place of `ty` is a value Swift copies, of a type the function names whole.
fn held_as_value(ty: &Type) -> bool {
    let mut parameters = Vec::new();
    ty.collect_parameters(&mut parameters);
    parameters.is_empty()
        && !changed_in_place(ty)
        && !matches!(
            ty,
            Type::Slice(_)
                | Type::Projection { .. }
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
        )
}

/// What a closure that stands for `function` hands its parameter at `position` from `value`, the
/// closure's `MutRef` of a `&mut`: the place the reference reaches, where the function takes it
/// `inout`, and the reference itself otherwise.
pub(crate) fn handed(
    function: &Function,
    position: usize,
    value: SwiftExpression,
) -> SwiftExpression {
    if passed_place(function, position).is_some() {
        SwiftExpression::InOut(Box::new(value.member("value")))
    } else {
        value
    }
}

/// Whether `function` takes any parameter `inout`, so a value of it is a closure that hands it
/// each place.
pub(crate) fn takes_inout(function: &Function) -> bool {
    (0..function.lending.len()).any(|position| passed_place(function, position).is_some())
}
