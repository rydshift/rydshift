//! What an option, a result, a guard of a `RefCell` or a map's entry lends where the crate reads
//! the addresses of references to it: each lies in what holds it, at the offset the driver hands
//! at the call that lends it (`rydshift_ir::body::ElementLayout`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::{CallItem, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{
    PlaceRoot, boxed_pointer, dereferenced_guard, dereferenced_holder, entered_map, forced_lazy,
    part_holder,
};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::{LibraryFunction, locks};
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::collection::CollectionMethod;
use crate::expressions::access::without_copy;

/// How a lent part the crate reads the addresses of references to is held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Held {
    /// By value, which a reference to is the `Ref` of its place.
    Value,
    /// As an object, which lies where the part does.
    Object,
}

/// The box a call that gives a reference to what one holds, `reference`, reaches it through.
fn dereferenced_box(reference: &Expression) -> Option<&Type> {
    boxed_pointer(&dereferenced_holder(reference)?.ty)
}

/// The box `place` is what one holds of, or a pin of one does, dereferenced by the language or by its
/// `Deref`.
fn unboxed(place: &Expression) -> Option<&Type> {
    let ExpressionKind::Deref(pointer) = &without_copy(place).kind else {
        return None;
    };
    boxed_pointer(&dereferenced_holder(pointer).unwrap_or(pointer).ty)
}

