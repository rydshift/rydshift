//! The record of an `Iterator` bound: how a generic item steps an iterator it is handed.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::{IterMethod, IteratorRecordMethod};
use super::super::runtime::records::RecordParameter;
use super::instantiate::instantiate_type;
use crate::codegen::traits::Codegen;
use crate::ir::call::{Proof, ProofSource};
use crate::ir::symbol::SpanId;
use crate::ir::types::{AssociatedTypeId, StdAssociatedType, Type};

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn iterator_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if matches!(
            bound.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) {
            return self.trait_record(bound, span);
        }
        let Type::Adt(symbol, _) = bound.trait_ref.self_ty.peel_references() else {
            let next = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
                self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IteratorRecordMethod::Next.as_str()),
                    [iterator],
                )
            });
            // The runtime's iterator gives the hint the standard one does.
            let size_hint = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
                let hint = self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IterMethod::SizeHint.as_str()),
                    [iterator],
                );
                self.size_hint_held(hint, span)
            });
            // A standard iterator's first type argument is its item.
            let item = match bound.trait_ref.self_ty.peel_references() {
                Type::Std(_, arguments) => arguments.first(),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            };
            return Some(self.iterator_record_value(next, Some(size_hint), item, span));
        };
        let Some(implementation) = self.index.implementation(bound.trait_ref.trait_id, *symbol)
        else {
            self.error(span, "rydshift: iterator implementation is unavailable");
            return None;
        };
        let Some(item_type) = implementation
            .associated_types
            .iter()
            .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))
        else {
            self.error(span, "rydshift: iterator implementation has no Item type");
            return None;
        };
        let method = |name: &str| {
            implementation.functions.iter().find(|function| {
                self.krate
                    .symbols
                    .get(function.symbol)
                    .is_some_and(|symbol| symbol.name == name)
            })
        };
        let Some(function) = method("next") else {
            self.error(span, "rydshift: iterator implementation has no next method");
            return None;
        };
        let next = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
            self.js.call(self.symbol(function.symbol, span), [iterator])
        });
        // An iterator that does not override `size_hint` has the default, which the runtime
        // gives where the record has none.
        let size_hint = method("size_hint").map(|function| {
            self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
                self.js.call(self.symbol(function.symbol, span), [iterator])
            })
        });
        let item = instantiate_type(&item_type.ty, &bound.type_arguments);
        Some(self.iterator_record_value(next, size_hint, Some(&item), span))
    }

    /// A member of an `Iterator` record: a function of the iterator.
    /// The record of a standard impl of `DoubleEndedIterator` or `ExactSizeIterator` for an
    /// iterator of the runtime: its `next_back`, or its `len`.
    pub(in crate::codegen::typescript) fn iterator_extension_record(
        &self,
        bound: &Proof,
        member: IteratorRecordMethod,
        method: IterMethod,
    ) -> JsExpression<'a> {
        let stepped = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
            let stepped = self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                [iterator],
            );
            // An exact size iterator's length is a `usize`, which the crate holds its own way.
            match member {
                IteratorRecordMethod::Len => self.runtime_index_held(stepped),
                IteratorRecordMethod::Next
                | IteratorRecordMethod::NextBack
                | IteratorRecordMethod::SizeHint => stepped,
            }
        });
        self.js.object([(member.as_str().to_string(), stepped)])
    }

    fn iterator_member(
        &self,
        self_ty: &Type,
        body: impl FnOnce(JsExpression<'a>) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let iterator = RecordParameter::Iterator.as_str();
        self.js.arrow_expr(
            vec![JsParam {
                name: iterator.to_string(),
                ty: Some(self.compile_type(self_ty)),
                optional: false,
            }],
            body(self.js.ident(iterator)),
        )
    }

    /// `{ next, sizeHint, Item_drop }`: an `Iterator` record, with the iterator's own hint
    /// where it has one and the glue of its items where they have some.
    fn iterator_record_value(
        &self,
        next: JsExpression<'a>,
        size_hint: Option<JsExpression<'a>>,
        item: Option<&Type>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut members = vec![(IteratorRecordMethod::Next.as_str().to_string(), next)];
        if let Some(size_hint) = size_hint {
            members.push((
                IteratorRecordMethod::SizeHint.as_str().to_string(),
                size_hint,
            ));
        }
        let glue = item.and_then(|item| self.drop_function(item, span));
        let member =
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item));
        if let (Some(glue), Some(member)) = (glue, member) {
            members.push((member, glue));
        }
        self.js.object(members)
    }
}
