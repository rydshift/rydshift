//! Slice methods, which arrays and vectors share.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;
use super::super::types::boxed_mutable_reference;
use super::vec::element_of;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn slice_call(
        &self,
        function: SliceFunction,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values: Vec<JsExpression<'a>> = values.collect();
        let element = arguments
            .first()
            .and_then(|receiver| element_of(&receiver.ty));
        let borrowing = impls.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::Borrow))
        });
        let borrowed = borrowing.and_then(|proof| proof.trait_ref.arguments.first());
        // A slice of text is concatenated and joined into text.
        if matches!(function, SliceFunction::Concat | SliceFunction::Join)
            && (borrowed == Some(&Type::Str)
                || matches!(
                    element.map(Type::peel_references),
                    Some(Type::Str | Type::Std(StdType::String, _))
                ))
        {
            let method = if borrowing.is_some() {
                if function == SliceFunction::Concat {
                    VecMethod::ConcatBorrowed
                } else {
                    VecMethod::JoinBorrowed
                }
            } else if function == SliceFunction::Concat {
                VecMethod::Concat
            } else {
                VecMethod::Join
            };
            if let Some(record) = borrowing.and_then(|proof| self.trait_record(proof, span)) {
                values.push(record);
            }
            return self.js.call(
                self.runtime_member(self.string_namespace(), method.as_str()),
                values,
            );
        }
        if matches!(
            function,
            SliceFunction::Sort
                | SliceFunction::SortByKey
                | SliceFunction::SortUnstable
                | SliceFunction::SortUnstableByKey
                | SliceFunction::SortByCachedKey
                | SliceFunction::SelectNthUnstable
                | SliceFunction::SelectNthUnstableByKey
                | SliceFunction::IsSorted
                | SliceFunction::IsSortedByKey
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
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Clone))
            .and_then(|bound| self.trait_record(bound, span))
        {
            let borrowed_parts =
                matches!(borrowed, Some(Type::Slice(_))) && element.and_then(element_of).is_none();
            if borrowed_parts
                && let Some(record) = borrowing.and_then(|proof| self.trait_record(proof, span))
            {
                values.push(record);
            }
            values.push(record);
        }
        // A sort is handed the layout of what it sorts, which decides how it compares.
        let sorted = sorted_layouts(function);
        if sorted > 0 {
            let handed = self.site_layouts(layouts, span);
            if handed.len() != sorted {
                return self.rejected(span, "rydshift: a sort without the layout it sorts by");
            }
            values.extend(handed);
        }
        // A concatenation drops what it built when a clone panics.
        if matches!(function, SliceFunction::Concat | SliceFunction::Join) {
            values.extend(
                element
                    .and_then(element_of)
                    .and_then(|part| self.drop_function(part)),
            );
        }
        // The keys a method makes of the elements are dropped with the glue it is handed.
        if matches!(
            function,
            SliceFunction::SortByKey
                | SliceFunction::SortUnstableByKey
                | SliceFunction::SortByCachedKey
                | SliceFunction::SelectNthUnstableByKey
                | SliceFunction::IsSortedByKey
        ) {
            values.extend(self.key_glue(impls, StdTrait::PartialOrd));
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
            SliceFunction::SortByCachedKey => VecMethod::SortByCachedKey,
            SliceFunction::SelectNthUnstable if boxed => VecMethod::SelectNthUnstable,
            SliceFunction::SelectNthUnstable => VecMethod::SelectNthUnstableObjects,
            SliceFunction::SelectNthUnstableBy if boxed => VecMethod::SelectNthUnstableBy,
            SliceFunction::SelectNthUnstableBy => VecMethod::SelectNthUnstableByObjects,
            SliceFunction::SelectNthUnstableByKey if boxed => VecMethod::SelectNthUnstableByKey,
            SliceFunction::SelectNthUnstableByKey => VecMethod::SelectNthUnstableByKeyObjects,
            SliceFunction::IsSorted => VecMethod::IsSorted,
            SliceFunction::IsSortedBy => VecMethod::IsSortedBy,
            SliceFunction::IsSortedByKey => VecMethod::IsSortedByKey,
            SliceFunction::BinarySearchBy => VecMethod::BinarySearchBy,
            SliceFunction::PartitionPoint => VecMethod::PartitionPoint,
            SliceFunction::BinarySearchByKey => VecMethod::BinarySearchByKey,
            SliceFunction::RotateLeft => VecMethod::RotateLeft,
            SliceFunction::BinarySearch => VecMethod::BinarySearch,
            SliceFunction::Contains => VecMethod::Contains,
            SliceFunction::StartsWith => VecMethod::StartsWith,
            SliceFunction::EndsWith => VecMethod::EndsWith,
            SliceFunction::Windows => VecMethod::Windows,
            SliceFunction::Chunks => VecMethod::Chunks,
            SliceFunction::Concat
                if matches!(borrowed, Some(Type::Slice(_)))
                    && element.and_then(element_of).is_none() =>
            {
                VecMethod::ConcatBorrowed
            }
            SliceFunction::Join
                if matches!(borrowed, Some(Type::Slice(_)))
                    && element.and_then(element_of).is_none() =>
            {
                VecMethod::JoinBorrowed
            }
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
        let made = self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            values,
        );
        // A vector concatenated, joined or repeated has room for exactly what it holds.
        if matches!(
            function,
            SliceFunction::Concat | SliceFunction::Join | SliceFunction::Repeat
        ) {
            self.made_vec(made, layouts, span)
        } else {
            made
        }
    }
}

/// How many layouts `function` reads: a sort compares as the layout of what it sorts decides.
fn sorted_layouts(function: SliceFunction) -> usize {
    match function {
        SliceFunction::Sort
        | SliceFunction::SortBy
        | SliceFunction::SortByKey
        | SliceFunction::SortUnstable
        | SliceFunction::SortUnstableBy
        | SliceFunction::SortUnstableByKey
        | SliceFunction::SelectNthUnstable
        | SliceFunction::SelectNthUnstableBy
        | SliceFunction::SelectNthUnstableByKey => 1,
        // The pairs of a key and a `u32` position, and of a key and a `usize` one.
        SliceFunction::SortByCachedKey => 2,
        SliceFunction::Len
        | SliceFunction::SplitAtMut
        | SliceFunction::SplitAt
        | SliceFunction::IterMut
        | SliceFunction::BinarySearchBy
        | SliceFunction::PartitionPoint
        | SliceFunction::RotateLeft
        | SliceFunction::BinarySearch
        | SliceFunction::Contains
        | SliceFunction::Windows
        | SliceFunction::Chunks
        | SliceFunction::Concat
        | SliceFunction::Join
        | SliceFunction::Reverse
        | SliceFunction::Swap
        | SliceFunction::Last
        | SliceFunction::FirstMut
        | SliceFunction::LastMut
        | SliceFunction::Get
        | SliceFunction::GetMut
        | SliceFunction::Fill
        | SliceFunction::Repeat
        | SliceFunction::CloneFromSlice
        | SliceFunction::StartsWith
        | SliceFunction::EndsWith
        | SliceFunction::BinarySearchByKey
        | SliceFunction::SplitFirstMut
        | SliceFunction::SplitLastMut
        | SliceFunction::IsSorted
        | SliceFunction::IsSortedBy
        | SliceFunction::IsSortedByKey => 0,
    }
}
