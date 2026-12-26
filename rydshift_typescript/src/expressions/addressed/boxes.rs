//! Boxes whose addresses the crate reads: a box of a value TypeScript holds by value is a cell,
//! with an address of its own, as generic code's box of a type parameter is where the crate keeps
//! where it lies, and so the box of each type the parameter is instanced at; a box of a zero-sized
//! value lies at its alignment.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::places::{
    AddressedKind, PlaceRoot, boxed_pointer, dereferenced_holder, place_root, reborrowed,
};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::javascript::ReferenceField;
use super::super::super::runtime::types::RuntimeType;
use super::super::access::without_copy;
use super::generic_pointee;

/// A box of `held`.
fn boxed(held: &Type) -> Type {
    Type::Std(StdType::Box, vec![held.clone()].into())
}

/// What the box `ty`, or the pin of one, holds.
fn held_in(ty: &Type) -> Option<&Type> {
    match boxed_pointer(ty)? {
        Type::Std(_, held) => held.first(),
        _ => None,
    }
}

/// How a shared pin made of another pin refers to what that one pins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PinnedPlace {
    /// As the `Ref` a pinned `&mut` is, which keeps where it lies.
    Kept,
    /// As the `Ref` of the cell a pinned box is.
    Celled,
    /// As the value in the cell a pinned box is, the address of which nothing reads.
    Unread,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether a box of `held` is a cell, which has an address of its own: where TypeScript holds
    /// `held` by value and the crate reads the address of such a box, and where code holds a box of
    /// a type that needs one as the same box (`BoxedAlike`), as generic code does a box of a type
    /// parameter it is instanced at `held` for. Elsewhere a box is its value.
    pub(crate) fn celled_box(&self, held: &Type) -> bool {
        // A trait object of a function is unsized, however the driver writes its type.
        if held.is_callable_object() {
            return false;
        }
        match held {
            // Boxed text lies where its buffer does, as a `&str` of it does in a crate that places
            // text, so the cell is where it lies.
            Type::Str => self.places_pieces(),
            Type::Slice(_) | Type::TraitObject(_) => false,
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_)
            | Type::Parameter(_)
            | Type::Projection { .. } => self.addressed.own().cells_box(held),
        }
    }

    /// The type of a box of `held` that is a cell: generic code may be handed one of an unsized value
    /// instead, which is no cell.
    pub(crate) fn cell_type(&self, held: &Type) -> TSType<'a> {
        let cell =
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(held)]);
        if self.addressed.may_be_unsized(held) {
            self.js.ty_union(vec![self.compile_type(held), cell])
        } else {
            cell
        }
    }

    /// Whether the cell a box of `held` is holds an object, which code that names the type borrows
    /// as itself: generic code borrows what it holds as the `Ref` the cell is.
    pub(crate) fn cell_of_object(&self, held: &Type) -> bool {
        !matches!(held, Type::Parameter(_) | Type::Projection { .. })
            && !self.reference_is_boxed(held)
    }

    /// The value `cell`, a box of the type `ty` that is a cell, holds: an object lies where the
    /// box does. A box of an unsized value is no cell, so generic code whose box may be of one asks
    /// which it was handed.
    pub(crate) fn cell_value(&self, cell: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        if held_in(ty).is_some_and(|held| self.cell_of_object(held)) {
            return self
                .js
                .call(self.runtime_member(RuntimeValue::Ptr, "boxObject"), [cell]);
        }
        if held_in(ty).is_some_and(|held| self.addressed.may_be_unsized(held)) {
            return self.js.call(self.runtime(RuntimeValue::Deref), [cell]);
        }
        self.js.member(cell, ReferenceField::Value.as_str())
    }

    /// The `&mut` of what `cell`, a box of the type `ty` that is a cell, holds: the cell, or the
    /// object in it.
    pub(crate) fn cell_borrowed(&self, cell: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        if held_in(ty).is_some_and(|held| self.cell_of_object(held)) {
            self.cell_value(cell, ty)
        } else {
            cell
        }
    }

    /// Whether `ty` is a box that is a cell, or the pin of one, which is that box.
    pub(crate) fn celled_box_type(&self, ty: &Type) -> bool {
        matches!(
            boxed_pointer(ty),
            Some(Type::Std(_, held)) if held.first().is_some_and(|held| self.celled_box(held))
        )
    }

    /// Whether a value generic code gives as `declared` is or holds a box of a type parameter that
    /// may be a cell or none.
    pub(crate) fn gives_unsized_box(&self, declared: &Type) -> bool {
        let found = std::cell::Cell::new(false);
        declared.replaced(&|part| {
            if self.celled_box_type(part) && !self.always_cell(part) {
                found.set(true);
            }
            None
        });
        found.get()
    }

    /// Whether `actual` is a box of a slice, or a reference to one, handed as `declared`, one of a type
    /// parameter's value that is a cell where that is sized.
    pub(crate) fn boxes_slice(&self, declared: &Type, actual: &Type) -> bool {
        let boxed = |ty: &Type| match ty {
            Type::Reference { pointee, .. } => held_in(pointee).cloned(),
            _ => held_in(ty).cloned(),
        };
        matches!(boxed(actual), Some(Type::Slice(_)))
            && boxed(declared).is_some_and(|held| generic_pointee(&held) && self.celled_box(&held))
    }

    /// Whether a shared reference to `pointee` that keeps its place may be the object it refers to
    /// instead, which lies in itself: one to a type parameter's value, and one to a box of what may
    /// be unsized, which is no cell where it is.
    pub(crate) fn of_either_form(&self, pointee: &Type) -> bool {
        generic_pointee(pointee) || self.celled_box_type(pointee) && !self.always_cell(pointee)
    }

    /// Whether `ty` is a box that is a cell whatever it holds: a box of a type parameter that may
    /// stand for an unsized type is none where it does.
    pub(crate) fn always_cell(&self, ty: &Type) -> bool {
        self.celled_box_type(ty)
            && !held_in(ty).is_some_and(|held| self.addressed.may_be_unsized(held))
    }

    /// Whether `ty` is a `Box<str>` held as the cell of its text.
    pub(crate) fn boxed_text_cell(&self, ty: &Type) -> bool {
        matches!(ty, Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str))
            && self.places_pieces()
    }

    /// `value`, a pointer of the type `source` that `kind` makes one of `target`: a box made one of
    /// an unsized type is no cell, so it gives up what its cell holds, with where the cell lies.
    pub(crate) fn unsized_cell(
        &self,
        value: JsExpression<'a>,
        kind: &CoercionKind,
        (source, target): (&Type, &Type),
    ) -> (JsExpression<'a>, Option<JsExpression<'a>>) {
        let unsizes = matches!(
            kind,
            CoercionKind::Unsize
                | CoercionKind::FunctionTraitObject { .. }
                | CoercionKind::TraitObject { .. }
        );
        // The elements of a boxed array made a slice start where the array does.
        let sliced = |value| match (held_in(source), held_in(target)) {
            (Some(Type::Array { element, .. }), Some(Type::Slice(_)))
                if unsizes && self.places_item(element) =>
            {
                self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "slicedArray"),
                    [value],
                )
            }
            _ => value,
        };
        if !unsizes || !self.celled_box_type(source) || self.celled_box_type(target) {
            return (sliced(value), None);
        }
        let cell = self.spill("cell", value, source);
        let lying = self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "boxPlace"),
            [self.js.ident(&cell)],
        );
        let held = self.cell_value(self.js.ident(&cell), source);
        (sliced(held), Some(lying))
    }

    /// `Box::leak` of `value`, a box of the type `boxed`: a box that is a cell is already the
    /// place, and keeps where it lies; the `&mut` of an object is the object, which the cell holds.
    pub(crate) fn box_leaked(&self, value: JsExpression<'a>, boxed: &Type) -> JsExpression<'a> {
        let Type::Std(StdType::Box, held) = boxed else {
            return value;
        };
        if self.celled_box_type(boxed) {
            return self.cell_borrowed(value, boxed);
        }
        if held
            .first()
            .is_some_and(|held| self.lends_place(held))
        {
            return self.js.call(self.runtime(RuntimeValue::CellRef), [value]);
        }
        value
    }

    /// The `Ref` of what `boxed`, a box of the type `ty` that is a cell, or the place of one, holds,
    /// or that itself where it is an object.
    pub(crate) fn box_lent(&self, boxed: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        let held = held_in(ty);
        if held.is_some_and(|held| self.cell_of_object(held)) {
            return self.cell_value(boxed, ty);
        }
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Ptr, "boxLent"),
            held.map(|held| self.compile_type(held))
                .into_iter()
                .collect(),
            vec![boxed],
        )
    }

    /// Whether what a call lends to change of the box `boxed` lies in the cell the box is.
    pub(crate) fn changed_in_cell(&self, boxed: &Type) -> bool {
        if self.celled_box_type(boxed) {
            return true;
        }
        if let Type::Std(_, held) = boxed
            && let Some(held) = held.first()
            && self.addressed_pointee(held)
        {
            self.reached_box(boxed, held);
        }
        false
    }

    /// How the shared reference the `as_ref` or `into_ref` of `pin` gives keeps where what it refers to
    /// lies, where the crate reads the addresses of references to it. `None` for any other pin.
    pub(crate) fn placed_pin(&self, pin: &Expression) -> Option<PinnedPlace> {
        let Type::Std(StdType::Pin, pinned) = pin.ty.peel_references() else {
            return None;
        };
        match pinned.first()? {
            Type::Reference {
                mutable: true,
                pointee,
            } if self.addressed_pointee(pointee) => Some(PinnedPlace::Kept),
            boxed @ Type::Std(StdType::Box, held) => {
                let held = held.first()?;
                if !self.addressed_pointee(held) {
                    return self.celled_box(held).then_some(PinnedPlace::Unread);
                }
                if self.celled_box(held) {
                    return Some(PinnedPlace::Celled);
                }
                self.reached_box(boxed, held);
                None
            }
            _ => None,
        }
    }

    /// The pointer `operand` is made of, where it refers to the `()` a box holds: a box of a
    /// zero-sized value lies at its alignment, which is one for `()`, and `()` has no value of
    /// its own to stand for its place. None for any other reference.
    pub(crate) fn boxed_unit_pointer(&self, operand: &Expression) -> Option<JsExpression<'a>> {
        let Type::Reference { pointee, .. } = &operand.ty else {
            return None;
        };
        if **pointee != Type::Unit {
            return None;
        }
        let boxed = match &without_copy(reborrowed(operand)).kind {
            ExpressionKind::Call { call, arguments }
                if matches!(call.item, CallItem::Std(StdItem::Vec(VecFunction::BoxLeak))) =>
            {
                arguments.first().map(|boxed| &boxed.ty)
            }
            ExpressionKind::Borrow { place, .. } => match place_root(place)? {
                (PlaceRoot::Referred(inner), false) => dereferenced_holder(inner)
                    .map(|holder| &holder.ty)
                    .or(Some(&inner.ty)),
                (PlaceRoot::Referred(_) | PlaceRoot::Variable(_) | PlaceRoot::Element(_), _) => {
                    None
                }
            },
            _ => None,
        };
        boxed_pointer(boxed?)?;
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "danglingCell"),
            [self.js.undefined(), self.js.bigint("1")],
        ))
    }

    /// Whether the crate keeps the place of any box, which its boxes are made to have.
    pub(crate) fn keeps_box_places(&self) -> bool {
        self.addressed.own().holds_any(AddressedKind::Box)
    }

    /// `Box::new(value)`, of a value of `held` and of the layout `layouts` hands: a cell where it is
    /// one, and in a crate that reads the addresses of boxes, a zero-sized value at its alignment.
    pub(crate) fn made_box(
        &self,
        value: JsExpression<'a>,
        held: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let celled = self.celled_box(held);
        if !celled && !self.keeps_box_places() {
            return value;
        }
        // `()` has no object of its own to lie anywhere.
        let object = *held != Type::Unit
            && (!self.held_by_value(held) || matches!(held, Type::Function { .. }));
        let Some(layout) = layouts.and_then(|site| self.krate.known_layout(site)) else {
            // Generic code is handed the layout of what it boxes, which says at run time whether
            // the value is zero-sized.
            return match self.site_layouts(layouts, span).into_iter().next() {
                Some(handed) => self.js.call(
                    self.runtime_member(
                        RuntimeValue::Ptr,
                        if celled {
                            "cellGeneric"
                        } else {
                            "boxedGeneric"
                        },
                    ),
                    [value, handed],
                ),
                None => {
                    self.unplaced(&boxed(held), span);
                    value
                }
            };
        };
        let align = self.js.bigint(&layout.memory.align.to_string());
        match (layout.memory.size == 0, celled, object) {
            (true, true, _) => self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "danglingCell"),
                [value, align],
            ),
            (true, false, true) => self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "danglingObject"),
                [value, align],
            ),
            (false, true, _) => self
                .js
                .call(self.runtime_member(RuntimeValue::Ptr, "boxedCell"), [value]),
            (true | false, false, _) => value,
        }
    }
}
