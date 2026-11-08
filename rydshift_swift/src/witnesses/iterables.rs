//! The witnesses of the standard library's impls of `IntoIterator`, `FromIterator`,
//! `DoubleEndedIterator`, `ExactSizeIterator`, `Sum`, `Product` and `Extend`: the runtime's, by
//! the collection, the iterator or the number they are of. Generic code hands no drop of an item
//! to a witness of the runtime's, so one of items with a destructor is refused.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::gathered::Table;
use super::conversions::Library;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::yielded;

mod gathered;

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

    /// The witness of the standard library's `IntoIterator` that `proof` selects: an iterator is
    /// its own, a vector, an array or an option gives up what it holds, and a channel's receiver
    /// gives what is sent.
    pub(super) fn witness_into_iterator(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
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
                runtime_type(Runtime::Receiver, vec![swift(message)?])
                    .member(name, vec![self.drop_glue_type(message, span)?]),
            );
        }
        let (namespace, element, reads) = match ty {
            Type::Std(StdType::Vec, arguments) if let Some(element) = arguments.first() => {
                (Runtime::Vec, element, true)
            }
            Type::Array { element, .. } => (Runtime::Arrays, element.as_ref(), true),
            Type::Std(StdType::Option, arguments) if let Some(payload) = arguments.first() => {
                (Runtime::Option, payload, false)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                return self.unsupported(
                    Some(span),
                    "the standard library's `IntoIterator` of this type handed on as a witness",
                );
            }
        };
        if self.has_glue(element, span)? {
            if matches!(ty, Type::Std(StdType::Vec, _) | Type::Array { .. }) {
                return Some(runtime_type(namespace, vec![swift(element)?]).member(
                    "IntoIteratorDropping",
                    vec![self.drop_glue_type(element, span)?],
                ));
            }
            return self.unsupported(
                Some(span),
                "the standard library's `IntoIterator` of values with a destructor handed on as a witness",
            );
        }
        // What a vector or an array gives up is read by position where it is `Copy`.
        let name = if reads && self.is_copy(element) {
            "IntoIteratorCopy"
        } else {
            "IntoIterator"
        };
        Some(runtime_type(namespace, vec![swift(element)?]).member(name, Vec::new()))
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
        if self.has_glue(item, span)? {
            return self.unsupported(
                Some(span),
                "the standard library's `FromIterator` of values with a destructor handed on as a witness",
            );
        }
        let vector = |collection: &Type| -> Option<Type> {
            if let Type::Std(StdType::Vec, arguments) = collection {
                arguments.first().cloned()
            } else {
                None
            }
        };
        Some(match &proof.trait_ref.self_ty {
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
                runtime_type(Runtime::Option, vec![swift(held)?])
                    .member("FromIterator", vec![self.held_from_iterator(proof, span)?])
            }
            Type::Std(StdType::Result, parts) if let [held, error] = parts.as_slice() => {
                runtime_type(Runtime::RustResult, vec![swift(held)?, swift(error)?])
                    .member("FromIterator", vec![self.held_from_iterator(proof, span)?])
            }
            Type::Std(StdType::String, _) => {
                let name = match item.peel_references() {
                    Type::Char => "FromChars",
                    Type::Str => "FromStrs",
                    Type::Std(StdType::String, _) => "FromStrings",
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
                    | Type::Host(_) => return unsupported(),
                };
                runtime_type(Runtime::RustString, Vec::new()).member(name, Vec::new())
            }
            Type::Std(StdType::VecDeque, _) => self
                .swift_type(&proof.trait_ref.self_ty, Some(span))?
                .member("FromIterator", vec![self.table_items_kind(proof, span)?]),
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
            Type::Unit
            | Type::Never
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
            proof.trait_ref.arguments.first(),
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
        let gathered = Proof {
            trait_ref: TraitRef {
                trait_id: TraitId::Std(StdTrait::FromIterator),
                self_ty: held.clone(),
                arguments: vec![item.clone()],
            },
            source: proof.source.clone(),
            type_arguments: Vec::new(),
            const_arguments: Vec::new(),
            nested: proof.nested.clone(),
            supertraits: Vec::new(),
            layouts: proof.layouts,
            eq: proof.eq,
            trusted: proof.trusted,
        };
        self.witness_type(&gathered, span)
    }

    /// The witness of the standard library's `DoubleEndedIterator` of `ty`: a standard iterator,
    /// stepped from the back as the class it is.
    pub(super) fn double_ended_witness(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let Some(item) = yielded(ty) else {
            return self.unsupported(
                Some(span),
                "the standard library's `DoubleEndedIterator` of this type handed on as a witness",
            );
        };
        Some(runtime_type(
            Runtime::BackIteratingAs,
            vec![
                self.swift_type(&item, Some(span))?,
                self.swift_type(ty, Some(span))?,
            ],
        ))
    }

    /// The witness of the standard library's `ExactSizeIterator` of `ty`: a standard iterator,
    /// asked its length as the class it is.
    pub(super) fn exact_size_witness(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let Some(item) = yielded(ty) else {
            return self.unsupported(
                Some(span),
                "the standard library's `ExactSizeIterator` of this type handed on as a witness",
            );
        };
        Some(runtime_type(
            Runtime::ExactIteratingAs,
            vec![
                self.swift_type(&item, Some(span))?,
                self.swift_type(ty, Some(span))?,
            ],
        ))
    }

    /// The witness of the standard library's `Extend` that `proof` selects: a vector's, of its
    /// elements or of borrows of `Copy` ones, which Swift holds as the elements.
    pub(super) fn extend_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let taken = self.library_argument(proof, span)?;
        let element = match &proof.trait_ref.self_ty {
            Type::Std(StdType::Vec, arguments) => arguments
                .first()
                .filter(|element| *element == taken || taken.peel_references() == *element),
            Type::Unit
            | Type::Never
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
            | Type::Host(_) => None,
        };
        let Some(element) = element else {
            return self.unsupported(
                Some(span),
                "the standard library's `Extend` of this type handed on as a witness",
            );
        };
        if self.has_glue(element, span)? {
            return self.unsupported(
                Some(span),
                "the standard library's `Extend` of values with a destructor handed on as a witness",
            );
        }
        Some(
            runtime_type(Runtime::Vec, vec![self.swift_type(element, Some(span))?])
                .member("Extend", Vec::new()),
        )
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
                return self.unsupported(
                    Some(span),
                    &format!(
                        "the standard library's `{library:?}` of this type handed on as a witness"
                    ),
                );
            }
        };
        let operator = self.operator_witness(op, ty, None, span)?;
        Some(runtime_type(accumulation, vec![operator]))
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
