//! The witnesses of the standard library's impls of `IntoIterator`, `FromIterator`,
//! `DoubleEndedIterator`, `ExactSizeIterator`, `Sum`, `Product` and `Extend`: the runtime's, by
//! the collection, the iterator or the number they are of, handed the glue of what they drop.

use rydshift_ir::call::{Proof, ProofNode, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

pub(in crate::witnesses) use self::gathered::Table;
use super::conversions::Library;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::iterators::yielded;

mod extended;
mod gathered;
mod into_iterator;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `Iterator` of `ty`, a standard iterator that gives
    /// `item`s: the iterator, stepped by its own methods as the class it is.
    pub(super) fn standard_iterator_witness(
        &self,
        ty: &Type,
        item: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(runtime_type(
            Runtime::IteratingAs,
            vec![
                self.swift_type(item, Some(span))?,
                self.swift_type(ty, Some(span))?,
            ],
        ))
    }

    /// The witness of the standard library's `FromIterator` that `proof` selects: a vector, or an
    /// option or a result of one, text, or a deque, a tree or a hash table.
    pub(super) fn witness_from_iterator(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let item = self.library_argument(proof, span)?;
        let swift = |part: &Type| self.swift_type(part, Some(span));
        let unsupported = || {
            self.unsupported(
                Some(span),
                "the standard library's `FromIterator` of this type handed on as a witness",
            )
        };
        let vector = |collection: &Type| -> Option<Type> {
            if let Type::Std(StdType::Vec, arguments) = collection {
                arguments.first().cloned()
            } else {
                None
            }
        };
        Some(match &proof.trait_ref.self_ty {
            Type::Unit => {
                runtime_type(Runtime::Unit, Vec::new()).member("FromIterator", Vec::new())
            }
            Type::Std(StdType::Box | StdType::Rc, arguments)
                if let Some(Type::Slice(element)) = arguments.first() =>
            {
                self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                    .member(
                        "FromIterator",
                        vec![swift(element)?, self.table_items_kind(proof, span)?],
                    )
            }
            // Boxed text, and a `Cow` of text, gather the string their items make.
            Type::Std(StdType::Box | StdType::Cow, arguments)
                if arguments.first() == Some(&Type::Str) =>
            {
                let gathering = self.witness_from_iterator(
                    &Proof::standard(
                        TraitRef::of_types(
                            TraitId::Std(StdTrait::FromIterator),
                            Type::Std(StdType::String, Tys::new(Vec::new())),
                            vec![item.clone()],
                        ),
                        Vec::new(),
                    ),
                    span,
                )?;
                self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                    .member("FromText", vec![gathering])
            }
            Type::Std(StdType::Vec, arguments) if let Some(element) = arguments.first() => {
                runtime_type(Runtime::Vec, vec![swift(element)?])
                    .member("FromIterator", vec![self.table_items_kind(proof, span)?])
            }
            Type::Std(StdType::Option, parts)
                if let Some(element) = parts.first().and_then(vector) =>
            {
                runtime_type(Runtime::Vec, vec![swift(&element)?])
                    .member("FromOptions", vec![self.table_items_kind(proof, span)?])
            }
            Type::Std(StdType::Result, parts)
                if let [held, error] = parts.as_slice()
                    && let Some(element) = vector(held) =>
            {
                runtime_type(Runtime::Vec, vec![swift(&element)?]).member(
                    "FromResults",
                    vec![swift(error)?, self.table_items_kind(proof, span)?],
                )
            }
            // Any other option or result is gathered by the impl of what it holds.
            Type::Std(StdType::Option, parts) if let Some(held) = parts.first() => {
                runtime_type(Runtime::Option, vec![swift(held)?]).member(
                    "FromIterator",
                    vec![
                        self.held_from_iterator(proof, span)?,
                        self.drop_glue_type(held, span)?,
                    ],
                )
            }
            Type::Std(StdType::Result, parts) if let [held, error] = parts.as_slice() => {
                runtime_type(Runtime::RustResult, vec![swift(held)?, swift(error)?]).member(
                    "FromIterator",
                    vec![
                        self.held_from_iterator(proof, span)?,
                        self.drop_glue_type(held, span)?,
                    ],
                )
            }
            Type::Std(StdType::String, _) => {
                let name = match item.peel_references() {
                    Type::Char => "FromChars",
                    Type::Str => "FromStrs",
                    Type::Std(StdType::String, _) => "FromStrings",
                    Type::Std(StdType::Box, parts) if parts.first() == Some(&Type::Str) => {
                        "FromBoxes"
                    }
                    Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str) => {
                        "FromCows"
                    }
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
                    | Type::Tuple(_)
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Adt(..)
                    | Type::Std(..)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Host(_) => return unsupported(),
                };
                runtime_type(Runtime::RustString, Vec::new()).member(name, Vec::new())
            }
            Type::Std(StdType::VecDeque, _) => self
                .swift_type(&proof.trait_ref.self_ty, Some(span))?
                .member("FromIterator", vec![self.table_items_kind(proof, span)?]),
            // A list drops what it gathered where the iterator panics.
            Type::Std(StdType::LinkedList, parts) if let Some(element) = parts.first() => self
                .swift_type(&proof.trait_ref.self_ty, Some(span))?
                .member("FromIterator", vec![self.drop_glue_type(element, span)?]),
            Type::Std(StdType::BinaryHeap, parts) if let Some(element) = parts.first() => self
                .swift_type(&proof.trait_ref.self_ty, Some(span))?
                .member(
                    "FromIterator",
                    vec![
                        self.nested_witness(proof, StdTrait::PartialOrd, element, span)?,
                        self.table_items_kind(proof, span)?,
                        self.drop_glue_type(element, span)?,
                    ],
                ),
            Type::Tuple(fields) if matches!(&item, Type::Tuple(items) if items.len() == fields.len()) =>
            {
                let mut defaults = Vec::new();
                let mut extensions = Vec::new();
                for nested in &proof.nested {
                    match nested.trait_ref.trait_id {
                        TraitId::Std(StdTrait::Default) => {
                            defaults.push(self.witness_type(nested, span)?);
                        }
                        TraitId::Std(StdTrait::Extend) => {
                            extensions.push(self.witness_type(nested, span)?);
                        }
                        TraitId::User(_) | TraitId::Std(_) => {}
                    }
                }
                if defaults.len() != fields.len() || extensions.len() != fields.len() {
                    return unsupported();
                }
                let Type::Tuple(items) = &item else {
                    return unsupported();
                };
                self.tuple_from_iterator_type(defaults, extensions, fields, items, span)?
            }
            Type::Std(StdType::Cow, parts)
                if let [Type::Slice(element), Type::Std(StdType::Vec, owned)] =
                    parts.as_slice()
                    && owned.first() == Some(element) =>
            {
                self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                    .member(
                        "FromIterator",
                        vec![swift(element)?, self.table_items_kind(proof, span)?],
                    )
            }
            Type::Std(StdType::BTreeSet | StdType::BTreeMap, parts) => {
                return self.tree_from_iterator(&proof.trait_ref.self_ty, parts, proof, span);
            }
            Type::Std(StdType::HashSet, parts) => {
                return self.table_from_iterator(
                    Table::Set,
                    &proof.trait_ref.self_ty,
                    parts,
                    proof,
                    span,
                );
            }
            Type::Std(StdType::HashMap, parts) => {
                return self.table_from_iterator(
                    Table::Map,
                    &proof.trait_ref.self_ty,
                    parts,
                    proof,
                    span,
                );
            }
            Type::Never
            | Type::RawPointer { .. }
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
            | Type::Host(_) => return unsupported(),
        })
    }

    /// The witness of `FromIterator` of what an option or a result `proof` gathers into holds:
    /// the proof it is handed, or, where the standard library's impl of what it holds is the
    /// one selected, that impl's, whose own proofs the option's or the result's are.
    fn held_from_iterator(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        if let Some(held) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FromIterator))
        {
            return self.witness_type(held, span);
        }
        let (
            Type::Std(StdType::Option | StdType::Result, holders),
            Some(Type::Std(StdType::Option | StdType::Result, items)),
            ProofSource::Standard | ProofSource::Builtin,
        ) = (
            &proof.trait_ref.self_ty,
            proof.trait_ref.types().next(),
            &proof.source,
        )
        else {
            self.error(
                span,
                "rydshift: an option or a result gathered without the impl of what it holds",
            );
            return None;
        };
        let (Some(held), Some(item)) = (holders.first(), items.first()) else {
            self.error(span, "rydshift: a collection without its parameters");
            return None;
        };
        let gathered = Proof::new(ProofNode {
            trait_ref: TraitRef::of_types(
                TraitId::Std(StdTrait::FromIterator),
                held.clone(),
                vec![item.clone()],
            ),
            declared_trait_ref: None,
            source: proof.source.clone(),
            type_arguments: Vec::new(),
            const_arguments: Vec::new(),
            nested: proof.nested.clone(),
            supertraits: Vec::new(),
            members: Vec::new(),
            objects: Vec::new(),
            overflow: proof.overflow,
            layouts: proof.layouts,
            eq: proof.eq,
            trusted: proof.trusted,
            asserted: None,
            object_copy: None,
            recurrence: proof.recurrence,
        });
        self.witness_type(&gathered, span)
    }

    /// The witness of the standard library's `DoubleEndedIterator` of `ty`: a standard iterator,
    /// stepped from the back as the class it is.
    pub(super) fn double_ended_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let ty = held_iterator(&proof.trait_ref.self_ty);
        // A box or a `&mut` of an iterator steps it from the back by what it reaches.
        if let Some(inner) = super::forwarded::forwarded_impl(proof) {
            return self.forwarding_extension_witness("DoubleEndedIterator", proof, inner, span);
        }
        let Some(item) = yielded(ty) else {
            self.error(
                span,
                "rydshift: the standard library's `DoubleEndedIterator` of what is no iterator of its own",
            );
            return None;
        };
        // One behind a `&mut` is Rust's impl for `&mut I`, whose `Iterator` is `IteratingThrough`.
        let runtime = if matches!(
            proof.trait_ref.self_ty,
            Type::Reference { mutable: true, .. }
        ) {
            Runtime::BackIteratingThrough
        } else {
            Runtime::BackIteratingAs
        };
        Some(runtime_type(
            runtime,
            vec![
                self.swift_type(&item, Some(span))?,
                self.swift_type(ty, Some(span))?,
            ],
        ))
    }

    /// The witness of the standard library's `ExactSizeIterator` of `ty`: a standard iterator,
    /// asked its length as the class it is.
    pub(super) fn exact_size_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let ty = held_iterator(&proof.trait_ref.self_ty);
        // A box or a `&mut` of an iterator asks what it reaches its length.
        if let Some(inner) = super::forwarded::forwarded_impl(proof) {
            return self.forwarding_extension_witness("ExactSizeIterator", proof, inner, span);
        }
        let Some(item) = yielded(ty) else {
            self.error(
                span,
                "rydshift: the standard library's `ExactSizeIterator` of what is no iterator of its own",
            );
            return None;
        };
        // One behind a `&mut` is Rust's impl for `&mut I`, whose `Iterator` is `IteratingThrough`.
        let runtime = if matches!(
            proof.trait_ref.self_ty,
            Type::Reference { mutable: true, .. }
        ) {
            Runtime::ExactIteratingThrough
        } else {
            Runtime::ExactIteratingAs
        };
        Some(runtime_type(
            runtime,
            vec![
                self.swift_type(&item, Some(span))?,
                self.swift_type(ty, Some(span))?,
            ],
        ))
    }

    /// The witness of the standard library's `Sum` or `Product` that `proof` selects: a fold of a
    /// number's by its operator, which checks for overflow as the crate does.
    pub(super) fn accumulation_witness(
        &self,
        library: Library,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let ty = &proof.trait_ref.self_ty;
        let sums = library == Library::Sum;
        let op = if sums { BinaryOp::Add } else { BinaryOp::Mul };
        if let Type::Std(standard @ (StdType::Option | StdType::Result), arguments) = ty {
            let inner = proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == proof.trait_ref.trait_id)
                .and_then(|nested| self.witness_type(nested, span));
            let Some(inner) = inner else {
                self.error(
                    span,
                    "rydshift: an option or result accumulation without its payload's accumulation",
                );
                return None;
            };
            let runtime = if *standard == StdType::Option {
                Runtime::Option
            } else {
                Runtime::RustResult
            };
            let mut parts = Vec::new();
            for argument in arguments {
                parts.push(self.swift_type(argument, Some(span))?);
            }
            return Some(
                runtime_type(runtime, parts)
                    .member(if sums { "Sum" } else { "Product" }, vec![inner]),
            );
        }
        if let Type::Std(StdType::Wrapping | StdType::Saturating, held) = ty
            && matches!(held.first(), Some(Type::Int(_)))
        {
            let operator = self.operator_witness_decided(op, ty, None, proof.overflow, span)?;
            return Some(runtime_type(
                if sums {
                    Runtime::IntegerSum
                } else {
                    Runtime::NumberProduct
                },
                vec![operator],
            ));
        }
        if matches!(ty, Type::Std(StdType::Duration, _)) && sums {
            return Some(runtime_type(Runtime::RustDuration, Vec::new()).member("Sum", Vec::new()));
        }
        let accumulation = match (ty, sums) {
            (Type::Int(_), true) => Runtime::IntegerSum,
            (Type::Float(_), true) => Runtime::FloatSum,
            (Type::Int(_) | Type::Float(_), false) => Runtime::NumberProduct,
            (
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Host(_),
                _,
            ) => {
                // The standard library sums and multiplies numbers, their wrappers, durations and
                // options and results of them alone, each met above.
                self.error(
                    span,
                    "rydshift: a `Sum` or `Product` of a type the standard library has none for",
                );
                return None;
            }
        };
        let operator = self.operator_witness_decided(op, ty, None, proof.overflow, span)?;
        Some(runtime_type(accumulation, vec![operator]))
    }
}

/// The iterator `ty` is: a `&mut` of an iterator of the runtime's is the iterator object.
fn held_iterator(ty: &Type) -> &Type {
    match ty {
        Type::Reference {
            mutable: true,
            pointee,
        } if crate::types::mutable_reference_is_object(pointee) => pointee,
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
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => ty,
    }
}
