//! Slice methods, which arrays and vectors share.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;
use super::super::types::boxed_mutable_reference;
use super::vec::element_of;
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::std_item::StdType;
use crate::ir::std_item::slice::SliceFunction;
use crate::ir::symbol::SpanId;
use crate::ir::types::{IntType, Type};

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn slice_call(
        &self,
        function: SliceFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values: Vec<JsExpression<'a>> = values.collect();
        let element = arguments
            .first()
            .and_then(|receiver| element_of(&receiver.ty));
        // A slice of text is concatenated and joined into text.
        if matches!(function, SliceFunction::Concat | SliceFunction::Join)
            && matches!(
                element.map(Type::peel_references),
                Some(Type::Str | Type::Std(StdType::String, _))
            )
        {
            let method = if function == SliceFunction::Concat {
                VecMethod::Concat
            } else {
                VecMethod::Join
            };
            return self.js.call(
                self.runtime_member(RuntimeValue::Str, method.as_str()),
                values,
            );
        }
        if matches!(
            function,
            SliceFunction::Sort
                | SliceFunction::SortByKey
                | SliceFunction::SortUnstable
                | SliceFunction::SortUnstableByKey
                | SliceFunction::BinarySearch
                | SliceFunction::BinarySearchByKey
                | SliceFunction::Contains
                | SliceFunction::StartsWith
                | SliceFunction::EndsWith
                | SliceFunction::Concat
                | SliceFunction::Join
                | SliceFunction::Fill
                | SliceFunction::Repeat
                | SliceFunction::CloneFromSlice
        ) && let Some(record) = impls
            .first()
            .and_then(|bound| self.trait_record(bound, span))
        {
            values.push(record);
        }
        // A mutable borrow of an element that is an object is the object itself; any other
        // is a reference to its place in the slice.
        let boxed = element.is_some_and(|held| boxed_mutable_reference(held, self.index));
        // `get` takes a position or a range of them.
        let by_range = !matches!(
            arguments.get(1).map(|index| index.ty.peel_references()),
            Some(Type::Int(IntType::Usize))
        );
        let method = match function {
            SliceFunction::Len => VecMethod::Len,
            SliceFunction::SplitAtMut => VecMethod::SplitAtMut,
            SliceFunction::SplitAt => VecMethod::SplitAt,
            SliceFunction::IterMut if boxed => VecMethod::IterMut,
            SliceFunction::IterMut => VecMethod::IterMutObjects,
            SliceFunction::Sort => VecMethod::Sort,
            SliceFunction::SortBy => VecMethod::SortBy,
            SliceFunction::SortByKey => VecMethod::SortByKey,
            SliceFunction::SortUnstable => VecMethod::SortUnstable,
            SliceFunction::SortUnstableBy => VecMethod::SortUnstableBy,
            SliceFunction::SortUnstableByKey => VecMethod::SortUnstableByKey,
            SliceFunction::BinarySearchBy => VecMethod::BinarySearchBy,
            SliceFunction::BinarySearchByKey => VecMethod::BinarySearchByKey,
            SliceFunction::RotateLeft => VecMethod::RotateLeft,
            SliceFunction::BinarySearch => VecMethod::BinarySearch,
            SliceFunction::Contains => VecMethod::Contains,
            SliceFunction::StartsWith => VecMethod::StartsWith,
            SliceFunction::EndsWith => VecMethod::EndsWith,
            SliceFunction::Windows => VecMethod::Windows,
            SliceFunction::Chunks => VecMethod::Chunks,
            SliceFunction::Concat => VecMethod::Concat,
            SliceFunction::Join => VecMethod::Join,
            SliceFunction::Reverse => VecMethod::Reverse,
            SliceFunction::Swap => VecMethod::Swap,
            SliceFunction::Fill => VecMethod::Fill,
            SliceFunction::Repeat => VecMethod::Repeat,
            SliceFunction::CloneFromSlice => VecMethod::CloneFromSlice,
            SliceFunction::Last => VecMethod::Last,
            SliceFunction::FirstMut if boxed => VecMethod::FirstMut,
            SliceFunction::FirstMut => VecMethod::First,
            SliceFunction::LastMut if boxed => VecMethod::LastMut,
            SliceFunction::LastMut => VecMethod::Last,
            SliceFunction::SplitFirstMut if boxed => VecMethod::SplitFirstMut,
            SliceFunction::SplitFirstMut => VecMethod::SplitFirstMutObjects,
            SliceFunction::SplitLastMut if boxed => VecMethod::SplitLastMut,
            SliceFunction::SplitLastMut => VecMethod::SplitLastMutObjects,
            SliceFunction::Get if by_range => VecMethod::GetRange,
            SliceFunction::Get => VecMethod::Get,
            SliceFunction::GetMut if by_range => VecMethod::GetMutRange,
            SliceFunction::GetMut if boxed => VecMethod::GetMut,
            SliceFunction::GetMut => VecMethod::Get,
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            values,
        )
    }
}
