//! The records of borrows.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::records::RefRecordMethod;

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
        let through = if equality || trait_id == TraitId::Std(StdTrait::PartialOrd) {
            Some(match (mutable, equality) {
                (false, true) => RefRecordMethod::SharedPartialEq,
                (false, false) => RefRecordMethod::SharedPartialOrd,
                (true, true) => RefRecordMethod::PartialEq,
                (true, false) => RefRecordMethod::PartialOrd,
            })
        } else {
            (mutable && self.reference_is_boxed(pointee))
                .then(|| RefRecordMethod::of(trait_id))
                .flatten()
        };
        match through {
            Some(method) => self.js.call(
                self.runtime_member(RuntimeValue::RefRecord, method.as_str()),
                [record],
            ),
            None => record,
        }
    }
}
