//! The witness of the impl a proof selects: the Swift type whose static functions are the
//! impl's methods. An impl of the crate's is the witness generated for it, and one of the standard
//! library's the runtime's; a generic one is at the types and the witnesses of what it is generic
//! over, which the proof's type arguments and nested proofs select.

pub(crate) mod associated;
mod atomics;
mod c_strs;
pub(crate) mod calls;
mod collections;
mod conversion_members;
mod conversions;
mod defaults;
mod env;
mod fmt_writes;
mod forwarded;
mod fs;
mod identity;
mod impls;
mod iterables;
mod iterator_defaults;
mod iterators;
pub(crate) mod names;
pub(crate) mod operators;
pub(crate) mod owning;
mod owning_boxes;
mod paths;
mod places;
mod primitives;
mod projection_drops;
mod ranges;
mod readers;
mod requirements;
mod shared;
mod slice_index;
mod standard;
mod termination;
mod tries;
mod values;
mod views;
mod writers;

use rydshift_ir::call::{
    ConstArgument, EqCapability, Proof, ProofSource, TraitId, TrustedCapability,
};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use conversions::Library;

use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

/// A trait of the standard library that has a witness in the runtime.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Witnessed {
    Format(FmtTrait),
    Clone,
    Copy,
    PartialEq,
    PartialOrd,
    Ord,
    Hash,
    Hasher,
}

impl Witnessed {
    pub(crate) fn of(trait_id: TraitId) -> Option<Witnessed> {
        match trait_id {
            TraitId::Std(StdTrait::Fmt(format)) => Some(Witnessed::Format(format)),
            TraitId::Std(StdTrait::Clone) => Some(Witnessed::Clone),
            TraitId::Std(StdTrait::Copy) => Some(Witnessed::Copy),
            TraitId::Std(StdTrait::PartialEq) => Some(Witnessed::PartialEq),
            TraitId::Std(StdTrait::PartialOrd) => Some(Witnessed::PartialOrd),
            TraitId::Std(StdTrait::Ord) => Some(Witnessed::Ord),
            TraitId::Std(StdTrait::Hash) => Some(Witnessed::Hash),
            TraitId::Std(StdTrait::Hasher) => Some(Witnessed::Hasher),
            TraitId::Std(_) | TraitId::User(_) => None,
        }
    }

    /// The name of the witness in the namespace of the type it is of.
    pub(super) fn name(self) -> &'static str {
        match self {
            Witnessed::Format(FmtTrait::Display) => "Display",
            Witnessed::Format(FmtTrait::Debug) => "Debug",
            Witnessed::Format(FmtTrait::Octal) => "Octal",
            Witnessed::Format(FmtTrait::LowerHex) => "LowerHex",
            Witnessed::Format(FmtTrait::UpperHex) => "UpperHex",
            Witnessed::Format(FmtTrait::Binary) => "Binary",
            Witnessed::Format(FmtTrait::LowerExp) => "LowerExp",
            Witnessed::Format(FmtTrait::UpperExp) => "UpperExp",
            Witnessed::Format(FmtTrait::Pointer) => "Pointer",
            Witnessed::Clone => "Clone",
            Witnessed::Copy => "Copy",
            Witnessed::PartialEq => "PartialEq",
            Witnessed::PartialOrd => "PartialOrd",
            Witnessed::Ord => "Ord",
            Witnessed::Hash => "Hash",
            Witnessed::Hasher => "Hasher",
        }
    }
}

/// What the witness of an impl of the crate's is named at: the impl's type arguments, the proofs
/// of its bounds and its const arguments, each the impl's first.
pub(crate) struct Instantiated<'held> {
    pub(crate) types: &'held [Type],
    pub(crate) proofs: &'held [Proof],
    pub(crate) consts: &'held [ConstArgument],
    /// The type the impl is named for, which gives what its witness is handed for the
    /// projections it holds: none where the code that names it has none.
    pub(crate) self_type: Option<&'held Type>,
}

/// The runtime's declaration `runtime` as a type with `arguments`.
pub(super) fn runtime_type(runtime: Runtime, arguments: Vec<SwiftType>) -> SwiftType {
    SwiftType::Named {
        path: vec![MODULE.to_owned(), runtime.as_str().to_owned()],
        arguments,
    }
}

