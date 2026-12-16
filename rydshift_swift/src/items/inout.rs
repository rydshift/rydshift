//! A `&mut` parameter whose borrow ends with the call is Swift's `inout`: the caller hands its
//! place, which the function reads and writes as Rust's does through the reference, and which
//! Swift's exclusivity holds to Rust's borrow rule. One to a value whose addresses the crate
//! that generates the function reads is a `MutRef`, which keeps where its place lies.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::{Code, Function, Lending, TraitMethod};
use rydshift_ir::types::Type;

use crate::CrateContext;
use crate::index::Owner;
use crate::swift::Expression as SwiftExpression;
use crate::types::mutable_reference_is_object;

/// The type of the place the parameter at `position` of `function`, a function of a module or of
/// a type's own impl, is handed `inout`. None where it takes a reference: it is no `&mut` the call
/// only passes, the reference is the runtime's object it refers to, or it keeps its place's
/// address.
pub(crate) fn passed_place<'ir>(
    context: &CrateContext<'_>,
    function: &'ir Function,
    position: usize,
) -> Option<&'ir Type> {
    let ty = match &function.code {
        Code::Body { params, .. } | Code::Declared { params, .. } => &params.get(position)?.ty,
        Code::Island(island) => &island.params.get(position)?.ty,
    };
    passed_type(ty, function.lending.get(position))
        .filter(|pointee| !addressed_place(context, function, pointee))
}

/// Whether `function`, of a module or of a type's own impl, takes a `&mut` of `pointee` as a
/// `MutRef` that keeps where its place lies: the crate that generates it reads the addresses of
/// such references. A trait's method takes what its protocol does, in every crate alike.
fn addressed_place(context: &CrateContext<'_>, function: &Function, pointee: &Type) -> bool {
    !matches!(pointee, Type::Slice(_) | Type::Str | Type::TraitObject(_))
        && matches!(
            context.index.function(function.symbol),
            Some((Owner::Module | Owner::Inherent(_), _))
        )
        && context.addressed.signature_holds(function, pointee)
}

/// The type of the place the parameter at `position` of `function` is handed `inout`, as every
/// declaration and call of it agrees: its own for a function of a module, of a type's own impl,
/// or a destructor; the requirement's for a method of a trait of the crate's, its default and
/// each impl's, so a protocol and its witnesses agree; and for an impl of a trait of the standard
/// library's its own, but for a reference that is its object or slice view, which the runtime's
/// protocol takes as it is.
pub(crate) fn member_place<'ir>(
    context: &CrateContext<'ir>,
    function: &'ir Function,
    position: usize,
) -> Option<&'ir Type> {
    let (owner, _) = context.index.function(function.symbol)?;
    match owner {
        Owner::Module | Owner::Inherent(_) => passed_place(context, function, position),
        Owner::Trait(_) => {
            let method = context.index.trait_method(function.symbol)?;
            requirement_place(method, position)
                .filter(|_| passed_place(context, function, position).is_some())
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
                requirement_place(method, position)
                    .filter(|_| passed_place(context, function, position).is_some())
            }
            TraitId::Std(_) => passed_place(context, function, position)
                .filter(|pointee| !passed_directly(pointee)),
        },
    }
}

/// The type of the place a trait requirement's parameter at `position` is handed `inout`.
pub(crate) fn requirement_place(method: &TraitMethod, position: usize) -> Option<&Type> {
    declared_place(&method.params, &method.lending, position)
}

/// The same of a method declared to take `params`, whose borrows outlive as `lending` says.
pub(crate) fn declared_place<'ty>(
    params: &'ty [Type],
    lending: &[Lending],
    position: usize,
) -> Option<&'ty Type> {
    passed_type(params.get(position)?, lending.get(position))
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
    // A parameter or a projection can be a reference-semantic runtime object. Its requirement must
    // take `MutRef`; an impl for an object meets it through the lent-member adapter.
    if matches!(**pointee, Type::Parameter(_) | Type::Projection { .. }) {
        return None;
    }
    // A `&mut` that is the runtime's object is the object, whose contents change in place.
    (!mutable_reference_is_object(pointee)).then_some(&**pointee)
}

/// Whether a `&mut` of `pointee` is the Swift value itself, an object of the runtime's that takes
/// its replacement in place or a slice's mutable view, rather than a `MutRef` of a place.
pub(crate) fn passed_directly(pointee: &Type) -> bool {
    mutable_reference_is_object(pointee) || matches!(pointee, Type::Slice(_))
}

/// What a closure that stands for `function` hands its parameter at `position` from `value`, the
/// closure's `MutRef` of a `&mut`: the place the reference reaches, where the function takes it
/// `inout`, and the reference itself otherwise.
pub(crate) fn handed(
    context: &CrateContext<'_>,
    function: &Function,
    position: usize,
    value: SwiftExpression,
) -> SwiftExpression {
    if passed_place(context, function, position).is_some() {
        SwiftExpression::InOut(Box::new(value.member("value")))
    } else {
        value
    }
}

/// Whether `function` takes any parameter `inout`, so a value of it is a closure that hands it
/// each place.
pub(crate) fn takes_inout(context: &CrateContext<'_>, function: &Function) -> bool {
    (0..function.lending.len()).any(|position| passed_place(context, function, position).is_some())
}
