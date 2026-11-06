//! `Any` and `TypeId`: a type's identity is the hash rustc's `TypeId` holds of it, which names
//! each type of the program apart.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::any::AnyFunction;
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{AnyMember, DynField};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `Any` for a type a call names: its identity.
    pub(crate) fn any_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let identity = self.type_identity(bound, span)?;
        Some(
            self.js
                .object([(AnyMember::TypeId.as_str().to_string(), identity)]),
        )
    }

    /// `Any::type_id` of what `arguments` borrows: the identity `proof` gives.
    pub(super) fn type_id_call(
        &self,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        // What is borrowed is still evaluated, whatever it is.
        for operand in self.operands(arguments) {
            if !matches!(operand, JsExpression::Identifier(_)) {
                self.push(self.js.expr_stmt(operand));
            }
        }
        self.type_identity(proof, span)
            .unwrap_or_else(|| self.js.undefined())
    }

    /// A function that reads or compares a type's identity.
    pub(crate) fn any_call(
        &self,
        function: AnyFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(identity) = impls
            .first()
            .and_then(|proof| self.type_identity(proof, span))
        else {
            return js.undefined();
        };
        if function == AnyFunction::TypeOf {
            return identity;
        }
        let (Some(object), Some(argument)) = (values.into_iter().next(), arguments.first()) else {
            return self.rejected(span, "rydshift: a downcast without its trait object");
        };
        let pair = self.spill("object", object, &argument.ty);
        let identity_name = self.temp("identity");
        self.push(js.let_decl(&identity_name, None, Some(identity), true));
        let identity = || js.ident(&identity_name);
        let data = || js.member(js.ident(&pair), DynField::Data.as_str());
        let holds = js.call_typed(
            self.runtime_member(RuntimeValue::Dyn, AnyMember::Holds.as_str()),
            impls
                .first()
                .map(|proof| self.compile_type(&proof.trait_ref.self_ty))
                .into_iter()
                .collect(),
            [
                data(),
                js.member(js.ident(&pair), DynField::Vtable.as_str()),
                identity(),
            ],
        );
        let some = |value: JsExpression<'a>| js.call(self.runtime(RuntimeValue::Some), [value]);
        match function {
            AnyFunction::TypeOf => self.rejected(span, "rydshift: an identity read as a downcast"),
            AnyFunction::Is => holds,
            AnyFunction::DowncastRef => js.conditional(holds, some(data()), js.null()),
            // A mutable borrow of a value-like type is a reference object, onto the pair's data.
            AnyFunction::DowncastMut => match impls.first().map(|proof| &proof.trait_ref.self_ty) {
                Some(named) if self.reference_is_boxed(named) => js.call_typed(
                    self.runtime_member(RuntimeValue::Dyn, AnyMember::DowncastMut.as_str()),
                    vec![self.compile_type(named)],
                    [js.ident(&pair), identity()],
                ),
                Some(_) | None => js.conditional(holds, some(data()), js.null()),
            },
            AnyFunction::BoxDowncast => js.conditional(
                holds,
                js.call(self.runtime(RuntimeValue::Ok), [data()]),
                js.call(self.runtime(RuntimeValue::Err), [js.ident(&pair)]),
            ),
        }
    }

    /// The identity of the type `proof` proves `Any` of: what the record of a bound holds, or the
    /// identity of a type the program names.
    fn type_identity(&self, proof: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        match proof.source {
            ProofSource::TypeIdentity(identity) => Some(self.js.string(&identity.to_string())),
            ProofSource::HandedTypeIdentity(_) => {
                self.error(
                    span,
                    "rydshift: the TypeScript back end does not translate the identity of a type generic code builds",
                );
                None
            }
            ProofSource::Standard | ProofSource::Builtin | ProofSource::OpaqueZip => {
                self.error(span, "rydshift: an `Any` proof without its type's identity");
                None
            }
            ProofSource::Local(_)
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => Some(
                self.js
                    .member(self.trait_record(proof, span)?, AnyMember::TypeId.as_str()),
            ),
        }
    }
}
