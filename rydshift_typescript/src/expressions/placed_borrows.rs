//! What a borrow gives placed where what it borrows lies: a pointer, a trait object, and the
//! object that is a part of another (`place_addresses.rs`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{CallItem, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::access::without_copy;
use super::within::Within;

impl<'a> TsCodegen<'_, 'a> {
    /// `made`, the trait object `operand` is made into, of type `object`, at where the value it
    /// refers to lies, where TypeScript holds that value by value.
    pub(crate) fn placed_object(
        &self,
        made: JsExpression<'a>,
        operand: &Expression,
        object: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (
            Type::Reference { pointee, .. },
            Type::Reference {
                pointee: trait_object,
                ..
            },
        ) = (&operand.ty, object)
        else {
            return made;
        };
        if !matches!(trait_object.as_ref(), Type::TraitObject(_)) {
            return made;
        }
        if !self.reference_is_boxed(pointee) {
            return made;
        }
        let Some(lying) = self.referent_address(operand) else {
            self.unplaced(trait_object, span);
            return made;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "dynPlaced"),
            [made, lying],
        )
    }

    /// `made`, the pointer `operand` is made as, at where its place lies, `within` what it is a
    /// part of, where TypeScript holds what it points at by value.
    pub(crate) fn placed_pointer(
        &self,
        made: JsExpression<'a>,
        operand: &Expression,
        within: Option<Within>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::Reference { pointee, .. } = &operand.ty else {
            return made;
        };
        if !self.reference_is_boxed(pointee)
            || matches!(pointee.as_ref(), Type::Str | Type::Slice(_))
        {
            return made;
        }
        let borrow = without_copy(operand);
        let lying = match &borrow.kind {
            ExpressionKind::Borrow { place, .. } => self.borrowed_address(borrow, place, within),
            _ => self.referent_address(operand),
        };
        let Some(lying) = lying else {
            if let ExpressionKind::Borrow { place, .. } = &borrow.kind {
                self.reached_through(place, pointee);
            }
            self.unplaced(pointee, span);
            return made;
        };
        let placing = if matches!(
            pointee.as_ref(),
            Type::Parameter(_) | Type::Projection { .. }
        ) {
            "placedGeneric"
        } else {
            "placed"
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, placing),
            [made, lying],
        )
    }

    /// What `held` gives of `place`, which the borrow `borrow` is of: an object that is a part of
    /// another placed where the part lies where the crate reads the addresses of references to its
    /// type, as an object otherwise lies where it alone does.
    pub(crate) fn placed_part(
        &self,
        borrow: &Expression,
        place: &Expression,
        held: impl FnOnce(&Expression) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let place = without_copy(place);
        if !matches!(place.ty, Type::Adt(..)) || self.held_by_value(&place.ty) {
            return held(place);
        }
        if let Some(row) = self.row_of_element(place) {
            return self.placed_row_element(row, place, held);
        }
        let Some(within) = self.place_within(borrow.span) else {
            return held(place);
        };
        if self.addressed.own().holds(&place.ty)
            && let Some(placed) = self.placed_guarded_part(borrow, place)
        {
            return placed;
        }
        let value = held(place);
        let lying = self.place_address(place, Some(within));
        let Some(lying) = lying.filter(|_| self.addressed.own().holds(&place.ty)) else {
            self.reached_through(place, &place.ty);
            self.unplaced(&place.ty, borrow.span);
            return value;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "placedPart"),
            [value, lying],
        )
    }

    /// The vector or the slice `place` is an element of, read by its position, as the driver lays
    /// its elements out. None for any other place.
    fn row_of_element<'ir>(
        &self,
        place: &'ir Expression,
    ) -> Option<(&'ir Expression, [JsExpression<'a>; 2])> {
        let (row, span) = match &place.kind {
            ExpressionKind::Index { base, .. } => (base.as_ref(), place.span),
            // `*Index::index(&row, position)`, as a vector is indexed.
            ExpressionKind::Deref(element) => {
                let element = without_copy(element);
                let ExpressionKind::Call { call, arguments } = &element.kind else {
                    return None;
                };
                let [row, index] = arguments.as_slice() else {
                    return None;
                };
                let indexes = matches!(
                    call.item,
                    CallItem::TraitMethod {
                        trait_id: TraitId::Std(StdTrait::Index | StdTrait::IndexMut),
                        ..
                    }
                );
                if !indexes || !matches!(index.ty, Type::Int(IntType::Usize)) {
                    return None;
                }
                (row, element.span)
            }
            _ => return None,
        };
        if !matches!(
            row.ty.peel_references(),
            Type::Std(StdType::Vec, _) | Type::Slice(_)
        ) {
            return None;
        }
        Some((row, self.row_layout(span)?))
    }

    /// What `held` gives of `place`, an object that is an element of a row, which lies where the row
    /// has it where the crate reads the addresses of references to its type.
    fn placed_row_element(
        &self,
        (row, [size, align]): (&Expression, [JsExpression<'a>; 2]),
        place: &Expression,
        held: impl FnOnce(&Expression) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        if !self.addressed.own().holds(&place.ty) {
            self.unplaced(&place.ty, place.span);
            return held(place);
        }
        let row = without_copy(row);
        self.views_slice(&row.ty, &place.ty);
        let laid = self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "placedRow"),
            [self.compile_expr(row), size, align]
                .into_iter()
                .chain(self.array_lying(row)),
        );
        let name = self.temp("row");
        self.push(self.js.let_decl(&name, None, Some(laid), true));
        self.standing
            .borrow_mut()
            .push((std::ptr::from_ref(row).addr(), name));
        let element = held(place);
        self.standing.borrow_mut().pop();
        element
    }
}
