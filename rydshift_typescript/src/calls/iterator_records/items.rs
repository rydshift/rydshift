//! The items of an iterator generic code may have made mutable references of, as code that names
//! the type they refer to holds them.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::iterator::IteratorMethod;
use super::super::super::runtime::types::RuntimeType;
use super::super::instantiate::instantiate_type;

impl<'a> TsCodegen<'_, 'a> {
    /// `record`, which steps what `proof` proves an iterator or one iterated, its items held as
    /// this code holds them.
    pub(in crate::calls) fn proved_items(
        &self,
        record: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        let ProofSource::Local(symbol) = proof.source else {
            return record;
        };
        let Some(implementation) = self.index.implementation_of(symbol) else {
            return record;
        };
        let Some(item) = implementation
            .associated_types
            .iter()
            .find(|value| value.id == AssociatedTypeId::Std(StdAssociatedType::Item))
        else {
            return record;
        };
        let actual = instantiate_type(&item.ty, &implementation.generics, &proof.type_arguments);
        self.items_as_held(record, Some(&item.ty), &actual, span)
    }

    /// `record`, which steps an iterator whose items are declared `declared`, where they are,
    /// and are of type `item` here.
    pub(crate) fn items_as_held(
        &self,
        record: JsExpression<'a>,
        declared: Option<&Type>,
        item: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let turned = match self.given_mapping(declared, item, span) {
            Some(mapping) => self.js.call(
                self.runtime_member(RuntimeValue::Iter, IteratorMethod::TurnedRecord.as_str()),
                [record, mapping],
            ),
            None => record,
        };
        if !declared.is_some_and(|declared| self.gives_made_reference(declared, item)) {
            return turned;
        }
        // The record's own type says either of what each item is.
        let js = &self.js;
        JsExpression::new_ts_as_expression(
            SPAN,
            JsExpression::new_ts_as_expression(SPAN, turned, js.ty_unknown(), js),
            self.runtime_type_with_arguments(
                RuntimeType::ErasedIteratorRecord,
                vec![
                    self.compile_type(item),
                    self.compile_type(&Type::Int(IntType::Usize)),
                ],
            ),
            js,
        )
    }
}
