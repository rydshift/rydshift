//! The witnesses of the standard library's `IntoIterator`: an iterator is its own, a collection
//! gives up what it holds, a shared borrow of one gives the iterator its `iter` makes, and a
//! channel's receiver gives what is sent.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{Concurrency, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::iterators::yielded;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `IntoIterator` that `proof` selects: an iterator is
    /// its own, a vector, an array or an option gives up what it holds, and a channel's receiver
    /// gives what is sent.
    pub(in crate::witnesses) fn witness_into_iterator(
        &self,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let ty = &proof.trait_ref.self_ty;
        let swift = |part: &Type| self.swift_type(part, Some(span));
        if let Some(item) = yielded(ty) {
            let stepping = self.standard_iterator_witness(ty, &item, span)?;
            return Some(runtime_type(Runtime::Iterable, vec![stepping]));
        }
        // Any other iterator is stepped by the impl its proof is handed.
        if let Some(made) = proof.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && nested.trait_ref.self_ty == *ty
        }) {
            // What `into_iter` makes, which generic code that owns one drops by its glue.
            return Some(runtime_type(
                Runtime::GluedIterable,
                vec![
                    self.witness_type(made, span)?,
                    self.drop_glue_type(ty, span)?,
                ],
            ));
        }
        // A receiver gives what `recv` gives until every sender is gone, by its own iterator
        // where it is given up, which drops it, and by one that borrows it otherwise; the glue of
        // a message drops those the standard library drops.
        if let Some((name, message)) = received(ty) {
            return Some(
                runtime_type(
                    Runtime::Concurrency(Concurrency::Receiver),
                    vec![swift(message)?],
                )
                .member(name, vec![self.drop_glue_type(message, span)?]),
            );
        }
        match ty {
            Type::Std(StdType::BTreeMap | StdType::BTreeSet, _) => {
                return Some(
                    self.swift_type(ty, Some(span))?
                        .member("IntoIterator", Vec::new()),
                );
            }
            Type::Std(StdType::BinaryHeap, arguments) if let Some(element) = arguments.first() => {
                return Some(
                    self.swift_type(ty, Some(span))?
                        .member("IntoIterator", vec![self.drop_glue_type(element, span)?]),
                );
            }
            Type::Std(StdType::HashSet, arguments)
                if let [element, state] = arguments.as_slice() =>
            {
                return Some(self.swift_type(ty, Some(span))?.member(
                    "IntoIterator",
                    vec![
                        self.drop_glue_type(element, span)?,
                        self.drop_glue_type(state, span)?,
                    ],
                ));
            }
            Type::Std(StdType::HashMap, arguments)
                if let [key, value, state] = arguments.as_slice() =>
            {
                return Some(self.swift_type(ty, Some(span))?.member(
                    "IntoIterator",
                    vec![
                        self.drop_glue_type(key, span)?,
                        self.drop_glue_type(value, span)?,
                        self.drop_glue_type(state, span)?,
                    ],
                ));
            }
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
            | Type::Host(_) => {}
        }
        if let Type::Reference {
            mutable: false,
            pointee,
        } = ty
        {
            return self.shared_into_iterator(pointee, span);
        }
        if let Type::Reference {
            mutable: true,
            pointee,
        } = ty
        {
            return self.mutable_into_iterator(pointee, span);
        }
        let (namespace, element, reads) = match ty {
            Type::Std(StdType::Vec, arguments) if let Some(element) = arguments.first() => {
                (Runtime::Vec, element, true)
            }
            Type::Array { element, .. } => (Runtime::Arrays, element.as_ref(), true),
            Type::Std(StdType::Option, arguments) if let Some(payload) = arguments.first() => {
                (Runtime::Option, payload, false)
            }
            Type::Std(StdType::Result, arguments)
                if let [payload, failure] = arguments.as_slice() =>
            {
                return Some(
                    runtime_type(Runtime::RustResult, vec![swift(payload)?, swift(failure)?])
                        .member(
                            "IntoIterator",
                            vec![
                                self.drop_glue_type(payload, span)?,
                                self.drop_glue_type(failure, span)?,
                            ],
                        ),
                );
            }
            Type::Std(StdType::Box, arguments)
                if let Some(Type::Slice(element)) = arguments.first() =>
            {
                return Some(self.swift_type(ty, Some(span))?.member(
                    "SliceIntoIterator",
                    vec![swift(element)?, self.drop_glue_type(element, span)?],
                ));
            }
            Type::Std(StdType::VecDeque, arguments) if let Some(element) = arguments.first() => {
                (Runtime::VecDeque, element, false)
            }
            Type::Std(StdType::LinkedList, arguments) if let Some(element) = arguments.first() => {
                (Runtime::LinkedList, element, false)
            }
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
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                // Every other type the standard library makes iterable is none the driver models.
                self.error(
                    span,
                    "rydshift: the standard library's `IntoIterator` of a type the driver models none of",
                );
                return None;
            }
        };
        if self.has_glue(element, span)? {
            return Some(runtime_type(namespace, vec![swift(element)?]).member(
                "IntoIteratorDropping",
                vec![self.drop_glue_type(element, span)?],
            ));
        }
        // What a vector or an array gives up is read by position where it is `Copy`.
        let name = if reads && self.is_copy(element) {
            "IntoIteratorCopy"
        } else {
            "IntoIterator"
        };
        Some(runtime_type(namespace, vec![swift(element)?]).member(name, Vec::new()))
    }

    /// The witness of the standard library's `IntoIterator` of a shared borrow of `collection`:
    /// the iterator its `iter` makes.
    fn shared_into_iterator(&self, collection: &Type, span: SpanId) -> Option<SwiftType> {
        let swift = |part: &Type| self.swift_type(part, Some(span));
        let namespace = match collection {
            Type::Std(
                StdType::Vec
                | StdType::VecDeque
                | StdType::LinkedList
                | StdType::BinaryHeap
                | StdType::BTreeSet
                | StdType::HashSet
                | StdType::BTreeMap
                | StdType::HashMap,
                _,
            ) => swift(collection)?,
            Type::Array { element, .. } => runtime_type(Runtime::Arrays, vec![swift(element)?]),
            Type::Slice(element) => runtime_type(Runtime::Slices, vec![swift(element)?]),
            Type::Std(StdType::Option, arguments) if let Some(payload) = arguments.first() => {
                runtime_type(Runtime::Option, vec![swift(payload)?])
            }
            Type::Std(StdType::Result, arguments)
                if let [payload, failure] = arguments.as_slice() =>
            {
                return Some(
                    runtime_type(Runtime::RustResult, vec![swift(payload)?, swift(failure)?])
                        .member("IntoIteratorShared", Vec::new()),
                );
            }
            Type::Std(StdType::Box, arguments)
                if let Some(Type::Slice(element)) = arguments.first() =>
            {
                return Some(
                    self.swift_type(collection, Some(span))?
                        .member("SliceIntoIteratorShared", vec![swift(element)?]),
                );
            }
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
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                // Every other type the standard library makes iterable is none the driver models.
                self.error(
                    span,
                    "rydshift: the standard library's `IntoIterator` of a type the driver models none of",
                );
                return None;
            }
        };
        Some(namespace.member("IntoIteratorShared", Vec::new()))
    }

    /// The witness of the standard library's `IntoIterator` of a mutable borrow of `collection`:
    /// the iterator its `iter_mut` makes.
    fn mutable_into_iterator(&self, collection: &Type, span: SpanId) -> Option<SwiftType> {
        let swift = |part: &Type| self.swift_type(part, Some(span));
        let namespace = match collection {
            Type::Std(
                StdType::Vec
                | StdType::VecDeque
                | StdType::LinkedList
                | StdType::BTreeMap
                | StdType::HashMap,
                _,
            ) => swift(collection)?,
            Type::Array { element, .. } => runtime_type(Runtime::Arrays, vec![swift(element)?]),
            Type::Slice(element) => runtime_type(Runtime::Slices, vec![swift(element)?]),
            Type::Std(StdType::Option, arguments) if let Some(payload) = arguments.first() => {
                runtime_type(Runtime::Option, vec![swift(payload)?])
            }
            Type::Std(StdType::Result, arguments)
                if let [payload, failure] = arguments.as_slice() =>
            {
                runtime_type(Runtime::RustResult, vec![swift(payload)?, swift(failure)?])
            }
            Type::Std(StdType::Box, arguments)
                if let Some(Type::Slice(element)) = arguments.first() =>
            {
                return Some(
                    swift(collection)?.member("SliceIntoIteratorMut", vec![swift(element)?]),
                );
            }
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
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                // Every other type the standard library makes iterable is none the driver models.
                self.error(
                    span,
                    "rydshift: the standard library's `IntoIterator` of a type the driver models none of",
                );
                return None;
            }
        };
        Some(namespace.member("IntoIteratorMut", Vec::new()))
    }
}

/// The member of the runtime's `Receiver` that is the `IntoIterator` of `ty`, and the type of the
/// receiver's messages, where `ty` is a receiver or a shared borrow of one.
fn received(ty: &Type) -> Option<(&'static str, &Type)> {
    let (name, receiver) = if let Type::Reference {
        mutable: false,
        pointee,
    } = ty
    {
        ("IntoIteratorShared", pointee.as_ref())
    } else {
        ("IntoIterator", ty)
    };
    if let Type::Std(StdType::Receiver, parts) = receiver {
        parts.first().map(|message| (name, message))
    } else {
        None
    }
}
