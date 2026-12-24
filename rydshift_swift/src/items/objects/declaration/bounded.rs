//! A method of a trait object's vtable that declares bounds of its own, on the trait's
//! parameters: its object requirement, its conformers' members and its witness's member are its
//! trait's requirement, which takes the witnesses of those bounds, the glue and the layouts it is
//! handed after its arguments. Each forwards all of them to the impl, and a call through the
//! object is a call of the object's witness, handed what a call through a bound hands.

use rydshift_ir::item::{RequirementCaller, Trait};
use rydshift_ir::symbol::SpanId;

use super::support::{counted_receiver, receiver};
use super::{Holder, object_method_name, witness_value};
use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::items::names::shim_name;
use crate::items::objects::shape::{ObjectMethod, ObjectShape};
use crate::swift::retyped::retype_function;
use crate::swift::{Declaration, Expression, Function as SwiftFunction, Literal, Statement};
use crate::swift::{Param, Type as SwiftType};
use crate::witnesses::associated::bound_member;

/// What a function taking `params` hands on of them, after its receiver.
fn forwarded(params: &[Param]) -> Vec<Expression> {
    params
        .iter()
        .map(|param| {
            let value = Expression::name(&param.name);
            if param.inout {
                Expression::InOut(Box::new(value))
            } else {
                value
            }
        })
        .collect()
}

impl<'ir> SwiftCodegen<'ir> {
    /// The requirement of `method` in its trait's protocol, without the caller's location where
    /// only an impl tracks it and `untracked`: a call through an object does not hand it, as
    /// Rust's shim hands the impl's own.
    fn bounded_requirement(
        &self,
        method: &ObjectMethod<'ir>,
        trait_item: &'ir Trait,
        untracked: bool,
        place: SpanId,
    ) -> Option<SwiftFunction> {
        let own = own_bound(trait_item)?;
        let declared = self.trait_scoped(trait_item, own, || {
            self.requirement(method.method, trait_item)
        })?;
        let Declaration::Function(mut function) = declared else {
            self.error(place, "rydshift: a trait's requirement that is no function");
            return None;
        };
        if untracked && method.method.caller == RequirementCaller::ImplTracked {
            function.params.pop();
        }
        Some(function)
    }

    /// The object protocol's requirement of `method`: the trait's, on the object, without the
    /// receiver.
    pub(super) fn bounded_object_requirement(
        &self,
        shape: &ObjectShape<'ir>,
        method: &ObjectMethod<'ir>,
        trait_item: &'ir Trait,
        trait_name: &str,
        place: SpanId,
    ) -> Option<SwiftFunction> {
        let mut function = self.bounded_requirement(method, trait_item, true, place)?;
        // The witness of a bound of the trait's parameters is the protocol's `BoundN`, and the
        // object protocol's associated type named for it.
        let names: Vec<(String, String)> = self
            .named_parameter_bounds(shape)?
            .into_iter()
            .map(|named| (bound_member(named.position), named.member))
            .collect();
        retype_function(&mut function, &|ty| ty.self_members_renamed(&names));
        let (mut generics, mut params) = counted_receiver(method.receiver);
        generics.append(&mut function.generics);
        params.extend(function.params.into_iter().skip(1));
        function.generics = generics;
        function.params = params;
        function.name = object_method_name(trait_name, &method.name);
        function.is_static = false;
        function.body = None;
        Some(function)
    }

    /// The member of a conformer of `holder` that meets the object requirement of `method` of
    /// `trait_item`, named `trait_name`: the impl's, on what the conformer holds, handed all the
    /// requirement is.
    pub(super) fn bounded_conformer_method(
        &self,
        shape: &ObjectShape<'ir>,
        method: &ObjectMethod<'ir>,
        (trait_item, trait_name): (&'ir Trait, &str),
        holder: Holder,
        witness: &SwiftType,
        place: SpanId,
    ) -> Option<SwiftFunction> {
        let mut function =
            self.bounded_object_requirement(shape, method, trait_item, trait_name, place)?;
        let called = match method.method.caller {
            RequirementCaller::ImplTracked => shim_name(&method.name),
            RequirementCaller::Own | RequirementCaller::Tracked => method.name.clone(),
        };
        let held = receiver(holder, method.receiver, witness_value(witness));
        function.body = Some(match held {
            Some(held) => {
                let skipped = usize::from(matches!(
                    method.receiver,
                    crate::items::objects::shape::Receiver::Counted
                ));
                let arguments = std::iter::once(held)
                    .chain(forwarded(
                        function.params.get(skipped..).unwrap_or_default(),
                    ))
                    .collect();
                vec![Statement::Return(Some(
                    Expression::TypeName(witness.clone())
                        .member(&called)
                        .call(arguments)
                        .tried(),
                ))]
            }
            // Rust calls no method through an object that cannot hand it its receiver.
            None => vec![Statement::Expression(
                Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                    Literal::String(
                        "a method called through a trait object that cannot hand it its receiver"
                            .to_owned(),
                    ),
                )]),
            )],
        });
        Some(function)
    }

    /// The member of the object's witness that meets the trait's requirement of `method`: the
    /// object's own requirement, called on `held`, the object its receiver is, with what the
    /// receiver hands first, `leading`.
    pub(super) fn bounded_witness_method(
        &self,
        method: &ObjectMethod<'ir>,
        trait_item: &'ir Trait,
        trait_name: &str,
        held: Expression,
        leading: Vec<Expression>,
        place: SpanId,
    ) -> Option<SwiftFunction> {
        let function = self.bounded_requirement(method, trait_item, false, place)?;
        // What the object's requirement takes: all but the caller's location only an impl
        // tracks.
        let handed = self.bounded_requirement(method, trait_item, true, place)?;
        let arguments = leading
            .into_iter()
            .chain(forwarded(handed.params.get(1..).unwrap_or_default()))
            .collect();
        let mut function = function;
        function.body = Some(vec![Statement::Return(Some(
            held.member(&object_method_name(trait_name, &method.name))
                .call(arguments)
                .tried(),
        ))]);
        Some(function)
    }
}
