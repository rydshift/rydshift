//! `Any` and `TypeId`: a type's identity is the hash rustc's `TypeId` holds of it, which names
//! each type of the program apart.

use crate::runtime::javascript::RcField;
use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::any::{AnyFunction, Downcast, Identified};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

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
        // A trait object's identity is its vtable's, of the trait at `supertraits` from its own.
        if let ProofSource::Vtable { supertraits, .. } = &proof.source {
            let Some(object) = self.operands(arguments).into_iter().next() else {
                return self.rejected(span, "rydshift: `type_id` without its trait object");
            };
            let Some(holder) =
                self.vtable_holder(object, &proof.trait_ref.self_ty, supertraits, span)
            else {
                return self.js.undefined();
            };
            return self.js.member(holder, AnyMember::TypeId.as_str());
        }
        // A record generic code is handed is asked of the value, as a trait object's gives the
        // identity of the value it was made of.
        if let ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. } =
            proof.source
        {
            let js = &self.js;
            let Some(value) = self.operands(arguments).into_iter().next() else {
                return self.rejected(span, "rydshift: `type_id` without its receiver");
            };
            let Some(record) = self.trait_record(proof, span) else {
                return js.undefined();
            };
            let record_name = self.temp("record");
            self.push(js.let_decl(&record_name, None, Some(record), true));
            let member = |name: AnyMember| js.member(js.ident(&record_name), name.as_str());
            return js.conditional(
                js.binary(
                    member(AnyMember::TypeIdOf),
                    BinaryOperator::StrictEquality,
                    js.undefined(),
                ),
                member(AnyMember::TypeId),
                js.call(member(AnyMember::TypeIdOf), [value]),
            );
        }
        // What is borrowed is still evaluated, whatever it is.
        for operand in self.operands(arguments) {
            if !matches!(operand, JsExpression::Identifier(_)) {
                self.push(self.js.expr_stmt(operand));
            }
        }
        self.type_identity(proof, span)
            .unwrap_or_else(|| self.js.undefined())
    }

    /// A function that reads or compares a type's identity: `TypeId::of`, or a downcast, which
    /// compares the identity of the value of a `dyn Any`, its vtable's, or of a `dyn Error`, kept
    /// with its layout, with the identity of the type it names.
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
        let Some((downcast, identified)) = function.downcast() else {
            return identity;
        };
        let (Some(object), Some(argument)) = (values.into_iter().next(), arguments.first()) else {
            return self.rejected(span, "rydshift: a downcast without its trait object");
        };
        // A shared pointer holds the object as its value, and shares its allocation with the
        // pointer it was made of, which a downcast of it is.
        let counted = matches!(argument.ty, Type::Std(StdType::Rc, _));
        let pointer = self.spill("object", object, &argument.ty);
        let pair = if counted {
            let value = js.member(js.ident(&pointer), RcField::Value.as_str());
            self.spill_inferred("held", value)
        } else {
            pointer.clone()
        };
        let identity_name = self.temp("identity");
        self.push(js.let_decl(&identity_name, None, Some(identity), true));
        let identity = || js.ident(&identity_name);
        let data = || js.member(js.ident(&pair), DynField::Data.as_str());
        let (test, lend) = match identified {
            Identified::Any => (AnyMember::Holds, AnyMember::DowncastMut),
            Identified::Error => (AnyMember::HoldsError, AnyMember::DowncastErrorMut),
        };
        let beside = match identified {
            Identified::Any => DynField::Vtable,
            Identified::Error => DynField::Layout,
        };
        let named = impls.first().map(|proof| &proof.trait_ref.self_ty);
        let holds = js.call_typed(
            self.runtime_member(RuntimeValue::Dyn, test.as_str()),
            named
                .map(|named| self.compile_type(named))
                .into_iter()
                .collect(),
            [
                data(),
                js.member(js.ident(&pair), beside.as_str()),
                identity(),
            ],
        );
        let some = |value: JsExpression<'a>| js.call(self.runtime(RuntimeValue::Some), [value]);
        match downcast {
            Downcast::Is => holds,
            Downcast::Ref => js.conditional(holds, some(data()), js.null()),
            // A mutable borrow of a value-like type is a reference object, onto the pair's data.
            Downcast::Mut => match named {
                Some(named) if self.reference_is_boxed(named) => js.call_typed(
                    self.runtime_member(RuntimeValue::Dyn, lend.as_str()),
                    vec![self.compile_type(named)],
                    [js.ident(&pair), identity()],
                ),
                Some(_) | None => js.conditional(holds, some(data()), js.null()),
            },
            Downcast::Boxed => js.conditional(
                holds,
                js.call(
                    self.runtime(RuntimeValue::Ok),
                    [match named {
                        Some(named) if counted => {
                            self.counted_value(js.ident(&pointer), self.compile_type(named))
                        }
                        Some(_) | None => data(),
                    }],
                ),
                js.call(self.runtime(RuntimeValue::Err), [js.ident(&pointer)]),
            ),
        }
    }

    /// The identity of the type `proof` proves `Any` of: what the record of a bound holds, or the
    /// identity of a type the program names.
    pub(crate) fn type_identity(&self, proof: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        match proof.source {
            ProofSource::TypeIdentity(identity) => Some(self.js.string(&identity.to_string())),
            // Generic code is handed the layout of the whole type, which holds its identity.
            ProofSource::HandedTypeIdentity(site) => {
                let handed = self.site_layouts(Some(site), span).into_iter().next()?;
                Some(self.layout_identity(handed))
            }
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::Platform
            | ProofSource::OpaqueZip => {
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
