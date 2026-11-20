//! The witnesses of the standard library's `Extend`: a collection's, text's and `()`'s, each the
//! runtime's, handed the glue of what a hash table drops of what it takes.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::extension::ReferencedItems;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of a tuple's `Extend`: each field's `witnesses`, beside the glue of its part of
    /// an item, of the types `parts`.
    pub(crate) fn tuple_extend_type(
        &self,
        witnesses: Vec<SwiftType>,
        parts: &[Type],
        span: SpanId,
    ) -> Option<SwiftType> {
        let fields = witnesses
            .into_iter()
            .zip(parts)
            .map(|(witness, part)| {
                Some(runtime_type(
                    Runtime::ExtendedField,
                    vec![witness, self.drop_glue_type(part, span)?],
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(runtime_type(Runtime::TupleExtend, fields))
    }

    /// The witness of the standard library's `Extend` that `proof` selects. One of borrows of
    /// what a collection holds is the one of what it holds, as Swift holds a borrow as its value,
    /// wrapped in what Rust's impl steps what it is handed through first.
    pub(in crate::witnesses) fn extend_witness(
        &self,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let inner = self.library_extend_witness(proof, span)?;
        let Some(element) = proof.trait_ref.arguments.first() else {
            return Some(inner);
        };
        Some(
            match ReferencedItems::of(&proof.trait_ref.self_ty, element) {
                None => inner,
                Some(ReferencedItems::Cloned) => {
                    let Type::Reference { pointee, .. } = element else {
                        return Some(inner);
                    };
                    let Some(clone) = proof.nested.iter().find(|nested| {
                        nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
                            && nested.trait_ref.self_ty == **pointee
                    }) else {
                        self.error(
                            span,
                            "rydshift: an `Extend` of references without its items' `Clone`",
                        );
                        return None;
                    };
                    runtime_type(
                        Runtime::ExtendCloned,
                        vec![inner, self.witness_type(clone, span)?],
                    )
                }
                Some(ReferencedItems::Copied) => runtime_type(Runtime::ExtendCopied, vec![inner]),
                Some(ReferencedItems::Mapped) => runtime_type(Runtime::ExtendMapped, vec![inner]),
            },
        )
    }

    fn library_extend_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let taken = self.library_argument(proof, span)?;
        let collection = &proof.trait_ref.self_ty;
        let swift = |part: &Type| self.swift_type(part, Some(span));
        let glue = |part: &Type| self.drop_glue_type(part, span);
        // The standard library extends nothing else the driver models, and a tuple by as many
        // impls as it has fields.
        let refused = || {
            self.error(
                span,
                "rydshift: the standard library's `Extend` of a type it has none of",
            );
            None
        };
        Some(match collection {
            Type::Std(StdType::Vec, arguments) if let Some(element) = arguments.first() => {
                runtime_type(Runtime::Vec, vec![swift(element)?]).member("Extend", Vec::new())
            }
            Type::Std(
                StdType::VecDeque
                | StdType::LinkedList
                | StdType::BinaryHeap
                | StdType::BTreeSet
                | StdType::BTreeMap,
                _,
            ) => swift(collection)?.member("Extend", Vec::new()),
            Type::Std(StdType::HashSet, arguments) if let Some(element) = arguments.first() => {
                swift(collection)?.member("Extend", vec![glue(element)?])
            }
            Type::Std(StdType::HashMap, arguments)
                if let [key, value, _] = arguments.as_slice() =>
            {
                swift(collection)?.member("Extend", vec![glue(key)?, glue(value)?])
            }
            Type::Std(StdType::String, _) => {
                let name = match taken.peel_references() {
                    Type::Char => "ExtendChars",
                    Type::Str => "ExtendStrs",
                    Type::Std(StdType::String, _) => "ExtendStrings",
                    Type::Std(StdType::Box, parts) if parts.first() == Some(&Type::Str) => {
                        "ExtendBoxes"
                    }
                    Type::Std(StdType::Cow, parts)
                        if matches!(
                            parts.as_slice(),
                            [Type::Str, Type::Std(StdType::String, _)]
                        ) =>
                    {
                        "ExtendCows"
                    }
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Reference { .. }
                    | Type::Tuple(_)
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Adt(..)
                    | Type::Std(..)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Host(_) => return refused(),
                };
                runtime_type(Runtime::RustString, Vec::new()).member(name, Vec::new())
            }
            Type::Tuple(fields) if matches!(taken, Type::Tuple(items) if items.len() == fields.len()) =>
            {
                let mut witnesses = Vec::new();
                for nested in &proof.nested {
                    if nested.trait_ref.trait_id
                        == rydshift_ir::call::TraitId::Std(rydshift_ir::std_item::StdTrait::Extend)
                    {
                        witnesses.push(self.witness_type(nested, span)?);
                    }
                }
                let Type::Tuple(items) = taken else {
                    return refused();
                };
                if witnesses.len() != fields.len() {
                    return refused();
                }
                self.tuple_extend_type(witnesses, items, span)?
            }
            Type::Unit => runtime_type(Runtime::Unit, Vec::new()).member("Extend", Vec::new()),
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => return refused(),
        })
    }
}
