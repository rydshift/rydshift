//! What an option, a result, a guard of a `RefCell` or a map's entry lends where the crate reads
//! the addresses of references to it: each lies in what holds it, at the offset the driver hands
//! at the call that lends it (`rydshift_ir::body::ElementLayout`).

use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::{Call, CallItem, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{
    Keeping, PlaceRoot, box_local, dereferenced_guard, dereferenced_holder, entered_map,
    forced_lazy, guard_local, place_root,
};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::references::without_copy;
use super::placed::collections::collection_row;
use super::signatures::Slot;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::{Addressing, mutable_reference_is_object};

/// The placed borrow of a `RefCell` `item` is, and whether it panics where the cell is borrowed.
fn placed_borrow(item: StdItem) -> Option<(&'static str, bool)> {
    const BORROWS: [(StdItem, (&str, bool)); 4] = [
        (
            StdItem::Cell(CellFunction::RefCellBorrow),
            ("borrowPlaced", true),
        ),
        (
            StdItem::Cell(CellFunction::RefCellBorrowMut),
            ("borrowMutPlaced", true),
        ),
        (
            StdItem::Library(LibraryFunction::RefCellTryBorrow),
            ("tryBorrowPlaced", false),
        ),
        (
            StdItem::Library(LibraryFunction::RefCellTryBorrowMut),
            ("tryBorrowMutPlaced", false),
        ),
    ];
    BORROWS
        .into_iter()
        .find_map(|(borrow, placed)| (borrow == item).then_some(placed))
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
        let Some(ElementLayout::Payloads { first, .. }) = self.layout_at(span) else {
            self.unplaced(held, span);
            return None;
        };
        let values = self.own_caller(|lowering| lowering.operands(arguments.iter(), out));
        Some(
            values
                .and_then(|values| values.into_iter().next())
                .map(|cell| {
                    let borrowed = cell.member(member).call(vec![first]);
                    if panics { borrowed.tried() } else { borrowed }
                }),
        )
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
        let layout = self.layout_at(span);
        let laid_out = layout.is_some();
        let Some(ElementLayout::Payloads { first, second, .. }) =
            layout.filter(|_| self.module.addressed_pointee(holder))
        else {
            for part in held {
                if laid_out {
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
                (true, _) => ("asMutOkObjectPlaced", vec![second]),
                (false, true) => ("asMutErrObjectPlaced", vec![first]),
                (false, false) => ("asMutPlaced", vec![first, second]),
            }
        } else {
            ("asMutPlaced", vec![first])
        };
        Some(place.map(|place| place.member(member).call(offsets)))
    }

    /// `lock`, which a call at `span` gives a guard of where the driver lays it out there, whose
    /// guards lend the value where it lies where the crate reads the addresses of references to it.
    pub(crate) fn laid_out_lock(
        &self,
        lock: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> SwiftExpression {
        let Type::Std(StdType::Mutex | StdType::RwLock, held) = ty.peel_references() else {
            return lock;
        };
        let Some(ElementLayout::Payloads { first, .. }) = self.layout_at(span) else {
            return lock;
        };
        if held.first().is_some_and(|held| self.held_part(held)) {
            lock.member("laidOut").call(vec![first])
        } else {
            lock
        }
    }

    /// The runtime's `Ref::map` of `guard` to the borrow `output`, whose closure takes and gives
    /// references that keep where they lie where the crate reads the addresses of such.
    pub(crate) fn mapped_guard(&self, guard: Option<&Type>, output: &Type) -> &'static str {
        let held = |ty: Option<&Type>| matches!(ty, Some(Type::Std(StdType::Ref, lent)) if lent.first().is_some_and(|lent| self.held_part(lent)));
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
                let guard = if mutable {
                    guard.member("value")
                } else {
                    guard
                };
                guard.member("placed")
            }));
        }
        // What a box or a pin of one gives lies where the box keeps it.
        if dereferenced_holder(expression).is_some()
            && box_local(expression).is_some()
            && let Some(lying) = self.root_address(&PlaceRoot::Referred(expression))
        {
            return Some(self.value(expression, out).map(|value| {
                Runtime::RawPointers.value().member("fixed").call_with(vec![
                    Argument::unlabelled(value),
                    Argument {
                        label: Some("at".to_owned()),
                        value: lying,
                    },
                ])
            }));
        }
        if let Some(lazy) = forced_lazy(call, arguments)
            && let Some(ElementLayout::Payloads { first, .. }) = self.layout_at(expression.span)
        {
            let lazy = self.value(lazy, out)?;
            return Some(Some(lazy.member("forcePlaced").call(vec![first]).tried()));
        }
        let CallItem::Std(StdItem::Collection(CollectionFunction::OccupiedGet(_))) = call.item
        else {
            return None;
        };
        let entry = arguments.first()?;
        self.layout_at(expression.span)?;
        let lent = self.value(entry, out)?;
        Some(Some(
            self.laid_out_entry(lent, entry, expression.span)
                .member("getMut")
                .call(Vec::new()),
        ))
    }

    /// The borrow `borrow` of `place`, a part of what a guard no local holds lends or of what an
    /// index of a collection gives, as the `MutRef` of where it lies: the guard is asked, or the
    /// collection indexed, once, for the value and for where that lies. `None` for any other
    /// place, and where what holds the part is not addressed yet.
    pub(crate) fn placed_guarded_part(
        &mut self,
        borrow: &'ir Expression,
        place: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let (root, true) = place_root(place)? else {
            return None;
        };
        let inner = match root {
            PlaceRoot::Referred(inner) => inner,
            PlaceRoot::Element(element) => {
                let offset = self.within_offset(self.place_within(borrow.span)?)?;
                let placed = match self.placed_element(element, out)? {
                    Some(placed) => placed,
                    None => return Some(None),
                };
                let depth = self.standing.len();
                let made = self.indexed_part(borrow, place, (element, placed), offset, out);
                self.standing.truncate(depth);
                return Some(made);
            }
            PlaceRoot::Variable(_) => return None,
        };
        let call = without_copy(inner);
        let ExpressionKind::Call {
            call: derefs,
            arguments,
        } = &call.kind
        else {
            return None;
        };
        let Type::Reference { pointee, .. } = &inner.ty else {
            return None;
        };
        let Some(guard) = dereferenced_guard(derefs, arguments) else {
            if !self.module.addressed_pointee(pointee) {
                return None;
            }
            let offset = self.within_offset(self.place_within(borrow.span)?)?;
            let element = match self.placed_indexed_call(call, out)? {
                Some(element) => element,
                None => return Some(None),
            };
            let depth = self.standing.len();
            let made = self.indexed_part(borrow, place, (inner, element), offset, out);
            self.standing.truncate(depth);
            return Some(made);
        };
        if guard_local(inner).is_some() || !self.module.addressed_pointee(pointee) {
            return None;
        }
        let offset = self.within_offset(self.place_within(borrow.span)?)?;
        let depth = self.standing.len();
        let made = self.guarded_part(borrow, place, (inner, guard), offset, out);
        self.standing.truncate(depth);
        Some(made)
    }

    /// `borrow` of `place`, `offset` bytes into what `inner`, an index of a collection that gives
    /// `element`, refers to.
    fn indexed_part(
        &mut self,
        borrow: &'ir Expression,
        place: &'ir Expression,
        (inner, element): (&'ir Expression, SwiftExpression),
        offset: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let pointers = || Runtime::RawPointers.value();
        let element = self.spill(element, out);
        let lying = pointers().member("at").call(vec![
            pointers()
                .member("placeAddress")
                .call(vec![element.clone()]),
            offset,
        ]);
        let read = if matches!(inner.ty, Type::Reference { mutable: true, .. }) {
            element.clone()
        } else {
            element.clone().member("value")
        };
        self.stand(inner, element, read);
        self.part_lying(borrow, place, lying, out)
    }

    /// `borrow` of `place`, `offset` bytes into what `inner`, the deref of `guard`, refers to.
    fn guarded_part(
        &mut self,
        borrow: &'ir Expression,
        place: &'ir Expression,
        (inner, guard): (&'ir Expression, &'ir Expression),
        offset: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let pointers = || Runtime::RawPointers.value();
        let mutable = |ty: &Type| matches!(ty, Type::Reference { mutable: true, .. });
        let held = self.value(guard, out)?;
        let held = self.spill(held, out);
        self.stand(guard, held.clone(), held.clone());
        let lender = if mutable(&guard.ty) {
            held.member("value")
        } else {
            held
        };
        let lying = pointers().member("at").call(vec![
            pointers()
                .member("placeAddress")
                .call_labelled("ofGuard", lender),
            offset,
        ]);
        // The deref is of the guard that was read, and stands for itself in the part.
        let lent = self.value(inner, out)?;
        let lent = self.spill(lent, out);
        self.stand(inner, lent.clone(), lent);
        self.part_lying(borrow, place, lying, out)
    }

    /// `borrow` of `place`, which lies at `lying`, what holds it standing for itself.
    fn part_lying(
        &mut self,
        borrow: &'ir Expression,
        place: &'ir Expression,
        lying: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if matches!(borrow.ty, Type::Reference { mutable: true, .. }) {
            let made = self.mutable_borrow(place, borrow.span, out)?;
            return Some(made.member("placed").call_labelled("at", lying));
        }
        let value = self.value(place, out)?;
        Some(Runtime::RawPointers.value().member("fixed").call_with(vec![
            Argument::unlabelled(value),
            Argument {
                label: Some("at".to_owned()),
                value: lying,
            },
        ]))
    }

    /// Where `value`, what a reference to `pointee` refers to, lies where it is an object of the
    /// runtime's: in itself. `None` for a value of any other type.
    pub(super) fn object_address(
        &self,
        value: &SwiftExpression,
        pointee: &Type,
    ) -> Option<SwiftExpression> {
        (self.module.pointer_addressing(pointee) == Some(Addressing::Object))
            .then(|| Runtime::PlaceAddress.value().call(vec![value.clone()]))
    }

    /// `made` gives back `Self` of an impl of a reference to a generic `own`, as a reference to
    /// `part`: the impl writes its type as the place it keeps where `part` is read.
    fn selected_self_through(&self, made: &Call, part: &Type) {
        if let Some(Type::Reference {
            mutable: false,
            pointee: own,
        }) = self.module.selected_self(made, Slot::Output)
            && own.mentions_parameters()
            && !self.module.addressed_pointee(own)
        {
            self.module
                .context
                .addresses
                .borrow_mut()
                .through(own.as_ref().clone(), part.clone());
        }
    }

    /// `call`, a call of a function of the crate's that gives a reference to one of its type
    /// parameters, gives a reference to `part`: where that lies, once the function keeps it.
    pub(super) fn given_through(&self, call: &Expression, part: &Type) {
        // Nothing here yet: `selected_self_through` below.
        if let ExpressionKind::Call { call: made, .. } = &call.kind
            && let CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } = &made.item
        {
            if let Some((trait_item, declared)) = self.module.context.index.declared_method(*method)
            {
                self.module
                    .refuse_apart(trait_item, &declared.output, &call.ty, call.span);
            }
            self.selected_self_through(made, part);
            return;
        }
        if let ExpressionKind::Call { call: made, .. } = &call.kind {
            self.selected_self_through(made, part);
        }
        if let ExpressionKind::Call { call, .. } = &call.kind
            && let CallItem::Function(symbol) = &call.item
            && let Some((_, callee)) = self.module.context.index.function(*symbol)
            && let Type::Reference {
                mutable: false,
                pointee: declared,
            } = &callee.output
            && matches!(**declared, Type::Parameter(_))
            && !self.module.addressed_pointee(declared)
        {
            self.module
                .context
                .addresses
                .borrow_mut()
                .through(declared.as_ref().clone(), part.clone());
        }
    }

    /// `lent`, the runtime's entry of a map that `entry` is, which lends its value where it lies
    /// in the map where the crate reads the addresses of references to one.
    pub(crate) fn laid_out_entry(
        &self,
        lent: SwiftExpression,
        entry: &Expression,
        span: SpanId,
    ) -> SwiftExpression {
        let Some((kind, parts)) = entered_map(&entry.ty) else {
            return lent;
        };
        let Some(value) = parts.get(1).filter(|value| self.held_part(value)) else {
            return lent;
        };
        let row = self
            .layout_at(span)
            .and_then(|layout| collection_row(kind, layout));
        let Some(row) = row else {
            self.unplaced(value, span);
            return lent;
        };
        lent.member("laidOut").call(vec![row])
    }
}
