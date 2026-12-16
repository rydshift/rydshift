//! The records of borrows.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use oxc_span::SPAN;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::records::RefRecordMethod;
use super::super::super::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a reference to `pointee`, given the record of `pointee`. A shared borrow
    /// is the value it refers to. A mutable borrow of a value-like type is a reference object,
    /// which the record has to be read through.
    pub(crate) fn record_of_reference(
        &self,
        mutable: bool,
        pointee: &Type,
        bound: &Proof,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        // A comparison through a borrow calls the value's at the borrow's site in the library,
        // which an impl that tracks its caller reports.
        let trait_id = bound.trait_ref.trait_id;
        let equality = trait_id == TraitId::Std(StdTrait::PartialEq);
        // A borrow of a hasher that is the name of its own state is its place, which the
        // hasher's own record takes and is not typed to. A borrow of a borrow reaches the hasher
        // through the place of the inner one, as Rust's `impl Hasher for &mut H` forwards.
        if trait_id == TraitId::Std(StdTrait::Hasher) && mutable && self.reference_is_boxed(pointee)
        {
            let record = if matches!(pointee, Type::Reference { mutable: true, .. }) {
                self.js.call(
                    self.runtime_member(
                        RuntimeValue::RefRecord,
                        RefRecordMethod::BorrowedHasher.as_str(),
                    ),
                    [record],
                )
            } else {
                record
            };
            return JsExpression::new_ts_as_expression(SPAN, record, self.js.ty_never(), &self.js);
        }
        let through = if let Some(method) = RefRecordMethod::of_place(trait_id) {
            self.lent_by_place(mutable, pointee).then_some(method)
        } else if equality || trait_id == TraitId::Std(StdTrait::PartialOrd) {
            let placed = !mutable && self.addressed_pointee(pointee);
            Some(match (mutable, equality, placed) {
                (false, true, false) => RefRecordMethod::SharedPartialEq,
                (false, false, false) => RefRecordMethod::SharedPartialOrd,
                (false, true, true) => RefRecordMethod::PlacedPartialEq,
                (false, false, true) => RefRecordMethod::PlacedPartialOrd,
                (true, true, _) => RefRecordMethod::PartialEq,
                (true, false, _) => RefRecordMethod::PartialOrd,
            })
        } else {
            // A shared reference held as the `Ref` of its place is read through, as a mutable one
            // of a value held by value is.
            let held = if mutable {
                self.reference_is_boxed(pointee)
            } else {
                self.addressed_pointee(pointee)
            };
            held.then(|| RefRecordMethod::of(trait_id)).flatten()
        };
        match through {
            Some(method) => self.js.call(
                self.runtime_member(RuntimeValue::RefRecord, method.as_str()),
                [record],
            ),
            None => record,
        }
    }

    /// Whether generic code that holds a borrow of `pointee` lends a place of it that `pointee`'s
    /// own record does not reach through: one of a borrow that is a place itself.
    pub(super) fn lent_by_place(&self, mutable: bool, pointee: &Type) -> bool {
        mutable
            && (self.reference_is_boxed(pointee)
                || matches!(pointee, Type::Parameter(_) | Type::Projection { .. }))
    }

    /// The trait object the parameter `name` of a record's method is lent, itself or by the place
    /// generic code holds it in.
    pub(super) fn lent_object(&self, name: &str) -> JsExpression<'a> {
        self.js
            .call(self.runtime(RuntimeValue::Deref), [self.js.ident(name)])
    }

    /// The type of what `lent_object` reads, of the trait object `ty`.
    pub(super) fn lent_object_type(&self, ty: &Type) -> TSType<'a> {
        let object = || self.mutable_target(ty);
        self.js.ty_union(vec![
            object(),
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![object()]),
        ])
    }

    /// `record`, the runtime's of what `self_ty`, a box or a `&mut`, reaches, as the runtime takes
    /// it of `self_ty`.
    pub(super) fn runtime_record_of_borrow(
        &self,
        self_ty: &Type,
        trait_id: TraitId,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let Type::Reference { mutable, pointee } = self_ty else {
            return record;
        };
        let method = match RefRecordMethod::of_place(trait_id) {
            Some(RefRecordMethod::BufRead) => Some(RefRecordMethod::BufReadAlone),
            method => method,
        };
        match method {
            Some(method) if self.lent_by_place(*mutable, pointee) => self.js.call(
                self.runtime_member(RuntimeValue::RefRecord, method.as_str()),
                [record],
            ),
            Some(_) | None => record,
        }
    }
}
