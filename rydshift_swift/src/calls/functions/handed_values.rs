//! What a function of the crate is handed of each argument, as the parameter it declares takes it.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::addressed_references::signatures::Slot;
use crate::swift::Expression as SwiftExpression;

impl Lowering<'_, '_> {
    /// `value`, `argument` lowered, as `function` takes it at `position`, which it declares
    /// `declared`: the window of where a slice lies where generic code keeps that, and a `Cow`
    /// whose borrow keeps its place as the `Cow` of the value it borrows where generic code holds a
    /// `Cow` of what one of its type parameters is, or as that code's `Cow` where it keeps the
    /// place too (`kept_cows.rs`).
    pub(super) fn handed_value(
        &mut self,
        value: SwiftExpression,
        function: &Function,
        (position, declared): (usize, &Type),
        argument: &Expression,
        span: SpanId,
    ) -> SwiftExpression {
        self.module.keeps_changed(
            |parameter| {
                let addressed = &self.module.context.addressed;
                addressed.signature_holds(function, parameter)
            },
            declared,
            &argument.ty,
        );
        if self
            .module
            .keeps_generic_slice(function, declared, &argument.ty)
            || self
                .module
                .takes_generic_slice(function, Slot::Parameter(position), declared)
        {
            return self.lent_operand(value, span, position);
        }
        // One the function takes as its `MutRef` keeps its place.
        let taken = self.module.addressed_parameter(function, declared)
            || self
                .module
                .signature_ref(function, Slot::Parameter(position), declared);
        if !taken && self.module.plain_cow(declared, &argument.ty) {
            return value.member("plain");
        }
        self.handed_kept_cow(value, function, (position, declared), &argument.ty, span)
    }

    /// Each of `values`, of `arguments` to a method declared to take `params`, handed as `Self` to
    /// the impl `receiver` selects at the call at `span` where that impl is generic over what a
    /// `Cow` borrows: a `Cow` whose borrow keeps its place as the `Cow` of the value, or as the
    /// impl's `Cow` where it keeps the place too (`kept_cows.rs`). One handed as its `MutRef`, as
    /// `kept` says, keeps its place.
    pub(super) fn plain_selves(
        &self,
        values: &mut [SwiftExpression],
        (receiver, params): (Option<&Proof>, &[Type]),
        (arguments, kept): (&[Expression], &[bool]),
        span: SpanId,
    ) {
        let Some(ProofSource::Local(symbol)) = receiver.map(|proof| &proof.source) else {
            return;
        };
        let Some(implementation) = self.module.context.index.implementation(*symbol) else {
            return;
        };
        let own = &implementation.self_ty;
        for (position, (((value, argument), declared), kept)) in values
            .iter_mut()
            .zip(arguments)
            .zip(params)
            .zip(kept)
            .enumerate()
        {
            let declared = declared.replaced(&|part| {
                matches!(part, Type::Parameter(parameter) if parameter.is_self).then(|| own.clone())
            });
            if *kept {
                continue;
            }
            *value = if self.module.plain_cow(&declared, &argument.ty) {
                value.clone().member("plain")
            } else {
                self.kept_self_cow(value.clone(), &declared, &argument.ty, (span, position))
            };
        }
    }
}
