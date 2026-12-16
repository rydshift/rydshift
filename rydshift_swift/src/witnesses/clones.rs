//! The witness of a standard impl of `Clone`: the runtime's, around which a value with glue has
//! its `clone_from` drop what it replaces.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;
use rydshift_ir::types::clone_from::StdCloneFrom;

use super::Witnessed;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    pub(super) fn standard_clone_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let ty = &proof.trait_ref.self_ty;
        let nested = |index: usize| -> Option<SwiftType> {
            let Some(inner) = proof.nested.get(index) else {
                self.error(
                    span,
                    "rydshift: an impl of a generic type without its parameter's",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        // A vector's: its `clone_from` of elements that are `TrivialClone` copies them, and one of
        // elements with glue drops what it cut and what it cloned as a later clone panics.
        if let Type::Std(StdType::Vec, arguments) = ty
            && let Some(element) = arguments.first()
        {
            let vector = self.swift_type(ty, Some(span))?;
            if self.trivially_clone(element) {
                return Some(vector.member("CloneCopies", vec![nested(0)?]));
            }
            if self.has_glue(element, span)? {
                return Some(vector.member(
                    "CloneDropping",
                    vec![nested(0)?, self.drop_glue_type(element, span)?],
                ));
            }
        }
        // An array's of elements that are `TrivialClone` copies them, as the library's specializations do.
        if let Type::Array { element, .. } = ty
            && self.trivially_clone(element)
        {
            return Some(
                Runtime::Arrays
                    .ty(vec![self.swift_type(element, Some(span))?])
                    .member("CloneCopies", vec![nested(0)?]),
            );
        }
        // A boxed slice's is `to_vec` of its elements, boxed.
        if let Type::Std(StdType::Box, arguments) = ty
            && let Some(Type::Slice(element)) = arguments.first()
        {
            let boxed = self.swift_type(ty, Some(span))?;
            return Some(if self.has_glue(element, span)? {
                boxed.member(
                    "SliceCloneDropping",
                    vec![nested(0)?, self.drop_glue_type(element, span)?],
                )
            } else {
                boxed.member("SliceClone", vec![nested(0)?])
            });
        }
        // A hash map's and a hash set's `clone_from` drop their entries first.
        if let Type::Std(StdType::HashMap, arguments) = ty
            && let [key, value, _] = arguments.as_slice()
            && self.has_glue(ty, span)?
        {
            return Some(self.swift_type(ty, Some(span))?.member(
                "CloneDropping",
                vec![
                    nested(0)?,
                    nested(1)?,
                    nested(2)?,
                    self.drop_glue_type(key, span)?,
                    self.drop_glue_type(value, span)?,
                ],
            ));
        }
        if let Type::Std(StdType::HashSet, arguments) = ty
            && let [element, _] = arguments.as_slice()
            && self.has_glue(ty, span)?
        {
            return Some(self.swift_type(ty, Some(span))?.member(
                "CloneDropping",
                vec![nested(0)?, nested(1)?, self.drop_glue_type(element, span)?],
            ));
        }
        let witness = self.standard_witness(Witnessed::Clone, ty, proof, span)?;
        if !self.has_glue(ty, span)? {
            // A `Pin` and a `ManuallyDrop` are witnessed by what they hold, whose `clone_from`
            // may be its own where theirs is the provided one.
            if let Type::Std(StdType::Pin | StdType::ManuallyDrop, _) = ty {
                return Some(Runtime::CloneProvided.ty(vec![witness]));
            }
            return Some(witness);
        }
        Some(match ty.std_clone_from() {
            StdCloneFrom::Provided => {
                Runtime::CloneReplacing.ty(vec![witness, self.drop_glue_type(ty, span)?])
            }
            StdCloneFrom::OwnReplacing => {
                Runtime::CloneFromDropping.ty(vec![witness, self.drop_glue_type(ty, span)?])
            }
            StdCloneFrom::Own => witness,
        })
    }
}
