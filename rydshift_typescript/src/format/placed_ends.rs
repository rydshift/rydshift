//! `split_first` and `split_last` of a shared slice whose elements' addresses the crate reads: the
//! element is the `Ref` of where it lies in the row the driver lays out at the call, and the rest a
//! view of the slice, which lies where its elements do, as `split_at`'s halves are. So is what
//! `as_slice` gives of an iterator over one.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// The call of `function` of `operands` where it splits an end off the shared slice
    /// `arguments` begin with, or views what an iterator over one has left, and the crate reads
    /// where that slice or its elements lie: `None` for any other call.
    pub(super) fn placed_end(
        &self,
        function: LibraryFunction,
        arguments: &[&Expression],
        operands: &mut Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // What an iterator of the places of a slice's elements has left is a view of the slice.
        if function == LibraryFunction::SliceIterAsSlice {
            let Type::Std(StdType::SliceIter, items) = arguments.first()?.ty.peel_references()
            else {
                return None;
            };
            let item = Type::Reference {
                mutable: false,
                pointee: Ty::new(items.first()?.clone()),
            };
            return self.addressed_reference(&item).then(|| {
                self.js.call(
                    self.runtime_member(RuntimeValue::Vec, "iterPlacesAsSlice"),
                    std::mem::take(operands),
                )
            });
        }
        let (viewed, placed) = if function == LibraryFunction::SliceSplitFirst {
            ("splitFirstPlaced", "splitFirstMut")
        } else if function == LibraryFunction::SliceSplitLast {
            ("splitLastPlaced", "splitLastMut")
        } else {
            return None;
        };
        let receiver = arguments.first()?;
        let Type::Reference {
            mutable: false,
            pointee,
        } = &receiver.ty
        else {
            return None;
        };
        let Type::Slice(element) = pointee.as_ref() else {
            return None;
        };
        let mut member = None;
        if self.places_item(element)
            && let Some(first) = operands.first_mut()
        {
            let held = std::mem::replace(first, self.js.null());
            *first = match self.laid_out_row(held, receiver, element, span) {
                Ok(laid_out) => {
                    member = Some(placed);
                    laid_out
                }
                Err(held) => held,
            };
        }
        let member = member.or_else(|| self.addressed.own().holds(pointee).then_some(viewed))?;
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Vec, member),
            std::mem::take(operands),
        ))
    }
}
