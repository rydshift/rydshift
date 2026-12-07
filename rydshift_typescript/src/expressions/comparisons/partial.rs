//! `PartialOrd` and `PartialEq` calls.

use oxc_ast::ast::{Expression as JsExpression, UnaryOperator};
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::symbol::SpanId;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::ordering::CmpRelation;
use super::super::super::runtime::trait_records::TraitMethod;
use super::ComparisonCall;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn partial_ord(
        &self,
        function: CmpFunction,
        call: ComparisonCall<'_>,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let impls = call.impls;
        let js = &self.js;
        let (Some(left), Some(right), Some(_)) = (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: partial comparison without two operands");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialOrd), span)
        else {
            return js.undefined();
        };
        // The relation is the type's own method when it has one, as Rust calls it.
        let relation = match function {
            CmpFunction::PartialLt => CmpRelation::Lt,
            CmpFunction::PartialLe => CmpRelation::Le,
            CmpFunction::PartialGt => CmpRelation::Gt,
            CmpFunction::PartialGe => CmpRelation::Ge,
            CmpFunction::Max
            | CmpFunction::Min
            | CmpFunction::MinMethod
            | CmpFunction::MaxMethod
            | CmpFunction::Clamp
            | CmpFunction::PartialEq
            | CmpFunction::PartialNe
            | CmpFunction::AssertReceiverIsTotalEq
            | CmpFunction::PartialCmp
            | CmpFunction::OrdCmp
            | CmpFunction::OrderingThen
            | CmpFunction::OrderingThenWith
            | CmpFunction::OrderingReverse
            | CmpFunction::OrderingIsLt
            | CmpFunction::OrderingIsLe
            | CmpFunction::OrderingIsGt
            | CmpFunction::OrderingIsGe
            | CmpFunction::OrderingIsEq
            | CmpFunction::OrderingIsNe
            | CmpFunction::DiscriminantValue => {
                return self.rejected(span, "rydshift: non-ordering comparison used as PartialOrd");
            }
        };
        js.call(
            self.runtime_member(RuntimeValue::Cmp, relation.as_str()),
            [record, left, right]
                .into_iter()
                .chain(self.comparison_location(call, TraitId::Std(StdTrait::PartialOrd), span)),
        )
    }

    pub(super) fn partial_eq(
        &self,
        function: CmpFunction,
        call: ComparisonCall<'_>,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let impls = call.impls;
        let js = &self.js;
        let (Some(left), Some(right), Some(_)) = (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: equality comparison without two operands");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialEq), span)
        else {
            return js.undefined();
        };
        let location = self.comparison_location(call, TraitId::Std(StdTrait::PartialEq), span);
        if function == CmpFunction::PartialEq {
            js.call(
                js.member(record, TraitMethod::Eq.as_str()),
                [left, right].into_iter().chain(location),
            )
        } else {
            js.call(
                self.runtime_member(RuntimeValue::Cmp, CmpRelation::Ne.as_str()),
                [record, left, right].into_iter().chain(location),
            )
        }
    }

    pub(super) fn partial_cmp(
        &self,
        call: ComparisonCall<'_>,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let impls = call.impls;
        let js = &self.js;
        let (Some(left), Some(right), Some(_)) = (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: partial comparison without two operands");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialOrd), span)
        else {
            return js.undefined();
        };
        js.call(
            js.member(record, TraitMethod::PartialCmp.as_str()),
            [left, right].into_iter().chain(self.comparison_location(
                call,
                TraitId::Std(StdTrait::PartialOrd),
                span,
            )),
        )
    }

    /// `Eq::assert_receiver_is_total_eq`: the receiver, evaluated, but where the record of
    /// `PartialEq` carries the program's own, as a caller's or an impl's that writes one does.
    pub(super) fn assert_receiver_is_total_eq(
        &self,
        impls: &[Proof],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(receiver) = values.next() else {
            return self.rejected(
                span,
                "rydshift: `assert_receiver_is_total_eq` without its receiver",
            );
        };
        let carried = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq))
            .is_some_and(|proof| proof.asserted.is_some() || handed(&proof.source));
        if !carried {
            return self.js.unary(UnaryOperator::Void, receiver);
        }
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialEq), span)
        else {
            return self.js.undefined();
        };
        self.js.call(
            self.runtime_member(
                RuntimeValue::Cmp,
                TraitMethod::AssertReceiverIsTotalEq.as_str(),
            ),
            [record, receiver],
        )
    }
}

/// Whether a record proved by `source` is one a caller hands, which may carry what the program's
/// impl writes of its own.
const fn handed(source: &ProofSource) -> bool {
    match source {
        ProofSource::EnclosingBound { .. }
        | ProofSource::AssociatedTypeBound { .. }
        | ProofSource::Vtable { .. } => true,
        ProofSource::Local(_)
        | ProofSource::Standard
        | ProofSource::Builtin
        | ProofSource::Platform
        | ProofSource::TypeName(_)
        | ProofSource::HandedTypeName(_)
        | ProofSource::TypeIdentity(_)
        | ProofSource::HandedTypeIdentity(_)
        | ProofSource::OpaqueZip => false,
    }
}
