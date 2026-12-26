//! The borrow of a part of what a guard lends or an index of a collection gives, placed where it
//! lies: what gives it is asked once, and stands for itself in the part.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{PlaceRoot, dereferenced_guard, guard_local, place_root};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::access::without_copy;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::GuardMember;
use super::super::runtime::javascript::RcField;
use super::super::runtime::option_result::OptionResultMethod;

/// Whether `inner` derefs a counted pointer.
fn counted_lender(inner: &Expression) -> bool {
    let ExpressionKind::Call { call, arguments } = &without_copy(inner).kind else {
        return false;
    };
    dereferenced_guard(call, arguments)
        .is_some_and(|lender| matches!(lender.ty.peel_references(), Type::Std(StdType::Rc, _)))
}

impl<'a> TsCodegen<'_, 'a> {
    /// The borrow `borrow` of `place`, held by value, as the `Ref` of where it lies: a part of what
    /// a guard or an index gives, or the element one gives. `None` for any other place.
    pub(crate) fn placed_by_index(
        &self,
        borrow: &Expression,
        place: &Expression,
    ) -> Option<JsExpression<'a>> {
        // `&*&place`, as a borrow handed to a function is written, is `&place`.
        if let ExpressionKind::Deref(reborrowed) = &without_copy(place).kind
            && let inner = without_copy(reborrowed)
            && let ExpressionKind::Borrow {
                mutable: false,
                place,
            } = &inner.kind
        {
            return self.placed_by_index(inner, place);
        }
        if let Some(placed) = self
            .placed_guarded_part(borrow, place)
            .or_else(|| self.placed_slice_element(place))
        {
            return Some(placed);
        }
        let ExpressionKind::Deref(element) = &without_copy(place).kind else {
            return None;
        };
        self.placed_index(without_copy(element))
    }

    /// The borrow `borrow` of `place`, a part of what a guard no local holds lends or of what an
    /// index of a collection gives, placed where it lies: the `Ref` of a value held by value, or an
    /// object. The guard is asked, or the collection indexed, once, for the value and for where
    /// that lies. `None` for any other place, and where what holds the part is not addressed yet.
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
        let (root, true) = place_root(place)? else {
            return None;
        };
        let inner = match root {
            PlaceRoot::Referred(inner) => inner,
            PlaceRoot::Element(element) => {
                return self.placed_indexed_part(borrow, place, (element, false, &element.ty));
            }
            PlaceRoot::Variable(_) => return None,
        };
        let ExpressionKind::Call { call, arguments } = &without_copy(inner).kind else {
            return None;
        };
        let Type::Reference { mutable, pointee } = &inner.ty else {
            return None;
        };
        let Some(reference) = dereferenced_guard(call, arguments) else {
            return self.placed_indexed_part(borrow, place, (inner, *mutable, pointee));
        };
        if guard_local(inner).is_some() || !self.addressed.own().holds(pointee) {
            return None;
        }
        let offset = self.within_offset(self.place_within(borrow.span)?)?;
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
            let field = if counted_lender(inner) {
                RcField::Value.as_str()
            } else {
                GuardMember::Value.as_str()
            };
            let read = self.js.member(self.js.ident(&guard), field);
            self.push(self.js.let_decl(&lent, None, Some(read), true));
            lent
        };
        let lying = self
            .js
            .call(self.lender_place(inner), [self.js.ident(&guard)]);
        Some(self.part_lying(borrow, place, (inner, lent), (lying, offset)))
    }

    /// What says where the guard or the counted pointer `inner` derefs lends its value.
    pub(crate) fn lender_place(&self, inner: &Expression) -> JsExpression<'a> {
        let member = if counted_lender(inner) {
            "counted"
        } else {
            "guardPlace"
        };
        self.runtime_member(RuntimeValue::Ptr, member)
    }

    /// The borrow `borrow` of `place`, a part of what `inner`, an index of a collection that gives
    /// a reference to `pointee`, refers to, or of `inner`, the element of a slice, as `placed_guarded_part` gives one.
    fn placed_indexed_part(
        &self,
        borrow: &Expression,
        place: &Expression,
        (inner, mutable, pointee): (&Expression, bool, &Type),
    ) -> Option<JsExpression<'a>> {
        if !self.addressed.own().holds(pointee) {
            return None;
        }
        let offset = self.within_offset(self.place_within(borrow.span)?)?;
        let reference = self
            .placed_index(without_copy(inner))
            .or_else(|| self.placed_slice_element(inner))?;
        let element = self.temp("element");
        self.push(self.js.let_decl(&element, None, Some(reference), true));
        let by_value = self.reference_is_boxed(pointee);
        let lent = if by_value && mutable {
            element.clone()
        } else {
            let lent = self.temp("lent");
            let read = if by_value {
                self.js.member(self.js.ident(&element), "v")
            } else {
                self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "objectPart"),
                    [self.js.ident(&element)],
                )
            };
            self.push(self.js.let_decl(&lent, None, Some(read), true));
            lent
        };
        let lying = self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "placeOf"),
            [self.js.ident(&element)],
        );
        Some(self.part_lying(borrow, place, (inner, lent), (lying, offset)))
    }

    /// The borrow `borrow` of `place`, `offset` bytes from `lying`, where `lent` stands for what
    /// `inner` gives.
    fn part_lying(
        &self,
        borrow: &Expression,
        place: &Expression,
        (inner, lent): (&Expression, String),
        (lying, offset): (JsExpression<'a>, JsExpression<'a>),
    ) -> JsExpression<'a> {
        let member = |name: &str| self.runtime_member(RuntimeValue::Ptr, name);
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
        let lying = self.js.call(member("at"), [lying, offset]);
        let placed = if by_value { "placed" } else { "placedPart" };
        self.js.call(member(placed), [made, lying])
    }

    /// `placed`, the `Ref` of a `pointee`, as generic code holds a reference to a type parameter:
    /// an object as itself, where it lies.
    pub(crate) fn generic_part(
        &self,
        placed: JsExpression<'a>,
        pointee: &Type,
    ) -> JsExpression<'a> {
        if !matches!(pointee, Type::Parameter(_) | Type::Projection { .. }) {
            return placed;
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "genericPart"),
            [placed],
        )
    }

    /// `given`, what a placed getter of a row of `element`s gives, `one` or an iterator of each, as
    /// generic code holds references to a type parameter: an object as itself, where it lies.
    pub(crate) fn generic_parts(
        &self,
        given: JsExpression<'a>,
        element: Option<&Type>,
        one: bool,
    ) -> JsExpression<'a> {
        if !matches!(element, Some(Type::Parameter(_) | Type::Projection { .. })) {
            return given;
        }
        if one {
            self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                [given, self.runtime_member(RuntimeValue::Ptr, "genericPart")],
            )
        } else {
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "genericParts"),
                [given],
            )
        }
    }
}
