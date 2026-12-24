//! Raw pointers, each the reference it was made of or null, and their casts, through the
//! runtime's `Ptr` (the standard library's operations on them are `pointer_calls.rs`, their records
//! `pointer_records.rs`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::adt::AdtKind;
use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::{NullCheck, NullMade, PlaceWithin};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;
use super::super::types::is_bigint;
use super::access::without_copy;
use rydshift_ir::places::Keeping;

/// What a pointer reads an address of: the object it is, a trait object's data, or the callable a
/// trait object of a function trait is, beside the vtable it was made with.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Addressed {
    Thin,
    Object,
    Callable,
}

pub(super) const VALUE_ADDRESS: &str = "rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address";

impl<'a> TsCodegen<'_, 'a> {
    /// Whether TypeScript holds a value of `pointee` by value, with no identity a pointer to it
    /// could keep: a borrow of one is a copy, or a `Ref` made for the borrow.
    pub(crate) fn held_by_value(&self, pointee: &Type) -> bool {
        match pointee {
            Type::Unit | Type::TraitObject(_) => false,
            Type::Str | Type::Slice(_) | Type::Parameter(_) | Type::Projection { .. } => true,
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..) => self.reference_is_boxed(pointee),
        }
    }

    /// How a pointer to `pointee` has an address, or `None` once it is refused at `span`. A
    /// `*const ()` is a pointer erased of its type, made only of one to an object.
    pub(crate) fn addressed(&self, pointee: &Type, span: SpanId) -> Option<Addressed> {
        if pointee.is_callable_object() {
            return Some(Addressed::Callable);
        }
        if matches!(pointee, Type::TraitObject(_)) {
            self.address_read(pointee);
            return Some(Addressed::Object);
        }
        // A slice is a view, which no storage of a variable stands for. Text lies where the
        // reference to it keeps, as a value held by value does.
        if matches!(pointee, Type::Slice(_)) {
            self.error(span, VALUE_ADDRESS);
            return None;
        }
        // A pointer to a value held by value has the address of where its place lies, and one to
        // an object handed out of a row the address of where it lies in the row.
        self.address_read(pointee);
        Some(Addressed::Thin)
    }

    /// The address of the pointer `value` to `pointee`, as a `usize` is held.
    pub(super) fn pointer_address(
        &self,
        value: JsExpression<'a>,
        pointee: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let wide = is_bigint(IntType::Usize, self.program.integers);
        let member = match (self.addressed(pointee, span), wide) {
            (None, _) => return self.js.undefined(),
            (Some(Addressed::Thin | Addressed::Callable), true) => "address",
            (Some(Addressed::Thin | Addressed::Callable), false) => "addressNumber",
            (Some(Addressed::Object), true) => "dynAddress",
            (Some(Addressed::Object), false) => "dynAddressNumber",
        };
        self.js
            .call(self.runtime_member(RuntimeValue::Ptr, member), [value])
    }

    /// `value`, a pointer of type `from`, cast as `to`: another pointer, or its address.
    pub(crate) fn pointer_cast(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::RawPointer {
            pointee: source, ..
        } = from
        else {
            return self.rejected(span, "rydshift: a pointer cast of no pointer");
        };
        let target = match to {
            Type::RawPointer {
                pointee: target, ..
            } => target,
            Type::Int(_) => {
                let address = self.pointer_address(value, source, span);
                return self.cast(address, &Type::Int(IntType::Usize), to, span);
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => {
                return self.rejected(
                    span,
                    "rydshift: a raw pointer cast as no pointer or integer",
                );
            }
        };
        match (source.as_ref(), target.as_ref()) {
            (Type::TraitObject(_), Type::TraitObject(_)) => value,
            // A pointer to a trait object made one to a struct that only wraps it is the struct
            // made around the object, lying where the object's data does.
            (Type::TraitObject(_), Type::Adt(..))
                if let Some(keys) = self.wrapping_keys(target, source) =>
            {
                let object = self.spill("object", value, source);
                let made = keys
                    .into_iter()
                    .rev()
                    .fold(self.js.ident(&object), |inner, key| {
                        self.js.object([(key, inner)])
                    });
                self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "wrapping"),
                    [made, self.js.ident(&object)],
                )
            }
            // A pointer to a trait object made thin points at the object's data, which is the
            // object it was made of.
            (Type::TraitObject(_), Type::Unit) => self
                .js
                .call(self.runtime_member(RuntimeValue::Ptr, "dynData"), [value]),
            (Type::TraitObject(_), _) => self.js.as_type(
                self.js
                    .call(self.runtime_member(RuntimeValue::Ptr, "dynData"), [value]),
                self.compile_type(to),
            ),
            _ if source == target => value,
            // Erased to `*const ()`, a pointer keeps the object it is, which only one to an
            // object has to keep.
            (_, Type::Unit) => match self.addressed(source, span) {
                Some(_) => value,
                None => self.js.undefined(),
            },
            (Type::Unit, _) => self.js.as_type(value, self.compile_type(to)),
            _ => self.rejected(
                span,
                "rydshift: a cast between raw pointers to different types was not classified as reaching memory; this is a bug in rydshift",
            ),
        }
    }

    /// The key of the one field of each struct `outer` wraps `inner` in, outermost first, where it
    /// is one that only wraps it.
    fn wrapping_keys(&self, outer: &Type, inner: &Type) -> Option<Vec<String>> {
        let mut keys = Vec::new();
        let mut level = outer.clone();
        while level != *inner {
            let Type::Adt(symbol, arguments, constants) = &level else {
                return None;
            };
            let adt = self.index.adt(*symbol)?;
            let fields = adt.fields()?;
            let [field] = fields.variants.first()?.fields.as_slice() else {
                return None;
            };
            if fields.kind != AdtKind::Struct {
                return None;
            }
            keys.push(self.naming.fields.get(&(*symbol, 0, 0))?.clone());
            level = adt.field_type(&field.ty, arguments, constants);
        }
        Some(keys)
    }

    /// The pointer `operand`, a reference, is made: the reference where a `&mut` is written as it
    /// is, and for a value held by value, the place a borrow borrows, which reads what is written
    /// there later. A shared reference that borrows no place here is the value, which a write to
    /// its place would leave the pointer dangling over.
    pub(crate) fn reference_pointer(
        &self,
        operand: &Expression,
        within: Option<PlaceWithin>,
        span: SpanId,
    ) -> JsExpression<'a> {
        // A reference compiled as its `Ref`, which keeps its place, is the pointer, and so is one
        // generic code keeps, which is the `Ref` or the object; `&*r` of one is `r`.
        let kept = kept_reference(operand);
        if matches!(kept.ty, Type::Reference { mutable: false, .. })
            && self.holds_addressed(without_copy(kept))
        {
            return self.compile_addressed(kept, Keeping::Elsewhere);
        }
        if let ExpressionKind::Borrow { place, .. } = &without_copy(operand).kind
            && self.held_by_value(&place.ty)
            && let Some(placed) = self.placed_by_index(without_copy(operand), place)
        {
            return placed;
        }
        if let Some(leaked) = self.leaked_box_pointer(operand) {
            return leaked;
        }
        if let Some(unit) = self.boxed_unit_pointer(operand) {
            return unit;
        }
        let made = self.unplaced_pointer(operand, span);
        let within = self.laid_or_handed(within, without_copy(operand).span);
        self.placed_pointer(made, operand, within, span)
    }

    /// The pointer of what `operand`, a call of `Box::leak` as `Box::into_raw` makes, lent: of a
    /// box that is a cell, its value where the cell keeps it, as `&mut *boxed` lends it. A box of
    /// a value whose address the crate reads is made a cell by generating the crate again.
    fn leaked_box_pointer(&self, operand: &Expression) -> Option<JsExpression<'a>> {
        let ExpressionKind::Call { call, arguments } = &without_copy(operand).kind else {
            return None;
        };
        if !matches!(call.item, CallItem::Std(StdItem::Vec(VecFunction::BoxLeak))) {
            return None;
        }
        let [boxed] = arguments.as_slice() else {
            return None;
        };
        let Type::Std(StdType::Box, held) = &boxed.ty else {
            return None;
        };
        let held = held.first()?;
        if self.celled_box_type(&boxed.ty) {
            return Some(self.box_lent(self.compile_expr(boxed), &boxed.ty));
        }
        if self.addressed_pointee(held) {
            self.reached_box(&boxed.ty, held);
        }
        None
    }

    /// The pointer `operand`, a reference, is made, without where its place lies.
    fn unplaced_pointer(&self, operand: &Expression, span: SpanId) -> JsExpression<'a> {
        let Type::Reference { mutable, pointee } = &operand.ty else {
            return self.rejected(span, "rydshift: a raw pointer made of no reference");
        };
        let held = self.reference_is_boxed(pointee);
        if *mutable || !held || self.generic_reference(&operand.ty) {
            return self.compile_expr(operand);
        }
        let fixed = |value| {
            self.js
                .call(self.runtime_member(RuntimeValue::Ptr, "fixed"), [value])
        };
        match &without_copy(operand).kind {
            ExpressionKind::Borrow { place, .. } => match without_copy(place).kind {
                ExpressionKind::Local(local) if !self.local_written(local) => {
                    fixed(self.compile_expr(place))
                }
                _ => self.mutable_borrow(place, span),
            },
            _ => fixed(self.compile_expr(operand)),
        }
    }

    /// Whether Rust writes the local `local`: it is declared `mut`.
    fn local_written(&self, local: LocalId) -> bool {
        self.body
            .get()
            .and_then(|body| body.local(local))
            .is_some_and(|declared| declared.mutable)
    }

    /// `pointer`, of the raw pointer type `ty`, read as the reference it is: refused null where
    /// `check` says Rust's checks refuse it, and otherwise as it is, which a null pointer only is
    /// where nothing reads it, to a zero-sized value or in a program built without the checks.
    pub(crate) fn pointer_referenced(
        &self,
        pointer: JsExpression<'a>,
        check: Option<&NullCheck>,
        (ty, reference): (&Type, &Type),
        span: SpanId,
    ) -> JsExpression<'a> {
        let checked = self.pointer_checked(pointer, check, ty, span);
        // A `&` of a value held by value is the value the pointer's place holds.
        match reference {
            Type::Reference {
                mutable: false,
                pointee,
            } if self.reference_is_boxed(pointee) && !matches!(pointee.as_ref(), Type::Unit) => {
                if self.generic_reference(&Type::Reference {
                    mutable: true,
                    pointee: pointee.clone(),
                }) {
                    return self.js.call(self.runtime(RuntimeValue::Deref), [checked]);
                }
                self.js.member(checked, ReferenceField::Value.as_str())
            }
            _ => checked,
        }
    }

    /// `pointer`, of the raw pointer type `ty`, not null where `check` refuses it null.
    pub(crate) fn pointer_checked(
        &self,
        pointer: JsExpression<'a>,
        check: Option<&NullCheck>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // A pointer erased to `*const ()` holds the object it was made of, and reads the unit.
        let unit = matches!(ty, Type::RawPointer { pointee, .. } if matches!(pointee.as_ref(), Type::Unit));
        // TypeScript narrows a local of a null pointer to `null`, so each read names the type.
        let Some(check) = check else {
            return match unit {
                false => js.non_null(js.as_type(pointer, self.compile_type(ty))),
                true if matches!(pointer, JsExpression::Identifier(_)) => js.undefined(),
                true => js.sequence([pointer, js.undefined()]),
            };
        };
        let Some(location) = self.caller_location(check.location, span) else {
            return js.undefined();
        };
        let typed = match ty {
            Type::RawPointer { pointee, .. } if !unit => {
                vec![self.compile_type(&Type::Reference {
                    mutable: true,
                    pointee: pointee.clone(),
                })]
            }
            _ => Vec::new(),
        };
        let ptr = |name: &str| self.runtime_member(RuntimeValue::Ptr, name);
        let checked = match &check.made {
            NullMade::Reference => js.call_typed(ptr("referenced"), typed, [pointer, location]),
            NullMade::Place => js.call_typed(ptr("dereferenced"), typed, [pointer, location]),
            NullMade::SizedPlace(site) => {
                let Some(layout) = self.site_layouts(Some(*site), span).into_iter().next() else {
                    return self.rejected(
                        span,
                        "rydshift: a raw pointer read without the layout of what it points at",
                    );
                };
                js.non_null(js.call_typed(
                    ptr("dereferencedSized"),
                    typed,
                    [pointer, layout, location],
                ))
            }
        };
        if unit {
            return js.sequence([checked, js.undefined()]);
        }
        checked
    }
}

/// What `operand` reborrows through `&*`, as coercing a reference to a pointer makes of it, or
/// `operand` itself.
fn kept_reference(operand: &Expression) -> &Expression {
    let inner = without_copy(operand);
    if let ExpressionKind::Borrow {
        mutable: false,
        place,
    } = &inner.kind
        && let ExpressionKind::Deref(referent) = &without_copy(place).kind
        && matches!(referent.ty, Type::Reference { mutable: false, .. })
    {
        return kept_reference(referent);
    }
    operand
}
