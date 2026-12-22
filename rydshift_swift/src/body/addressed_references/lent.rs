//! What an option, a result, a guard of a `RefCell` or a map's entry lends where the crate reads
//! the addresses of references to it: each lies in what holds it, at the offset the driver hands
//! at the call that lends it (`rydshift_ir::body::ElementLayout`).

use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::CallItem;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{Keeping, dereferenced_guard};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::placed::bytes;
use super::placed::collections::collection_row;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// The placed borrow of a `RefCell` `item` is, and whether it panics where the cell is borrowed.
fn placed_borrow(item: StdItem) -> Option<(&'static str, bool)> {
    match item {
        StdItem::Cell(CellFunction::RefCellBorrow) => Some(("borrowPlaced", true)),
        StdItem::Cell(CellFunction::RefCellBorrowMut) => Some(("borrowMutPlaced", true)),
        StdItem::Library(LibraryFunction::RefCellTryBorrow) => Some(("tryBorrowPlaced", false)),
        StdItem::Library(LibraryFunction::RefCellTryBorrowMut) => {
            Some(("tryBorrowMutPlaced", false))
        }
        _ => None,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The call of `item` at `span`, one that lends what an option, a result or a cell holds, as
    /// the runtime's that places it. `None` for any other, and where the crate reads no address
    /// of what it lends.
    pub(super) fn placed_lending(
        &mut self,
        item: StdItem,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        if let StdItem::OptionResult(
            function @ (OptionResultFunction::OptionAsRef
            | OptionResultFunction::OptionAsMut
            | OptionResultFunction::ResultAsMut),
        ) = item
        {
            return self.placed_payloads(function, arguments, span, out);
        }
        let (member, panics) = placed_borrow(item)?;
        let Type::Std(StdType::RefCell, held) = arguments.first()?.ty.peel_references() else {
            return None;
        };
        let held = held.first().filter(|held| self.held_part(held))?;
        let Some(ElementLayout::Payloads { first, .. }) = self.body.element_layout(span) else {
            self.unplaced(held, span);
            return None;
        };
        let values = self.own_caller(|lowering| lowering.operands(arguments.iter(), out));
        Some(values.and_then(|values| values.into_iter().next()).map(|cell| {
            let borrowed = cell.member(member).call(vec![bytes(first)]);
            if panics { borrowed.tried() } else { borrowed }
        }))
    }

    /// `as_ref` or `as_mut` of an option or a result, each payload placed in it. What holds the
    /// payload is addressed for that, where it is not yet.
    fn placed_payloads(
        &mut self,
        function: OptionResultFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let receiver = arguments.first()?;
        let Type::Reference {
            mutable,
            pointee: holder,
        } = &receiver.ty
        else {
            return None;
        };
        let Type::Std(StdType::Option | StdType::Result, parts) = holder.as_ref() else {
            return None;
        };
        let held: Vec<&Type> = parts.iter().filter(|part| self.held_part(part)).collect();
        if held.is_empty() {
            return None;
        }
        let layout = self.body.element_layout(span);
        let Some(ElementLayout::Payloads { first, second, .. }) =
            layout.filter(|_| self.module.addressed_pointee(holder))
        else {
            for part in held {
                if layout.is_some() {
                    self.module
                        .context
                        .addresses
                        .borrow_mut()
                        .through(holder.as_ref().clone(), part.clone());
                }
                self.unplaced(part, span);
            }
            return None;
        };
        let place = if *mutable {
            self.value(receiver, out)
        } else {
            self.addressed(receiver, Keeping::Elsewhere, out)
        };
        let object = |position: usize| parts.get(position).is_some_and(mutable_reference_is_object);
        let (member, offsets) = if function == OptionResultFunction::ResultAsMut {
            match (object(0), object(1)) {
                (true, _) => ("asMutOkObjectPlaced", vec![bytes(second)]),
                (false, true) => ("asMutErrObjectPlaced", vec![bytes(first)]),
                (false, false) => ("asMutPlaced", vec![bytes(first), bytes(second)]),
            }
        } else {
            ("asMutPlaced", vec![bytes(first)])
        };
        Some(place.map(|place| place.member(member).call(offsets)))
    }

    /// The runtime's `Ref::map` of `guard` to the borrow `output`, whose closure takes and gives
    /// references that keep where they lie where the crate reads the addresses of such.
    pub(crate) fn mapped_guard(&self, guard: Option<&Type>, output: &Type) -> &'static str {
        let held = |ty: Option<&Type>| {
            matches!(ty, Some(Type::Std(StdType::Ref, lent)) if lent.first().is_some_and(|lent| self.held_part(lent)))
        };
        match (held(guard), held(Some(output))) {
            (true, true) => "mapPlaced",
            (true, false) => "mapFromPlaced",
            (false, true) => "mapToPlaced",
            (false, false) => "map",
        }
    }

    /// `expression`, the shared reference a guard's deref or an occupied entry's `get` gives, as
    /// the `MutRef` of where what it refers to lies. `None` for any other.
    pub(super) fn placed_lent(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return None;
        };
        if let Some(reference) = dereferenced_guard(call, arguments) {
            let mutable = matches!(reference.ty, Type::Reference { mutable: true, .. });
            return Some(self.value(reference, out).map(|guard| {
                let guard = if mutable { guard.member("value") } else { guard };
                guard.member("placed")
            }));
        }
        let CallItem::Std(StdItem::Collection(CollectionFunction::OccupiedGet(_))) = call.item
        else {
            return None;
        };
        let entry = arguments.first()?;
        self.body.element_layout(expression.span)?;
        let lent = self.value(entry, out)?;
        Some(Some(
            self.laid_out_entry(lent, entry, expression.span)
                .member("getMut")
                .call(Vec::new()),
        ))
    }

    /// `lent`, the runtime's entry of a map that `entry` is, which lends its value where it lies
    /// in the map where the crate reads the addresses of references to one.
    pub(crate) fn laid_out_entry(
        &self,
        lent: SwiftExpression,
        entry: &Expression,
        span: SpanId,
    ) -> SwiftExpression {
        let (kind, parts) = match entry.ty.peel_references() {
            Type::Std(StdType::HashEntry(_), parts) => (CollectionKind::HashMap, parts),
            Type::Std(StdType::BTreeEntry(_), parts) => (CollectionKind::BTreeMap, parts),
            _ => return lent,
        };
        let Some(value) = parts.get(1).filter(|value| self.held_part(value)) else {
            return lent;
        };
        let row = self
            .body
            .element_layout(span)
            .and_then(|layout| collection_row(kind, layout));
        let Some(row) = row else {
            self.unplaced(value, span);
            return lent;
        };
        lent.member("laidOut").call(vec![row])
    }
}
