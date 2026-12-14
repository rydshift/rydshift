//! The record a standard type has for a trait's member, once the proof is known to be the
//! standard library's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::expressions::pointer_records::pointed_at;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::records::RefRecordMethod;
use super::super::super::runtime::trait_records::TraitRecordMember;
use super::super::super::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn standard_type_record(
        &self,
        bound: &Proof,
        member: TraitRecordMember,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // Text and paths compared beside each other, whatever holds them.
        if let Some(record) = self.path_comparison(member, &bound.trait_ref) {
            return Some(record);
        }
        // A C string's impls, and those of the errors of making one, are the runtime's.
        if let Some(record) = self.c_str_record(member, &bound.trait_ref) {
            return Some(record);
        }
        if let Some(record) = self.proc_macro_record(member, &bound.trait_ref) {
            return Some(record);
        }
        if let Some(pointer) = pointed_at(&bound.trait_ref.self_ty, member) {
            return self.pointer_record(member, pointer, bound.layouts, span);
        }
        // A clone of a shared pointer shares its value, so the record takes none for it. One that
        // holds a trait object is its pair with the vtable, whose clone shares the value beside
        // the same vtable; a method of the pointer is lowered on the pointer the pair holds.
        if member == TraitRecordMember::Clone
            && !self.erase_dyn.get()
            && let shared @ Type::Std(StdType::Rc, arguments) =
                bound.trait_ref.self_ty.peel_references()
            && let Some(Type::TraitObject(object)) = self.fat_tail(shared)
        {
            let outer = self.erase_dyn.replace(true);
            let held: Vec<_> = arguments
                .iter()
                .map(|argument| self.compile_type(argument))
                .collect();
            let data = self.runtime_type_with_arguments(
                RuntimeType::Rc,
                arguments
                    .iter()
                    .map(|argument| self.compile_type(argument))
                    .collect(),
            );
            self.erase_dyn.set(outer);
            let pointer = self.js.call_typed(
                self.runtime_member(RuntimeValue::Rc, member.as_str()),
                held,
                [],
            );
            return Some(self.js.call_typed(
                self.runtime_member(RuntimeValue::Dyn, "ClonePair"),
                vec![self.dyn_vtable_type(&object)?, data],
                [pointer],
            ));
        }
        if member == TraitRecordMember::Clone
            && let Type::Std(StdType::Rc, arguments) = bound.trait_ref.self_ty.peel_references()
        {
            return Some(
                self.js.call_typed(
                    self.runtime_member(RuntimeValue::Rc, member.as_str()),
                    arguments
                        .iter()
                        .map(|argument| self.compile_type(argument))
                        .collect(),
                    [],
                ),
            );
        }
        if member == TraitRecordMember::Clone
            && matches!(
                bound.trait_ref.self_ty.peel_references(),
                Type::Std(StdType::Waker, _)
            )
        {
            return Some(self.runtime_member(RuntimeValue::Waker, member.as_str()));
        }
        // `Pin<P>` clones by cloning `P`; proofs for what `P` dereferences to are unrelated.
        if member == TraitRecordMember::Clone
            && let Type::Std(StdType::Pin, arguments) = bound.trait_ref.self_ty.peel_references()
            && let Some(pointer) = arguments.first()
            && let Some(proof) = bound.nested.iter().find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
                    && proof.trait_ref.self_ty == *pointer
            })
        {
            return self.trait_record(proof, span);
        }
        // A pin, as the pointer it holds, is the future that pointer leads to: `Pin<P>` and a box
        // are what they hold, so the record is the future's own, reached through the `DerefMut`
        // of any other pointer.
        if member == TraitRecordMember::Future
            && matches!(
                bound.trait_ref.self_ty.peel_references(),
                Type::Std(StdType::Pin, _)
            )
            && let Some(future) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Future))
        {
            let record = self.trait_record(future, span)?;
            let Some(pointer) = bound.pinned_pointer(StdTrait::DerefMut) else {
                return Some(record);
            };
            let pointer = self.trait_record(pointer, span)?;
            return Some(self.js.call(
                self.runtime_member(
                    RuntimeValue::RefRecord,
                    RefRecordMethod::PinnedFuture.as_str(),
                ),
                [record, pointer],
            ));
        }
        if member == TraitRecordMember::Default
            && let Some(record) = self.iterator_default_record(bound, span)
        {
            return Some(record);
        }
        if let Some(record) = self.nested_std_record(bound, member, span) {
            return Some(record);
        }
        if member == TraitRecordMember::Default {
            let namespace = match bound.trait_ref.self_ty.peel_references() {
                Type::Std(StdType::Vec, _) => Some(RuntimeValue::Vec),
                Type::Std(StdType::Option, _) => Some(RuntimeValue::Option),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            };
            if let (Some(namespace), Type::Std(_, arguments)) =
                (namespace, bound.trait_ref.self_ty.peel_references())
            {
                // An empty vector grows by the layout of its elements, which the proof hands.
                return Some(
                    self.js.call_typed(
                        self.runtime_member(namespace, TraitRecordMember::Default.as_str()),
                        arguments
                            .iter()
                            .map(|argument| self.compile_type(argument))
                            .collect(),
                        self.site_layouts(bound.layouts, span),
                    ),
                );
            }
        }
        if let Some(record) = self.mixed_text_equality(member, &bound.trait_ref) {
            return Some(record);
        }
        if let Some(record) = self.cow_text_equality(member, &bound.trait_ref) {
            return Some(record);
        }
        if let Some(record) = self.net_mixed_comparison(member, &bound.trait_ref) {
            return Some(record);
        }
        if let Some(record) = self.fixed_trait_record(member, &bound.trait_ref.self_ty) {
            return Some(record);
        }
        self.error(
            span,
            "rydshift: selected standard trait proof has no runtime record",
        );
        None
    }
}