impl<'a> TsCodegen<'_, 'a> {
    /// How `part`, lent at `span`, is held where the crate reads the addresses of references to
    /// it. An object no reference places yet is addressed where the crate reads one's address.
    pub(crate) fn lent_part(&self, part: &Type, span: SpanId) -> Option<Held> {
        if self.addressed_pointee(part) {
            return Some(Held::Value);
        }
        let object = matches!(part, Type::Adt(..) | Type::Array { .. } | Type::Tuple(_));
        if !object || self.held_by_value(part) {
            return None;
        }
        if self.addressed.own().holds(part) {
            return Some(Held::Object);
        }
        self.unplaced(part, span);
        None
    }

    /// Lays out the receiver of the call of `item` at `span`, the first of `values`, where the
    /// call lends what a cell or a map's entry holds and the crate reads where that lies.
    pub(crate) fn lay_out_lender(
        &self,
        item: StdItem,
        arguments: &[&Expression],
        values: &mut [JsExpression<'a>],
        span: SpanId,
    ) {
        let (Some(receiver), Some(value)) = (arguments.first(), values.first_mut()) else {
            return;
        };
        if matches!(
            item,
            StdItem::Cell(CellFunction::RefCellBorrow | CellFunction::RefCellBorrowMut)
                | StdItem::Library(
                    LibraryFunction::RefCellTryBorrow | LibraryFunction::RefCellTryBorrowMut,
                )
        ) || matches!(item, StdItem::Library(function) if locks(function))
        {
            let held = std::mem::replace(value, self.js.null());
            *value = self.laid_out_cell(held, receiver, span);
        } else if matches!(
            item,
            StdItem::Collection(
                CollectionFunction::OrInsert(_)
                    | CollectionFunction::OrInsertWith(_)
                    | CollectionFunction::OrInsertWithKey(_)
                    | CollectionFunction::OrDefault(_)
                    | CollectionFunction::AndModify(_)
                    | CollectionFunction::OccupiedGet(_)
                    | CollectionFunction::OccupiedGetMut(_),
            )
        ) {
            let held = std::mem::replace(value, self.js.null());
            *value = self.laid_out_entry(held, receiver, span);
        }
    }

    fn laid_out_cell(
        &self,
        cell: JsExpression<'a>,
        receiver: &Expression,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::Std(StdType::RefCell | StdType::Mutex | StdType::RwLock, held) =
            receiver.ty.peel_references()
        else {
            return cell;
        };
        let Some((held, how)) = held
            .first()
            .and_then(|held| Some((held, self.lent_part(held, span)?)))
        else {
            return cell;
        };
        let Some(ElementLayout::Payloads { size, first, .. }) = self.layout_at(span) else {
            if how == Held::Value {
                self.unplaced(held, span);
            }
            return cell;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::RefCell, "laidOut"),
            [cell, size, first],
        )
    }

    /// `entry`, the runtime's entry of a map that `receiver` is, which lends its value where it
    /// lies in the map where the crate reads the addresses of references to one.
    fn laid_out_entry(
        &self,
        entry: JsExpression<'a>,
        receiver: &Expression,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some((kind, parts)) = entered_map(&receiver.ty) else {
            return entry;
        };
        let Some((value, how)) = parts
            .get(1)
            .and_then(|value| Some((value, self.lent_part(value, span)?)))
        else {
            return entry;
        };
        let laid_out = self
            .layout_at(span)
            .and_then(|layout| self.entry_layout(kind, layout));
        let Some((namespace, layout)) = laid_out else {
            if how == Held::Value {
                self.unplaced(value, span);
            }
            return entry;
        };
        self.js.call(
            self.runtime_member(namespace, "laidOutEntry"),
            std::iter::once(entry)
                .chain(layout)
                .chain([self.js.bool(how == Held::Object)]),
        )
    }

    /// `made`, what `as_ref` or `as_mut` of an option or a result gives at `span`, each payload
    /// placed in what holds it, which is addressed for that where it is not yet.
    pub(crate) fn placed_payloads(
        &self,
        made: JsExpression<'a>,
        function: OptionResultFunction,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        if !matches!(
            function,
            OptionResultFunction::OptionAsRef
                | OptionResultFunction::OptionAsMut
                | OptionResultFunction::ResultAsMut
        ) {
            return made;
        }
        let Some(receiver) = arguments.first() else {
            return made;
        };
        let Type::Reference {
            pointee: holder, ..
        } = &receiver.ty
        else {
            return made;
        };
        let Type::Std(StdType::Option | StdType::Result, parts) = holder.as_ref() else {
            return made;
        };
        let held: Vec<Option<Held>> = parts
            .iter()
            .map(|part| self.lent_part(part, span))
            .collect();
        if held.iter().all(Option::is_none) {
            return made;
        }
        let layout = self.layout_at(span);
        let laid_out = layout.is_some();
        let (Some(ElementLayout::Payloads { first, second, .. }), Some(lying)) =
            (layout, self.referent_address(receiver))
        else {
            for part in parts
                .iter()
                .zip(&held)
                .filter_map(|(part, how)| how.map(|_| part))
            {
                if laid_out {
                    self.addresses
                        .borrow_mut()
                        .through(holder.as_ref().clone(), part.clone());
                }
                self.unplaced(part, span);
            }
            return made;
        };
        let placing = |position: usize| {
            let generic = matches!(
                parts.get(position),
                Some(Type::Parameter(_) | Type::Projection { .. })
            );
            let member = match held.get(position).copied().flatten() {
                Some(Held::Value) if generic => "placedGenericPart",
                Some(Held::Value) if function == OptionResultFunction::OptionAsRef => "placedValue",
                Some(Held::Value) => "placed",
                Some(Held::Object) => "placedPart",
                None => "unplacedPart",
            };
            self.runtime_member(RuntimeValue::Ptr, member)
        };
        if function == OptionResultFunction::ResultAsMut {
            return self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "resultPlaced"),
                [made, lying, first, placing(0), second, placing(1)],
            );
        }
        let payload = self
            .js
            .call(self.runtime_member(RuntimeValue::Ptr, "at"), [lying, first]);
        // An option written `None` tells TypeScript nothing of what it holds.
        let Some(part) = parts.first() else {
            return made;
        };
        let lent = match held.first().copied().flatten() {
            Some(Held::Value) => self.addressed_type(part),
            Some(Held::Object) | None => self.compile_type(part),
        };
        // `as_mut` gives a value held by value as the `Ref` of its place already.
        let read = if function == OptionResultFunction::OptionAsRef || !self.held_by_value(part) {
            self.compile_type(part)
        } else {
            self.addressed_type(part)
        };
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Ptr, "optionPlaced"),
            vec![read, lent],
            vec![made, payload, placing(0)],
        )
    }

    /// `Ref::map`, of the guard and the closure `operands` hold, to the borrow `output`, whose
    /// closure takes and gives references that keep where they lie. The operands back where the
    /// crate reads the addresses of neither what the guard lends nor the part.
    pub(crate) fn mapped_guard(
        &self,
        operands: Vec<JsExpression<'a>>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> Result<JsExpression<'a>, Vec<JsExpression<'a>>> {
        let (Some(Type::Std(StdType::Ref, lent)), Type::Std(StdType::Ref, part)) =
            (arguments.first().map(|guard| &guard.ty), output)
        else {
            return Err(operands);
        };
        let (Some(lent), Some(part)) = (lent.first(), part.first()) else {
            return Err(operands);
        };
        let (from, to) = (
            self.addressed_pointee(lent),
            self.lent_part(part, span).is_some(),
        );
        // A part lies in what the guard lends, which is addressed for that.
        if to && !from && self.held_by_value(lent) {
            self.addresses
                .borrow_mut()
                .through(lent.clone(), part.clone());
        }
        let call = |member: &str, handed: Vec<JsExpression<'a>>| {
            self.js
                .call(self.runtime_member(RuntimeValue::Ptr, member), handed)
        };
        if self.addressed_pointee(part) {
            let member = if from {
                "mapGuardToRef"
            } else {
                "mapGuardObjectToRef"
            };
            Ok(call(member, operands))
        } else if from {
            Ok(call("mapGuardFromRef", operands))
        } else {
            Err(operands)
        }
    }

    /// `guard`, a guard of a `RefCell` or a lock that `reference` refers to, read or lent where what it
    /// guards lies: the `Ref` of its place, or the object. `None` where the crate reads no
    /// address of what it guards.
    pub(crate) fn guarded_place(
        &self,
        guard: JsExpression<'a>,
        reference: &Expression,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let Type::Std(
            StdType::Ref
            | StdType::RefMut
            | StdType::MutexGuard
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard
            | StdType::PeekMut
            | StdType::Rc,
            held,
        ) = reference.ty.peel_references()
        else {
            return Err(guard);
        };
        let counted = matches!(reference.ty.peel_references(), Type::Std(StdType::Rc, _));
        let member = match held
            .first()
            .and_then(|held| self.lent_part(held, reference.span))
        {
            Some(Held::Value) if counted => "countedLent",
            Some(Held::Object) if counted => "countedObject",
            Some(Held::Value) => "guarded",
            Some(Held::Object) => "guardedObject",
            None => return Err(guard),
        };
        Ok(self
            .js
            .call(self.runtime_member(RuntimeValue::Ptr, member), [guard]))
    }

    /// `expression`, the shared reference to a value held by value that a guard's deref or an
    /// occupied entry's `get` gives, as the `Ref` of where that lies. `None` for any other.
    pub(crate) fn placed_lent(&self, expression: &Expression) -> Option<JsExpression<'a>> {
        let ExpressionKind::Call { call, arguments } = &expression.kind else {
            return None;
        };
        if let Some(reference) = dereferenced_guard(call, arguments) {
            return self
                .guarded_place(self.compile_expr(reference), reference)
                .ok();
        }
        if let Some(boxed) = dereferenced_box(expression)
            && let Type::Reference { pointee, .. } = &expression.ty
        {
            let Some(lying) = self.named_root(&PlaceRoot::Referred(expression), None) else {
                self.reached_box(boxed, pointee);
                return None;
            };
            let value = self.compile_expr(expression);
            let fixed = self
                .js
                .call(self.runtime_member(RuntimeValue::Ptr, "fixed"), [value]);
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "placed"),
                [fixed, lying],
            ));
        }
        if let Some(lazy) = forced_lazy(call, arguments)
            && let Some(ElementLayout::Payloads { first, .. }) = self.layout_at(expression.span)
            && let Type::Reference { pointee, .. } = &expression.ty
        {
            let member = match self.lent_part(pointee, expression.span)? {
                Held::Value => "lazyLent",
                Held::Object => "lazyObject",
            };
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Ptr, member),
                [self.compile_expr(lazy), first],
            ));
        }
        let CallItem::Std(StdItem::Collection(CollectionFunction::OccupiedGet(kind))) = call.item
        else {
            return None;
        };
        let entry = arguments.first()?;
        let laid_out = self.laid_out_entry(self.compile_expr(entry), entry, expression.span);
        Some(self.js.call(
            self.runtime_member(
                super::collections::collection_namespace(kind),
                CollectionMethod::OccupiedGetMut.as_str(),
            ),
            [laid_out],
        ))
    }

    /// What stands for `expression`, where it was compiled already.
    pub(crate) fn standing_for(&self, expression: &Expression) -> Option<JsExpression<'a>> {
        let at = std::ptr::from_ref(expression).addr();
        self.standing
            .borrow()
            .iter()
            .find(|(compiled, _)| *compiled == at)
            .map(|(_, name)| self.js.ident(name))
    }

    /// A borrow of `place`, a part of what a reference refers to that cannot be named where
    /// it lies, is made: the part lies where the referent does once its reference keeps it.
    pub(crate) fn reached_through(&self, place: &Expression, part: &Type) {
        if let Some(boxed) = unboxed(place) {
            self.reached_box(boxed, part);
        }
        if let Some(holder) = part_holder(place)
            && !self.addressed.own().holds(holder)
        {
            self.addresses
                .borrow_mut()
                .through(holder.clone(), part.clone());
        }
    }

    /// `part`, which `boxed` holds, is borrowed: it lies in the box, once that is a cell. A box of
    /// a type parameter needs one only where the parameter may stand for a value held by value:
    /// an object lies in itself.
    pub(crate) fn reached_box(&self, boxed: &Type, part: &Type) {
        let Type::Std(_, held) = boxed else {
            return;
        };
        let by_value = |held: &Type| match held {
            Type::Parameter(_) | Type::Projection { .. } => {
                match self.addresses.borrow().instances_of(held) {
                    Some(instances) => instances
                        .iter()
                        .any(|instance| self.held_by_value(instance)),
                    None => true,
                }
            }
            _ => self.held_by_value(held),
        };
        if held.first().is_some_and(by_value) && !self.addressed.own().holds(boxed) {
            self.addresses
                .borrow_mut()
                .through(boxed.clone(), part.clone());
        }
    }

    /// `call`, a call of a function of the crate's that gives a reference to one of its type
    /// parameters, gives a reference to `part`: where that lies, once the function keeps it.
    pub(crate) fn given_through(&self, call: &Expression, part: &Type) {
        if let ExpressionKind::Call { call: made, .. } = &call.kind
            && let CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } = &made.item
        {
            self.refuse_unkept_output(*method, &call.ty, call.span);
            return;
        }
        if let ExpressionKind::Call { call, .. } = &call.kind
            && let CallItem::Function(symbol) = &call.item
            && let Some(callee) = self.index.function(*symbol)
            && let Type::Reference {
                mutable: false,
                pointee: declared,
            } = &callee.function.output
            && matches!(**declared, Type::Parameter(_))
            && !self.addressed.own().holds(declared)
        {
            self.addresses
                .borrow_mut()
                .through(declared.as_ref().clone(), part.clone());
        }
    }
}
