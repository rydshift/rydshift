//! `split_first` and `split_last` of a shared slice where the crate reads where its elements or the
//! slice lie: the element is the `MutRef` of where it lies in the row the driver lays out at the
//! call, and the rest the window of where it lies in the slice, as the written type of
//! `Option<(&T, &[T])>` holds each.

use rydshift_ir::expression::Expression;
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// Which end a split takes off.
#[derive(Clone, Copy)]
enum End {
    First,
    Last,
}

impl<'ir> Lowering<'ir, '_> {
    /// The call of `item` at `span` where it splits an end off a shared slice the crate reads where
    /// its elements or the slice lie. `None` for any other call.
    pub(super) fn placed_split_end(
        &mut self,
        item: StdItem,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let end = if item == StdItem::Library(LibraryFunction::SliceSplitFirst) {
            End::First
        } else if item == StdItem::Library(LibraryFunction::SliceSplitLast) {
            End::Last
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
        let element_placed = self.held_part(element);
        let slice_placed = self.module.addressed_slice(pointee);
        let member = match (end, element_placed, slice_placed) {
            (End::First | End::Last, false, false) => return None,
            (End::First, true, true) => "splitFirstMut",
            (End::Last, true, true) => "splitLastMut",
            (End::First, true, false) => "splitFirstPlace",
            (End::Last, true, false) => "splitLastPlace",
            (End::First, false, true) => "splitFirstValue",
            (End::Last, false, true) => "splitLastValue",
        };
        let row = if element_placed {
            self.laid_out_row(receiver, element, span, out)
        } else {
            self.addressed(receiver, Keeping::Elsewhere, out)
        };
        Some(row.map(|row| row.member(member).call(Vec::new())))
    }
}
