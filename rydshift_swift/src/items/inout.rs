//! A `&mut` parameter whose borrow ends with the call is Swift's `inout`: the caller hands its
//! place, which the function reads and writes as Rust's does through the reference, and which
//! Swift's exclusivity holds to Rust's borrow rule.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::{Code, Function, Lending, TraitMethod};
use rydshift_ir::types::Type;

use crate::CrateContext;
use crate::index::Owner;
use crate::swift::Expression as SwiftExpression;
use crate::types::changed_in_place;

/// The type of the place the parameter at `position` of `function`, a function of a module or of
/// a type's own impl, is handed `inout`. None where it takes a reference: it is no `&mut` the call
/// only passes, or what it refers to is an object of the runtime's, which the reference is.
pub(crate) fn passed_place(function: &Function, position: usize) -> Option<&Type> {
    let ty = match &function.code {
        Code::Body { params, .. } => &params.get(position)?.ty,
        Code::Island(island) => &island.params.get(position)?.ty,
    };
    passed_type(ty, function.lending.get(position))
}

/// The type of the place the parameter at `position` of `function` is handed `inout`, as every
/// declaration and call of it agrees: its own for a function of a module, of a type's own impl,
/// or a destructor; the requirement's for a method of a trait of the crate's, its default and
/// each impl's, so a protocol and its witnesses agree.
pub(crate) fn member_place<'ir>(
    context: &CrateContext<'ir>,
    function: &'ir Function,
    position: usize,
) -> Option<&'ir Type> {
    let (owner, _) = context.index.function(function.symbol)?;
    match owner {
        Owner::Module | Owner::Inherent(_) => passed_place(function, position),
        Owner::Trait(_) => {
            let method = context.index.trait_method(function.symbol)?;
            requirement_place(method, position).and(passed_place(function, position))
        }
        Owner::TraitImpl(implementation) => match implementation.trait_ref.as_ref()?.trait_id {
            TraitId::User(trait_symbol) => {
                let name = context.index.item_name(context.krate, function.symbol)?;
                let method = context
                    .index
                    .trait_item(trait_symbol)?
                    .methods
                    .iter()
                    .find(|method| {
                        context
                            .index
                            .item_name(context.krate, method.symbol)
                            .is_some_and(|declared| declared == name)
                    })?;
                requirement_place(method, position).and(passed_place(function, position))
            }
            // The runtime's protocol of a standard trait takes an object of the runtime's as
            // the object, which a `&mut` of one is.
            TraitId::Std(_) => {
                passed_place(function, position).filter(|pointee| !changed_in_place(pointee))
            }
        },
    }
}

/// The type of the place a trait requirement's parameter at `position` is handed `inout`.
pub(crate) fn requirement_place(method: &TraitMethod, position: usize) -> Option<&Type> {
    passed_type(method.params.get(position)?, method.lending.get(position))
}

fn passed_type<'ty>(ty: &'ty Type, lending: Option<&Lending>) -> Option<&'ty Type> {
    if !lending.is_some_and(|lending| lending.passed()) {
        return None;
    }
    let Type::Reference {
        mutable: true,
        pointee,
    } = ty
    else {
        return None;
    };
    // A `&mut` of an object of the runtime's is the object, whose contents change in place.
    (!changed_in_place(pointee)).then_some(&**pointee)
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
