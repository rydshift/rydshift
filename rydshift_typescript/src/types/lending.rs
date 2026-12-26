//! How a mutable borrow is held: as a reference object, or as what it refers to.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::boxed::{boxed_mutable_reference, held_value};
use super::held_as_runtime_hasher;

impl<'a> TsCodegen<'_, 'a> {
    /// Whether a mutable borrow of `pointee` is a reference object. A callable type parameter
    /// needs one because generic code may replace the function.
    pub(crate) fn reference_is_boxed(&self, pointee: &Type) -> bool {
        if matches!(pointee, Type::Projection { .. }) {
            let resolved = self.fixed_projection(pointee);
            if let Some(resolved) = resolved {
                return self.reference_is_boxed(&resolved);
            }
        }
        let peeled = pointee.peel_references();
        // The hasher a `BuildHasher` makes is the runtime's `Hasher`, an object a borrow
        // reaches directly, as the record of `Hash` takes it.
        if held_as_runtime_hasher(peeled) {
            return false;
        }
        matches!(peeled, Type::Parameter(parameter)
            if self.callable_parameters.borrow().contains_key(parameter))
            || self.lends_place(pointee)
    }

    /// Whether what `pointee` itself is makes a mutable borrow of it a reference object. A box that
    /// is a cell is one of the values it is replaced as, so a borrow of it is of where it is held:
    /// writing another there leaves the cell where it lies.
    pub(crate) fn lends_place(&self, pointee: &Type) -> bool {
        if let Type::Std(StdType::ManuallyDrop | StdType::UnsafeCell, held) = pointee
            && let Some(held) = held.first()
        {
            return self.lends_place(held);
        }
        self.celled_box_type(pointee) || boxed_mutable_reference(pointee, self.index)
    }

    /// `value`, a `&mut` of `borrowed`, as what steps or hashes into it takes it: the object the
    /// borrows reach, or the place of one that is the name of its own state.
    pub(crate) fn stepped_through(
        &self,
        value: JsExpression<'a>,
        borrowed: &Type,
    ) -> JsExpression<'a> {
        if let Type::Reference {
            mutable: true,
            pointee,
        } = borrowed
        {
            if !self.reference_is_boxed(borrowed) {
                return value;
            }
            let held = self.js.call(self.runtime(RuntimeValue::Deref), [value]);
            return self.stepped_through(held, pointee);
        }
        let held = held_value(borrowed);
        if matches!(held, Type::Parameter(_) | Type::Projection { .. })
            && self.fixed_projection(held).is_none()
            && !held_as_runtime_hasher(held)
        {
            self.lent(value)
        } else {
            value
        }
    }

    /// The reference generic code writes `target` through, a place or an object: the one it
    /// dereferences, or that of a box or another wrapper that is the value it holds.
    pub(crate) fn written_reference<'target>(
        &self,
        target: &'target Expression,
    ) -> Option<&'target Expression> {
        let ExpressionKind::Deref(reference) = &target.kind else {
            return None;
        };
        if self.generic_reference(&reference.ty) {
            return Some(reference);
        }
        (held_value(&reference.ty) != &reference.ty)
            .then(|| self.written_reference(reference))
            .flatten()
    }

    /// What generic code's borrow `place` lends to what steps it. The borrow of a field is read
    /// there, with no reference object made.
    fn lent(&self, place: JsExpression<'a>) -> JsExpression<'a> {
        if let JsExpression::CallExpression(call) = &place
            && let (JsExpression::Identifier(called), JsExpression::Identifier(field)) =
                (&call.callee, &self.runtime(RuntimeValue::FieldRef))
            && called.name == field.name
        {
            let JsExpression::CallExpression(mut call) = place else {
                return place;
            };
            call.callee = self.runtime(RuntimeValue::LentField);
            return JsExpression::CallExpression(call);
        }
        self.js.call(self.runtime(RuntimeValue::Lent), [place])
    }
}
