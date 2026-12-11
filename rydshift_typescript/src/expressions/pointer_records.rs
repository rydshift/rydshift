//! The records of raw pointers, and of references for `fmt::Pointer`: functions of the pointer
//! type in the runtime's `Ptr`, of its address and, for a trait object, its vtable.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitRecordMember;
use super::pointers::{Addressed, VALUE_ADDRESS};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `member` for `pointer`, a raw pointer or, for `fmt::Pointer`, a reference,
    /// typed as it: `None` where a pointer has no such impl, or once it is refused at `span`.
    pub(crate) fn pointer_record(
        &self,
        member: TraitRecordMember,
        pointer: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let record = |name: &str| {
            self.js.call_typed(
                self.runtime_member(RuntimeValue::Ptr, name),
                vec![self.compile_type(pointer)],
                [],
            )
        };
        if matches!(member, TraitRecordMember::Clone | TraitRecordMember::Copy) {
            return Some(record("PointerClone"));
        }
        let pointee = match pointer {
            // A shared reference to a value held by value is a copy of it, which has no address.
            Type::Reference { pointee, .. }
                if self.held_by_value(pointee)
                    && !matches!(pointee.as_ref(), Type::TraitObject(_)) =>
            {
                self.error(span, VALUE_ADDRESS);
                return None;
            }
            Type::RawPointer { pointee, .. } | Type::Reference { pointee, .. } => pointee,
            _ => {
                self.error(span, "rydshift: the record of a pointer of no pointer type");
                return None;
            }
        };
        // A pointer's `Debug` is its `fmt::Pointer`, the address.
        let name = [
            (TraitRecordMember::Debug, "Pointer"),
            (TraitRecordMember::Pointer, "Pointer"),
            (TraitRecordMember::PartialEq, "PartialEq"),
            (TraitRecordMember::PartialOrd, "PartialOrd"),
            (TraitRecordMember::Ord, "Ord"),
            (TraitRecordMember::Hash, "Hash"),
        ]
        .into_iter()
        .find_map(|(implemented, name)| (implemented == member).then_some(name))?;
        let kind = match self.addressed(pointee, span)? {
            Addressed::Thin => "Thin",
            Addressed::Object => "Dyn",
        };
        Some(record(&format!("{kind}{name}")))
    }
}

/// The pointer whose record `ty` names: a raw pointer, behind the references a call adds, and for
/// `fmt::Pointer`, a reference.
pub(crate) fn pointed_at(ty: &Type, member: TraitRecordMember) -> Option<&Type> {
    let mut held = ty;
    while let Type::Reference { pointee, .. } = held
        && matches!(
            pointee.as_ref(),
            Type::Reference { .. } | Type::RawPointer { .. }
        )
    {
        held = pointee;
    }
    match held {
        Type::RawPointer { .. } => Some(held),
        Type::Reference { .. } if member == TraitRecordMember::Pointer => Some(held),
        _ => None,
    }
}
