//! What an option, a result, a guard of a `RefCell` or a map's entry lends where the crate reads
//! the addresses of references to it: each lies in what holds it, at the offset the driver hands
//! at the call that lends it (`rydshift_ir::body::ElementLayout`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::CallItem;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{PlaceRoot, dereferenced_guard, entered_map, guard_local, place_root};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::{LibraryFunction, locks};
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::access::without_copy;
use super::super::runtime::RuntimeValue;
use super::super::runtime::collection::CollectionMethod;

/// How a lent part the crate reads the addresses of references to is held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Held {
    /// By value, which a reference to is the `Ref` of its place.
    Value,
    /// As an object, which lies where the part does.
    Object,
}

impl<'a> TsCodegen<'_, 'a> {
    /// How `part`, lent at `span`, is held where the crate reads the addresses of references to
    /// it. An object no reference places yet is addressed where the crate reads one's address.
    pub(crate) fn lent_part(&self, part: &Type, span: SpanId) -> Option<Held> {
        if self.addressed_pointee(part) {
            return Some(Held::Value);
        }
        if !matches!(part, Type::Adt(..)) || self.held_by_value(part) {
            return None;
        }
        if self.addressed.own().holds(part) {
            return Some(Held::Object);
        }
        self.unplaced(part, span);
        None
    }

    fn layout_at(&self, span: SpanId) -> Option<ElementLayout> {
        self.body.get()?.element_layout(span)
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
            [
                cell,
                self.js.bigint(&size.to_string()),
                self.js.bigint(&first.to_string()),
            ],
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
        let (Some(ElementLayout::Payloads { first, second, .. }), Some(lying)) =
            (layout, self.referent_address(receiver))
        else {
            for part in parts
                .iter()
                .zip(&held)
                .filter_map(|(part, how)| how.map(|_| part))
            {
                if layout.is_some() {
                    self.addresses
                        .borrow_mut()
                        .through(holder.as_ref().clone(), part.clone());
                }
                self.unplaced(part, span);
            }
            return made;
        };
        let placing = |position: usize| {
            let member = match held.get(position).copied().flatten() {
                Some(Held::Value) if function == OptionResultFunction::OptionAsRef => "placedValue",
                Some(Held::Value) => "placed",
                Some(Held::Object) => "placedPart",
                None => "unplacedPart",
            };
            self.runtime_member(RuntimeValue::Ptr, member)
        };
        let bigint = |offset: u64| self.js.bigint(&offset.to_string());
        if function == OptionResultFunction::ResultAsMut {
            return self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "resultPlaced"),
                [
                    made,
                    lying,
                    bigint(first),
                    placing(0),
                    bigint(second),
                    placing(1),
                ],
            );
        }
        let payload = self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "at"),
            [lying, bigint(first)],
        );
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
            | StdType::PeekMut,
            held,
        ) = reference.ty.peel_references()
        else {
            return Err(guard);
        };
        let member = match held
            .first()
            .and_then(|held| self.lent_part(held, reference.span))
        {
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

    /// The borrow `borrow` of `place`, a part of what a guard no local holds lends, placed where it
    /// lies: the `Ref` of a value held by value, or an object. The guard is asked once, for the
    /// value and for where that lies. `None` for any other place, and where what the guard lends
    /// is not addressed yet.
    pub(crate) fn placed_guarded_part(
        &self,
        borrow: &Expression,
        place: &Expression,
    ) -> Option<JsExpression<'a>> {
        // `*&mut p` is `p`, which its own borrow places.
        if let ExpressionKind::Deref(borrowed) = &without_copy(place).kind
            && matches!(without_copy(borrowed).kind, ExpressionKind::Borrow { .. })
        {
            return None;
        }
        let (PlaceRoot::Referred(inner), true) = place_root(place)? else {
            return None;
        };
        let ExpressionKind::Call { call, arguments } = &without_copy(inner).kind else {
            return None;
        };
        let reference = dereferenced_guard(call, arguments)?;
        let Type::Reference { mutable, pointee } = &inner.ty else {
            return None;
        };
        if guard_local(inner).is_some() || !self.addressed.own().holds(pointee) {
            return None;
        }
        let offset = self.within_offset(self.place_within(borrow.span)?)?;
        let member = |name: &str| self.runtime_member(RuntimeValue::Ptr, name);
        let guard = self.temp("guard");
        self.push(
            self.js
                .let_decl(&guard, None, Some(self.compile_expr(reference)), true),
        );
        // A guard is the `Ref` of what it lends, which a `&mut` of a value held by value is.
        let lent = if *mutable && self.reference_is_boxed(pointee) {
            guard.clone()
        } else {
            let lent = self.temp("lent");
            let read = self.js.member(self.js.ident(&guard), "v");
            self.push(self.js.let_decl(&lent, None, Some(read), true));
            lent
        };
        self.standing
            .borrow_mut()
            .push((std::ptr::from_ref(inner).addr(), lent));
        let by_value = self.held_by_value(&place.ty);
        let mutable = matches!(borrow.kind, ExpressionKind::Borrow { mutable: true, .. });
        let made = if by_value && mutable {
            self.mutable_borrow(place, borrow.span)
        } else if by_value {
            self.js.call(member("fixed"), [self.compile_expr(place)])
        } else {
            self.compile_expr(without_copy(place))
        };
        self.standing.borrow_mut().pop();
        let lying = self.js.call(
            member("at"),
            [
                self.js.call(member("guardPlace"), [self.js.ident(&guard)]),
                offset,
            ],
        );
        let placed = if by_value { "placed" } else { "placedPart" };
        Some(self.js.call(member(placed), [made, lying]))
    }

    /// A borrow of `place`, a part of what a reference refers to that cannot be named where
    /// it lies, is made: the part lies where the referent does once its reference keeps it.
    pub(crate) fn reached_through(&self, place: &Expression, part: &Type) {
        if let Some((PlaceRoot::Referred(referred), true)) = place_root(place)
            && let Type::Reference {
                pointee: holder, ..
            } = &referred.ty
            && !self.addressed.own().holds(holder)
        {
            self.addresses
                .borrow_mut()
                .through(holder.as_ref().clone(), part.clone());
        }
    }

    /// `call`, a call of a function of the crate's that gives a reference to one of its type
    /// parameters, gives a reference to `part`: where that lies, once the function keeps it.
    pub(crate) fn given_through(&self, call: &Expression, part: &Type) {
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