impl SwiftCodegen<'_> {
    /// The witness of the impl `proof` selects.
    pub(crate) fn witness_type(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        // A buffer of vectored io is written, cloned and copied as the byte slice it views.
        if matches!(proof.source, ProofSource::Standard)
            && matches!(
                proof.trait_ref.self_ty,
                Type::Std(StdType::IoSlice | StdType::IoSliceMut, _)
            )
            && matches!(
                proof.trait_ref.trait_id,
                TraitId::Std(StdTrait::Fmt(FmtTrait::Debug) | StdTrait::Clone | StdTrait::Copy)
            )
        {
            return self.witness_type(&views::viewed_bytes(proof.trait_ref.trait_id), span);
        }
        // Text, paths and C strings are the runtime's vector of their bytes, whose witnesses are
        // its own, as the environment's errors' and the file system's types' are.
        let path_witness = if matches!(proof.source, ProofSource::Standard) {
            self.c_str_witness(proof)
                .or_else(|| self.path_witness(proof, span))
                .or_else(|| self.env_witness(proof).map(Some))
                .or_else(|| self.fs_witness(proof).map(Some))
        } else {
            None
        };
        let mut witness = match path_witness {
            Some(witness) => witness?,
            None => self.unmarked_witness_type(proof, span)?,
        };
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq)
            && proof.eq == EqCapability::Yes
        {
            witness = runtime_type(Runtime::EqPartialEq, vec![witness]);
        }
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            && proof.trusted == TrustedCapability::Yes
        {
            witness = runtime_type(Runtime::TrustedDebug, vec![witness]);
        }
        Some(witness)
    }

    fn unmarked_witness_type(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        match &proof.source {
            ProofSource::Local(implementation) => {
                let Some(implementation) = self.context.index.implementation(*implementation)
                else {
                    self.error(span, "rydshift: a trait impl the crate does not have");
                    return None;
                };
                let layouts = self.witness_layouts(implementation.symbol, proof.layouts, span)?;
                self.laid_witness(
                    implementation,
                    Instantiated {
                        types: &proof.type_arguments,
                        proofs: &proof.nested,
                        consts: &proof.const_arguments,
                        self_type: Some(&proof.trait_ref.self_ty),
                    },
                    layouts,
                    span,
                )
            }
            // A range of what the runtime steps, handed to generic code that holds it as its ends.
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                    && let Some(valued) = self.valued_range_iterator(proof, span) =>
            {
                valued
            }
            // A standard iterator is stepped by its own `next`.
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                    && let Some(item) =
                        types::yielded(proof.trait_ref.self_ty.peel_references()) =>
            {
                let iterator = proof.trait_ref.self_ty.peel_references();
                // One behind a `&mut` is Rust's `impl Iterator for &mut I`, whose consumers leave
                // it to its owner.
                if matches!(
                    proof.trait_ref.self_ty,
                    Type::Reference { mutable: true, .. }
                ) {
                    Some(runtime_type(
                        Runtime::IteratingThrough,
                        vec![
                            self.swift_type(&item, Some(span))?,
                            self.swift_type(iterator, Some(span))?,
                        ],
                    ))
                } else {
                    self.standard_iterator_witness(iterator, &item, span)
                }
            }
            // A box or a `&mut` is an iterator by the impl of what it reaches.
            ProofSource::Standard if let Some(inner) = forwarded::forwarding_iterator(proof) => {
                self.forwarding_iterator_witness(proof, inner, span)
            }
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Default) =>
            {
                self.default_witness(&proof.trait_ref.self_ty, proof, span)
            }
            ProofSource::Standard
                if let TraitId::Std(StdTrait::Binary(op)) = proof.trait_ref.trait_id =>
            {
                if matches!(
                    proof.trait_ref.self_ty.peel_references(),
                    Type::Std(StdType::HashSet | StdType::BTreeSet, _)
                ) {
                    return self.set_operator_witness(op, &proof.trait_ref.self_ty, proof, span);
                }
                self.operator_witness_decided(
                    op,
                    &proof.trait_ref.self_ty,
                    proof.trait_ref.arguments.first(),
                    proof.overflow,
                    span,
                )
            }
            ProofSource::Standard
                if let TraitId::Std(StdTrait::Assign(op)) = proof.trait_ref.trait_id =>
            {
                self.assign_witness_decided(
                    op,
                    &proof.trait_ref.self_ty,
                    proof.trait_ref.arguments.first(),
                    proof.overflow,
                    span,
                )
            }
            ProofSource::Standard
                if let TraitId::Std(StdTrait::Unary(op)) = proof.trait_ref.trait_id =>
            {
                self.unary_witness_decided(op, &proof.trait_ref.self_ty, proof.overflow, span)
            }
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Termination) =>
            {
                self.termination_witness(proof, span)
            }
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher) =>
            {
                self.build_hasher_witness(&proof.trait_ref.self_ty, proof, span)
            }
            // `future::ready`'s future is the runtime's, polled by its own `poll`.
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                    && let Some(output) =
                        types::runtime_future_output(&proof.trait_ref.self_ty) =>
            {
                Some(Runtime::Polled.ty(vec![self.swift_type(output, Some(span))?]))
            }
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                    && matches!(
                        proof.trait_ref.self_ty,
                        Type::Std(StdType::AssertUnwindSafe, _)
                    ) =>
            {
                let Some(held) = proof.nested.first() else {
                    self.error(
                        span,
                        "rydshift: an `AssertUnwindSafe` future without its held future's impl",
                    );
                    return None;
                };
                Some(
                    self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                        .member("Future", vec![self.witness_type(held, span)?]),
                )
            }
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::IoWrite) =>
            {
                self.io_write_witness(proof, span)
            }
            ProofSource::Standard
                if let Some(reading) = readers::ReadTrait::of(proof.trait_ref.trait_id) =>
            {
                self.reading_witness(reading, proof, span)
            }
            ProofSource::Standard if let Some(library) = Library::of(proof.trait_ref.trait_id) => {
                self.library_witness(library, proof, span)
            }
            ProofSource::Standard
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::FmtWrite) =>
            {
                self.fmt_write_witness(proof, span)
            }
            ProofSource::Standard => {
                let Some(witnessed) = Witnessed::of(proof.trait_ref.trait_id) else {
                    return self.unsupported(
                        Some(span),
                        &format!(
                            "the standard library's impl of `{:?}`",
                            proof.trait_ref.trait_id
                        ),
                    );
                };
                // A vector's `Clone` drops what it cloned as a later clone panics.
                if witnessed == Witnessed::Clone
                    && let Type::Std(StdType::Vec, arguments) = &proof.trait_ref.self_ty
                    && let Some(element) = arguments.first()
                    && self.has_glue(element, span)?
                {
                    let Some(cloning) = proof.nested.first() else {
                        self.error(span, "rydshift: a vector's Clone proof lacks its element's");
                        return None;
                    };
                    return Some(
                        self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                            .member(
                                "CloneDropping",
                                vec![
                                    self.witness_type(cloning, span)?,
                                    self.drop_glue_type(element, span)?,
                                ],
                            ),
                    );
                }
                // A boxed slice's `Clone` is `to_vec` of its elements, boxed.
                if witnessed == Witnessed::Clone
                    && let Type::Std(StdType::Box, arguments) = &proof.trait_ref.self_ty
                    && let Some(Type::Slice(element)) = arguments.first()
                {
                    let Some(cloning) = proof.nested.first() else {
                        self.error(
                            span,
                            "rydshift: a boxed slice's Clone proof lacks its element's",
                        );
                        return None;
                    };
                    let boxed = self.swift_type(&proof.trait_ref.self_ty, Some(span))?;
                    let cloning = self.witness_type(cloning, span)?;
                    return Some(if self.has_glue(element, span)? {
                        boxed.member(
                            "SliceCloneDropping",
                            vec![cloning, self.drop_glue_type(element, span)?],
                        )
                    } else {
                        boxed.member("SliceClone", vec![cloning])
                    });
                }
                self.standard_witness(witnessed, &proof.trait_ref.self_ty, proof, span)
            }
            ProofSource::EnclosingBound { index, supertraits } => {
                self.enclosing_witness(*index, supertraits, span)
            }
            // A record of a type generic over parameters of its own is made of their records,
            // which no protocol's associated type can be.
            ProofSource::AssociatedTypeBound { own, .. } if own.iter().any(Option::is_some) => {
                self.error(
                    span,
                    "rydshift: an associated type generic over parameters of its own, reached through a type parameter, which a Swift protocol cannot declare",
                );
                None
            }
            ProofSource::AssociatedTypeBound {
                source,
                associated,
                bound_index,
                supertraits,
                own: _,
            } => self.associated_bound_witness(source, associated, *bound_index, supertraits, span),
            // An async block's future, one of what Swift awaits and a `dyn Future` are the
            // runtime's, polled by its own `poll`.
            ProofSource::Builtin | ProofSource::Vtable { .. }
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                    && let Some(output) =
                        types::runtime_future_output(&proof.trait_ref.self_ty) =>
            {
                Some(Runtime::Polled.ty(vec![self.swift_type(output, Some(span))?]))
            }
            ProofSource::Builtin => {
                // The compiler's own `Clone` and `Copy` of a closure or a function are the
                // closure's, and both of `!` are the value itself.
                let witnessed = Witnessed::of(proof.trait_ref.trait_id);
                if let Some(kind @ (Witnessed::Clone | Witnessed::Copy)) = witnessed
                    && matches!(proof.trait_ref.self_ty, Type::Function { .. })
                {
                    return self.closure_clone_witness(
                        kind,
                        &proof.trait_ref.self_ty,
                        false,
                        owning::Held::AsItself,
                        span,
                    );
                }
                if matches!(
                    (witnessed, &proof.trait_ref.self_ty),
                    (Some(Witnessed::Clone | Witnessed::Copy), Type::Never)
                ) {
                    return Some(runtime_type(
                        Runtime::Copied,
                        vec![self.swift_type(&proof.trait_ref.self_ty, Some(span))?],
                    ));
                }
                // The compiler's own `Clone` and `Copy` of a product are those of its fields,
                // and the unit's the runtime's.
                if let Some(witnessed @ (Witnessed::Clone | Witnessed::Copy)) =
                    Witnessed::of(proof.trait_ref.trait_id)
                    && matches!(
                        proof.trait_ref.self_ty,
                        Type::Tuple(_) | Type::Array { .. } | Type::Unit
                    )
                {
                    return self.standard_witness(witnessed, &proof.trait_ref.self_ty, proof, span);
                }
                self.unsupported(
                    Some(span),
                    &format!(
                        "the compiler's own impl of `{:?}` of this type",
                        proof.trait_ref.trait_id
                    ),
                )
            }
            // A `dyn Iterator` is the runtime's iterator of its items, which is its own impl of
            // each iterator trait.
            ProofSource::Vtable { .. }
                if let Some(item) = types::yielded(&proof.trait_ref.self_ty)
                    && let TraitId::Std(
                        library @ (StdTrait::Iterator
                        | StdTrait::DoubleEndedIterator
                        | StdTrait::ExactSizeIterator),
                    ) = proof.trait_ref.trait_id =>
            {
                if library == StdTrait::DoubleEndedIterator {
                    self.double_ended_witness(proof, span)
                } else if library == StdTrait::ExactSizeIterator {
                    self.exact_size_witness(proof, span)
                } else {
                    self.standard_iterator_witness(&proof.trait_ref.self_ty, &item, span)
                }
            }
            // A trait object is its own impl, of its trait and of what its vtable formats.
            ProofSource::Vtable { .. } => self.object_witness(proof, span),
            // `PhantomData`'s `Debug` writes the name of the type it marks, which a type gives.
            ProofSource::TypeName(name) => Some(
                Runtime::PhantomData
                    .ty(Vec::new())
                    .member("Debug", vec![self.type_name_witness(name)]),
            ),
            ProofSource::HandedTypeName(site) => Some(
                Runtime::PhantomData
                    .ty(Vec::new())
                    .member("Debug", vec![self.handed_layout_kind(*site, span)?]),
            ),
            ProofSource::TypeIdentity(identity) => {
                self.any_witness(&proof.trait_ref.self_ty, *identity, span)
            }
            // Generic code names the identity of the type its callers hand it.
            ProofSource::HandedTypeIdentity(site) => Some(runtime_type(
                Runtime::Identified,
                vec![
                    self.swift_type(&proof.trait_ref.self_ty, Some(span))?,
                    self.handed_layout_kind(*site, span)?,
                ],
            )),
            // A `Zip` of iterators Rust does not read mid-iteration writes its name alone.
            ProofSource::OpaqueZip => Some(
                self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                    .member("OpaqueDebug", Vec::new()),
            ),
        }
    }
}
