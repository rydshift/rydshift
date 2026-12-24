//! Boxes whose addresses the crate reads: a box of a value TypeScript holds by value is a cell,
//! with an address of its own, as generic code's box of a type parameter is where the crate keeps
//! where it lies, and so the box of each type the parameter is instanced at; a box of a zero-sized
//! value lies at its alignment.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::CallItem;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::places::{PlaceRoot, boxed_pointer, dereferenced_holder, place_root, reborrowed};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::access::without_copy;

/// A box of `held`.
fn boxed(held: &Type) -> Type {
    Type::Std(StdType::Box, vec![held.clone()].into())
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
    /// `held` by value and the crate reads the address of such a box. Generic code holds a box of
    /// a type parameter as a cell where the crate keeps where one lies, and the code that names
    /// a type the parameter is instanced at holds a box of it as one too, so that both hold it
    /// alike; elsewhere a box is its value.
    pub(crate) fn celled_box(&self, held: &Type) -> bool {
        // Boxed text lies where its buffer does, as a `&str` of it does in a crate that places
        // text, so the cell is where it lies.
        if *held == Type::Str {
            return self.places_pieces();
        }
        match held {
            Type::Slice(_) | Type::TraitObject(_) | Type::Function { .. } => false,
            Type::Parameter(_) | Type::Projection { .. } => {
                self.addressed.own().holds(&boxed(held))
            }
            _ => {
                (self.held_by_value(held) && self.addressed.own().holds(&boxed(held)))
                    || self.instances_celled_parameter(held)
            }
        }
    }

    /// Whether `held` is a type the crate instances a type parameter at whose box generic code
    /// holds as a cell.
    fn instances_celled_parameter(&self, held: &Type) -> bool {
        let instances_held = |parameter: &Type| {
            matches!(parameter, Type::Parameter(_) | Type::Projection { .. })
                && self
                    .addresses
                    .borrow()
                    .instances_of(parameter)
                    .is_some_and(|instances| instances.contains(held))
        };
        self.addressed.own().every().any(|ty| {
            matches!(ty, Type::Std(StdType::Box, boxed)
                if boxed.first().is_some_and(instances_held))
        })
    }

    /// Whether `ty` is a box that is a cell, or the pin of one, which is that box.
    pub(crate) fn celled_box_type(&self, ty: &Type) -> bool {
        matches!(
            boxed_pointer(ty),
            Some(Type::Std(_, held)) if held.first().is_some_and(|held| self.celled_box(held))
        )
    }

    /// Whether `ty` is a `Box<str>` held as the cell of its text.
    pub(crate) fn boxed_text_cell(&self, ty: &Type) -> bool {
        matches!(ty, Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str))
            && self.places_pieces()
    }

    /// The `Ref` of what `boxed`, a box of the type `ty` that is a cell, or the place of one, holds.
    pub(crate) fn box_lent(&self, boxed: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        let held = match boxed_pointer(ty) {
            Some(Type::Std(_, held)) => held.first(),
            _ => None,
        };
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
        self.addressed
            .own()
            .every()
            .any(|ty| matches!(ty, Type::Std(StdType::Box, _)))
    }

    /// `Box::new(value)`, of a value of `held` and of the layout `layouts` hands: in a crate that
    /// reads the addresses of boxes, a cell where it is one, and of a zero-sized value at its
    /// alignment.
    pub(crate) fn made_box(
        &self,
        value: JsExpression<'a>,
        held: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !self.keeps_box_places() {
            return value;
        }
        let celled = self.celled_box(held);
        let object = !self.held_by_value(held) || matches!(held, Type::Function { .. });
        let Some(layout) = layouts.and_then(|site| self.krate.known_layout(site)) else {
            // Generic code is handed the layout of what it boxes, which says at run time whether
            // the value is zero-sized.
            return match self.site_layouts(layouts, span).into_iter().next() {
                Some(handed) => self.js.call(
                    self.runtime_member(
                        RuntimeValue::Ptr,
                        if celled { "cellGeneric" } else { "boxedGeneric" },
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
            (false, true, _) => self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "boxedCell"),
                [value],
            ),
            (true | false, false, _) => value,
        }
    }
}
