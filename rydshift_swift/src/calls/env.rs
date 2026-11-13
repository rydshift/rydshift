//! A call of a function of `std::env`: a static of the runtime's `Env`, handed the bytes of each
//! name, value and path it views by `AsRef` as text. What it takes by value to view drops as it
//! returns.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::env::EnvFunction;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

/// Whether `proof` is of `AsRef` of `viewed`.
fn views(proof: &Proof, viewed: &Type) -> bool {
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        && proof.trait_ref.self_ty == *viewed
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn env_call(
        &mut self,
        function: EnvFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if function == EnvFunction::JoinPaths {
            return self.joined_paths(call, arguments, span, out);
        }
        let mut values = self.operands(arguments.iter(), out)?;
        let mut dropped = Vec::new();
        if function.views_operands() {
            for (argument, value) in arguments.iter().zip(values.iter_mut()) {
                // `split_paths` borrows what it views; the others take it by value.
                let viewed = if function == EnvFunction::SplitPaths {
                    argument.ty.peel_references()
                } else {
                    &argument.ty
                };
                let Some(proof) = call.proofs.iter().find(|proof| views(proof, viewed)) else {
                    self.module.error(
                        span,
                        "rydshift: an environment function without the `AsRef` it views its operand by",
                    );
                    return None;
                };
                let held = if function.takes_values() && self.module.has_glue(&argument.ty, span)? {
                    let held = self.spill(value.clone(), out);
                    dropped.extend(self.module.drop_value(&argument.ty, held.clone(), span)?);
                    held
                } else {
                    value.clone()
                };
                *value = SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                    .member("asRef")
                    .call(vec![held])
                    .tried();
            }
        }
        // Setting or removing a variable panics where the system refuses it.
        let panics = if matches!(function, EnvFunction::SetVar | EnvFunction::RemoveVar) {
            Panics::May
        } else {
            Panics::Never
        };
        let made = self.runtime_call_values(
            Called::Made(Runtime::Env, function.runtime_name()),
            panics,
            values,
            span,
        )?;
        self.dropping_after(made, dropped, output, span)
    }

    /// `join_paths` of the iterable `arguments` begin with, handed the witnesses of its
    /// `IntoIterator`, of the `AsRef` its items are viewed by, and its items' glue.
    fn joined_paths(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let iterable = call
            .proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator));
        let view = call.proofs.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        });
        let (Some(iterable), Some(view)) = (iterable, view) else {
            self.module.error(
                span,
                "rydshift: `join_paths` without the iterator or the view of its items",
            );
            return None;
        };
        let mut values = self.operands(arguments.iter(), out)?;
        values.push(SwiftExpression::Metatype(
            self.module.witness_type(iterable, span)?,
        ));
        values.push(SwiftExpression::Metatype(
            self.module.witness_type(view, span)?,
        ));
        values.push(SwiftExpression::Metatype(
            self.module.drop_glue_type(&view.trait_ref.self_ty, span)?,
        ));
        self.runtime_call_values(
            Called::Made(Runtime::Env, EnvFunction::JoinPaths.runtime_name()),
            Panics::May,
            values,
            span,
        )
    }
}
