//! Calls of `From`, `TryFrom` and `TryInto`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::atomic::{AtomicFunction, AtomicMethod};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::records::conversions::{blanket_into, cast_scalar};
use super::super::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `From::from` of the one of `values`, that of the one of `arguments`.
    pub(super) fn call_of_from(
        &self,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let (Some(argument), Some(value)) = (arguments.first(), values.into_iter().next()) else {
            return self.rejected(span, "rydshift: From conversion without an argument");
        };
        let proof = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::From));
        // A bound's impl is its record's, whatever type it makes.
        let bounded = proof.is_some_and(|proof| {
            matches!(
                proof.source,
                ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
            )
        });
        if bounded || matches!(output.peel_references(), Type::Parameter(_)) {
            let Some(record) = proof.and_then(|proof| self.trait_record(proof, span)) else {
                return self.rejected(span, "rydshift: From parameter has no proof");
            };
            self.js
                .call(self.js.member(record, TraitMethod::From.as_str()), [value])
        } else if matches!(output.peel_references(), Type::Std(StdType::Atomic, _)) {
            self.atomic_call(
                AtomicFunction::Method(AtomicMethod::New),
                arguments,
                vec![value],
            )
        } else {
            self.converted(value, &argument.ty, output, impls, layouts, span)
        }
    }

    /// `TryFrom::try_from` or `TryInto::try_into` of the one of `values`, that of the one of
    /// `arguments`.
    pub(super) fn try_from_call(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let (Some(argument), Some(value)) = (arguments.first(), values.into_iter().next()) else {
            return self.rejected(span, "rydshift: TryFrom conversion without an argument");
        };
        let Type::Std(StdType::Result, result_arguments) = output.peel_references() else {
            return self.rejected(span, "rydshift: TryFrom result is not a Result");
        };
        let Some(target) = result_arguments.first() else {
            return self.rejected(span, "rydshift: TryFrom result has no success type");
        };
        // The impl of every type by its `Into`, where no cast of a scalar makes it.
        if !cast_scalar(&argument.ty)
            && let Some(into) = impls.iter().find_map(blanket_into)
        {
            return self
                .tried_by_into(into, value, span)
                .unwrap_or_else(|| self.js.undefined());
        }
        self.try_cast(value, &argument.ty, target, span)
    }
}
