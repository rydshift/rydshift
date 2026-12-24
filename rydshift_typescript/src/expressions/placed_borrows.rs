//! What a borrow gives placed where what it borrows lies: a pointer, a trait object, and the
//! object that is a part of another (`place_addresses.rs`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, CallItem, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{reborrowed, temporary_root};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;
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
            self.object_reached_through(operand, pointee, trait_object);
            self.unplaced(trait_object, span);
            return made;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "dynPlaced"),
            [made, lying],
        )
    }

    /// The object of type `object`, made of `operand`, a reference to `pointee` of no place the
    /// back end names, lies where what holds it does once that is addressed: the holder of the
    /// part a borrow is of, or `pointee`, where the reference is one that keeps its place then.
    fn object_reached_through(&self, operand: &Expression, pointee: &Type, object: &Type) {
        if let ExpressionKind::Borrow { place, .. } = &without_copy(reborrowed(operand)).kind {
            self.reached_through(place, object);
        } else if !self.addressed.own().holds(pointee) {
            self.addresses
                .borrow_mut()
                .through(pointee.clone(), object.clone());
        }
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
        // The crate is generated again with its text placed where it reads the address of any.
        if **pointee == Type::Str && !self.places_pieces() {
            self.unplaced(pointee, span);
        }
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
        let part = matches!(
            place.ty,
            Type::Adt(..) | Type::Array { .. } | Type::Tuple(_)
        );
        if !part || self.held_by_value(&place.ty) {
            return held(place);
        }
        // `&*r` of a shared borrow `r` is `r`, placed as it is.
        if let ExpressionKind::Deref(referent) = &place.kind
            && let ExpressionKind::Borrow { mutable: false, .. } = &without_copy(referent).kind
        {
            return self.compile_expr(referent);
        }
        if let Some(row) = self.row_of_element(place) {
            return self.placed_row_element(row, place, held);
        }
        if let ExpressionKind::Deref(element) = &place.kind
            && let Some((_, [indexed, _])) = indexed(without_copy(element))
            && CollectionKind::of(&indexed.ty).is_some()
        {
            if !self.addressed.own().holds(&place.ty) {
                self.unplaced(&place.ty, place.span);
                return held(place);
            }
            return match self.placed_index(without_copy(element)) {
                Some(reference) => self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "objectPart"),
                    [reference],
                ),
                None => held(place),
            };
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
        let lying = match temporary_root(place) {
            // A part of a temporary lies in storage made for the whole only where it is read.
            Some(_) if !self.addressed.own().holds(&place.ty) => None,
            Some(_) => self.borrowed_address(borrow, place, Some(within)),
            None => self.place_address(place, Some(within)),
        };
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
            // A slice indexed is reached through its reference.
            ExpressionKind::Index { base, .. } => (referring(base), place.span),
            // `*Index::index(&row, position)`, as a vector is indexed.
            ExpressionKind::Deref(element) => {
                let element = without_copy(element);
                let (_, [row, _]) = indexed(element)?;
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

    /// The `Ref` of the element of a slice `place` reads by its position, placed in the row the
    /// driver lays out: where the variable that holds an array lies, for a slice of one.
    pub(crate) fn placed_slice_element(&self, place: &Expression) -> Option<JsExpression<'a>> {
        let place = without_copy(place);
        let ExpressionKind::Index {
            base,
            index,
            caller,
            ..
        } = &place.kind
        else {
            return None;
        };
        let [size, align] = self.row_layout(place.span)?;
        let row = referring(base);
        let mut operands = self.operands(&[row, index]);
        let position = operands.pop()?;
        let elements = operands.pop()?;
        let (Ok(elements) | Err(elements)) =
            self.laid_out_row(elements, row, &place.ty, place.span);
        let mut handed = vec![elements, self.runtime_index(position, &index.ty)];
        // An unchecked index panics nowhere, and takes no location.
        let method = if self.unchecked() {
            VecMethod::IndexMutUnchecked
        } else {
            handed.extend(self.handed_caller(*caller, place.span));
            VecMethod::IndexMut
        };
        let made = self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            handed,
        );
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "laidOutElement"),
            [made, size, align],
        ))
    }

    /// The `Ref` of the element of a vector, a deque or a map that `element`, a call of
    /// `Index::index` or of `IndexMut::index_mut`, gives, placed where the driver lays it out. None
    /// for any other expression.
    pub(crate) fn placed_index(&self, element: &Expression) -> Option<JsExpression<'a>> {
        let (call, [row, index]) = indexed(element)?;
        if let Some(kind) = CollectionKind::of(&row.ty) {
            return self.placed_collection_index(kind, call, [row, index], element.span);
        }
        if !matches!(row.ty.peel_references(), Type::Std(StdType::Vec, _)) {
            return None;
        }
        let [size, align] = self.row_layout(element.span)?;
        let mut operands = self.operands(&[row, index]);
        let position = operands.pop()?;
        operands.push(self.runtime_index(position, &index.ty));
        // An unchecked index panics nowhere, and takes no location.
        let method = if self.unchecked() {
            self.caller_consumed.set(true);
            VecMethod::IndexMutUnchecked
        } else {
            operands.extend(self.handed_caller(call.caller, element.span));
            VecMethod::IndexMut
        };
        let made = self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            operands,
        );
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "laidOutElement"),
            [made, size, align],
        ))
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

/// The call `element` is of `Index::index` or `IndexMut::index_mut` that gives one element, with
/// what it indexes and by what. None for any other expression.
fn indexed(element: &Expression) -> Option<(&Call, &[Expression; 2])> {
    let ExpressionKind::Call { call, arguments } = &element.kind else {
        return None;
    };
    let arguments: &[Expression; 2] = arguments.as_slice().try_into().ok()?;
    let indexes = matches!(
        call.item,
        CallItem::TraitMethod {
            trait_id: TraitId::Std(StdTrait::Index | StdTrait::IndexMut),
            ..
        }
    );
    let [row, position] = arguments;
    let ranged = matches!(
        row.ty.peel_references(),
        Type::Std(StdType::Vec, _) | Type::Slice(_)
    ) && !matches!(position.ty, Type::Int(IntType::Usize));
    (indexes && !ranged).then_some((call, arguments))
}

/// The reference `base`, a slice an index reads, is reached through, or `base` itself.
fn referring(base: &Expression) -> &Expression {
    match &without_copy(base).kind {
        ExpressionKind::Deref(reference) => reference,
        _ => base,
    }
}
