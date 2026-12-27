//! A shared slice the crate reads the address of made of where its elements lie: a vector's, a
//! range of a slice whose reference keeps where it lies, or an array borrowed whole.

use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::located::handed_location;
use rydshift_ir::places::{Keeping, indexes, part_holder};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::references::without_copy;
use super::bounded::bounded;
use super::placed::{element_row, row_element};
use super::{fixed, unplaced_slice};
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};

/// Whether `base` is `&*slice` of a mutable slice, which is the `MutSlice` of where it lies.
fn reborrows_mutable_slice(base: &Expression) -> bool {
    let ExpressionKind::Borrow {
        mutable: false,
        place,
    } = &without_copy(base.unscoped()).kind
    else {
        return false;
    };
    matches!(
        &without_copy(place).kind,
        ExpressionKind::Deref(referent)
            if matches!(&referent.ty, Type::Reference { mutable: true, pointee } if matches!(**pointee, Type::Slice(_)))
    )
}

/// The vector `base` borrows, where it is a borrow of one: a range of it is a window of the
/// vector's own elements, which no reference to it need place.
fn borrowed_vector(base: &Expression) -> &Expression {
    if let ExpressionKind::Borrow { place, .. } = &without_copy(base.unscoped()).kind
        && matches!(place.ty, Type::Std(StdType::Vec, _))
    {
        place
    } else {
        base
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `borrow`, `&place` of the slice `pointee`: where it ends a struct, the `MutSlice` of the
    /// field placed where the driver lays it out in the struct's referent, and otherwise a slice
    /// of no place, which a use that reads its address refuses.
    pub(super) fn borrowed_slice(
        &mut self,
        borrow: &'ir Expression,
        place: &'ir Expression,
        (pointee, keeping): (&Type, Keeping),
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let lying = self.borrowed_address(borrow, place, self.place_within(borrow.span));
        let value = self.value(place, out)?;
        Some(match lying {
            Some(lying) => Runtime::MutSlice.value().call_labelled(
                "slice",
                Runtime::RawPointers.value().member("fixed").call_with(vec![
                    Argument::unlabelled(value),
                    Argument {
                        label: Some("at".to_owned()),
                        value: lying,
                    },
                ]),
            ),
            None => self.unplaced_addressed(unplaced_slice(value), pointee, keeping, borrow.span),
        })
    }

    /// `expression`, a shared reference to the slice `pointee` the crate reads the address of,
    /// as the `MutSlice` of where its elements lie, where it is made of where they do: a range
    /// of a reference that keeps that, or an array borrowed whole. `None` for any other.
    pub(super) fn addressed_elements(
        &mut self,
        expression: &'ir Expression,
        pointee: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        if !matches!(pointee, Type::Slice(_)) {
            return None;
        }
        if let Some(half) = self.placed_half(expression, pointee, out) {
            return Some(half);
        }
        let span = expression.span;
        match &expression.kind {
            // A vector's slice is every element it holds.
            ExpressionKind::Call { call, arguments } if Self::vector_slice(call, arguments) => {
                let vector = arguments.first()?;
                Some(
                    self.value(vector, out)
                        .map(|vector| Runtime::MutSlice.value().call_labelled("vector", vector)),
                )
            }
            ExpressionKind::Call { call, arguments }
                if indexes(call)
                    && let [base, index] = arguments.as_slice()
                    && !bounded(&index.ty)
                    && !matches!(index.ty.peel_references(), Type::Int(_))
                    && let Type::Reference {
                        mutable,
                        pointee: indexed,
                    } = &base.ty
                    && (matches!(**indexed, Type::Std(StdType::Vec, _))
                        || !*mutable && matches!(**indexed, Type::Array { .. })
                        || matches!(**indexed, Type::Slice(_))
                            && (*mutable
                                || self.module.addressed_reference(&base.ty)
                                || reborrows_mutable_slice(base))) =>
            {
                let base = borrowed_vector(base);
                Some(self.viewed_range(base, index, handed_location(call), span, out))
            }
            ExpressionKind::Call { call, arguments }
                if matches!(
                    call.item,
                    CallItem::Std(StdItem::Library(LibraryFunction::SliceIterAsSlice))
                ) =>
            {
                self.iterated_slice(arguments.first()?, pointee, span, out)
            }
            ExpressionKind::Coerce {
                kind: CoercionKind::Unsize,
                operand,
            } if matches!(&operand.ty, Type::Reference { mutable: false, pointee } if matches!(**pointee, Type::Array { .. })) => {
                Some(self.addressed_array(operand, pointee, span, out))
            }
            _ => None,
        }
    }

    /// `as_slice` at `at` of `iterator`, a slice's `Iter` or a vector's `IntoIter`, whose elements left
    /// are `slice`, as the `MutSlice` of where they lie: the vector's buffer, as the driver lays it
    /// out, or the slice, where the iterator gives the places of its elements, which it does once
    /// they are kept.
    fn iterated_slice(
        &mut self,
        iterator: &'ir Expression,
        slice: &Type,
        at: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Type::Std(kind, _) = iterator.ty.peel_references() else {
            return None;
        };
        if *kind == StdType::SliceIter {
            let element = row_element(slice)?;
            if !self.held_part(element) {
                self.module
                    .context
                    .addresses
                    .borrow_mut()
                    .through(element.clone(), slice.clone());
                return None;
            }
            let left = self.value(iterator, out);
            return Some(left.map(|left| left.member("heldSlice").call(Vec::new())));
        }
        let row = self.layout_at(at).and_then(element_row)?;
        let left = self.value(iterator, out);
        Some(left.map(|left| left.member("placedSlice").call(vec![row])))
    }

    /// `borrow`, a shared borrow of a range of a row, as the `MutSlice` of where the range lies:
    /// `&row[range]`, or `&*` of a range a call indexes. `None` for any other expression.
    pub(crate) fn viewed_borrow(
        &mut self,
        borrow: &'ir Expression,
        pointee: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Borrow {
            mutable: false,
            place,
        } = &without_copy(borrow.unscoped()).kind
        else {
            return None;
        };
        if let ExpressionKind::Deref(referent) = &without_copy(place).kind {
            self.addressed_elements(without_copy(referent), pointee, out)
        } else {
            self.addressed_range(place, pointee, out)
        }
    }

    /// A borrow of `place`, a part of what a reference refers to that Swift cannot name
    /// where it lies, is made: the part lies where the referent does once its reference keeps it.
    pub(crate) fn reached_through(&self, place: &Expression, pointee: &Type) {
        if let Some(holder) = part_holder(place)
            && !self.module.addressed_pointee(holder)
        {
            self.module
                .context
                .addresses
                .borrow_mut()
                .through(holder.clone(), pointee.clone());
        }
    }

    /// A borrow of `place`, the slice at a range of a slice whose reference keeps where it lies,
    /// as the `MutSlice` of where the range lies. `None` for any other place.
    pub(super) fn addressed_range(
        &mut self,
        place: &'ir Expression,
        pointee: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Index {
            base,
            index,
            caller,
            ..
        } = &without_copy(place).kind
        else {
            return None;
        };
        let reference = match &without_copy(base).kind {
            ExpressionKind::Deref(reference) => reference.as_ref(),
            _ => base.as_ref(),
        };
        // A range of a vector's slice is a range of the vector's elements.
        let reference = if let ExpressionKind::Call { call, arguments } =
            &without_copy(reference).kind
            && Self::vector_slice(call, arguments)
        {
            borrowed_vector(arguments.first()?)
        } else {
            reference
        };
        let viewed = matches!(pointee, Type::Slice(_))
            && !matches!(index.ty.peel_references(), Type::Int(_))
            && (matches!(
                &reference.ty,
                Type::Reference { mutable, pointee: indexed }
                    if matches!(**indexed, Type::Slice(_))
                        && (*mutable || self.module.addressed_reference(&reference.ty))
            ) || matches!(reference.ty.peel_references(), Type::Std(StdType::Vec, _)));
        viewed.then(|| self.viewed_range(reference, index, *caller, place.span, out))
    }

    /// `operand`, a shared borrow of an array, as the `MutSlice` of all of it where it lies.
    pub(crate) fn addressed_array(
        &mut self,
        operand: &'ir Expression,
        pointee: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let lying = self
            .literal_address(operand)
            .or_else(|| self.referent_address(operand));
        // One that is a part of something lies where a reference to it says.
        if lying.is_none() && self.module.held_reference(&operand.ty) {
            let place = self.addressed(operand, Keeping::Elsewhere, out)?;
            return Some(Runtime::MutSlice.value().call_labelled("array", place));
        }
        let array = self.value(operand, out)?;
        let place = match lying {
            Some(lying) => Runtime::RawPointers.value().member("fixed").call_with(vec![
                Argument::unlabelled(array),
                Argument {
                    label: Some("at".to_owned()),
                    value: lying,
                },
            ]),
            None => {
                self.unplaced(pointee, span);
                self.reached_reference(operand, pointee);
                fixed(array)
            }
        };
        Some(Runtime::MutSlice.value().call_labelled("array", place))
    }
}
