//! The witnesses of hash maps and sets, and of the states that make their hashers: each the
//! runtime's, at the witnesses of what its impl is bounded by, found by trait and type.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// What a witness of a hashed collection is given: the witness `proof` nests for each part.
struct Parts<'proof> {
    proof: &'proof Proof,
    arguments: &'proof [Type],
    span: SpanId,
}

impl SwiftCodegen<'_> {
    /// The witness of the nested proof of `trait_id` for `ty` of `proof`.
    pub(super) fn nested_witness(
        &self,
        proof: &Proof,
        trait_id: StdTrait,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(nested) = proof.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(trait_id) && nested.trait_ref.self_ty == *ty
        }) else {
            self.error(
                span,
                "rydshift: an impl of a collection without the impl its bound selects",
            );
            return None;
        };
        self.witness_type(nested, span)
    }

    /// The witness of `trait_id` for the part at `index` of what `parts` is of.
    fn part_witness(
        &self,
        parts: &Parts<'_>,
        trait_id: StdTrait,
        index: usize,
    ) -> Option<SwiftType> {
        let Some(part) = parts.arguments.get(index) else {
            self.error(parts.span, "rydshift: a collection without its parameters");
            return None;
        };
        self.nested_witness(parts.proof, trait_id, part, parts.span)
    }

    fn unsupported_witness(&self, witnessed: Witnessed, span: SpanId) -> Option<SwiftType> {
        self.unsupported(
            Some(span),
            &format!("the standard library's `{}` of this type", witnessed.name()),
        )
    }

    /// The witness of `witnessed` for `ty`, a hash map.
    pub(super) fn map_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let parts = Parts {
            proof,
            arguments,
            span,
        };
        let witnesses = match witnessed {
            Witnessed::Format(FmtTrait::Debug) => {
                let debug = StdTrait::Fmt(FmtTrait::Debug);
                vec![
                    self.part_witness(&parts, debug, 0)?,
                    self.part_witness(&parts, debug, 1)?,
                ]
            }
            Witnessed::PartialEq => vec![self.part_witness(&parts, StdTrait::PartialEq, 1)?],
            Witnessed::Clone => vec![
                self.part_witness(&parts, StdTrait::Clone, 0)?,
                self.part_witness(&parts, StdTrait::Clone, 1)?,
                self.part_witness(&parts, StdTrait::Clone, 2)?,
            ],
            Witnessed::Format(_)
            | Witnessed::Copy
            | Witnessed::PartialOrd
            | Witnessed::Ord
            | Witnessed::Hash
            | Witnessed::Hasher => return self.unsupported_witness(witnessed, span),
        };
        Some(
            self.swift_type(ty, Some(span))?
                .member(witnessed.name(), witnesses),
        )
    }

    /// The witness of `witnessed` for `ty`, a hash set.
    pub(super) fn set_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let parts = Parts {
            proof,
            arguments,
            span,
        };
        let witnesses = match witnessed {
            Witnessed::Format(FmtTrait::Debug) => {
                vec![self.part_witness(&parts, StdTrait::Fmt(FmtTrait::Debug), 0)?]
            }
            // A set asks the other whether it holds each of its values.
            Witnessed::PartialEq => Vec::new(),
            Witnessed::Clone => vec![
                self.part_witness(&parts, StdTrait::Clone, 0)?,
                self.part_witness(&parts, StdTrait::Clone, 1)?,
            ],
            Witnessed::Format(_)
            | Witnessed::Copy
            | Witnessed::PartialOrd
            | Witnessed::Ord
            | Witnessed::Hash
            | Witnessed::Hasher => return self.unsupported_witness(witnessed, span),
        };
        Some(
            self.swift_type(ty, Some(span))?
                .member(witnessed.name(), witnesses),
        )
    }

    /// The witness of `witnessed` for `ty`, a map of the tree.
    pub(super) fn tree_map_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let parts = Parts {
            proof,
            arguments,
            span,
        };
        let both = |trait_id: StdTrait| -> Option<Vec<SwiftType>> {
            Some(vec![
                self.part_witness(&parts, trait_id, 0)?,
                self.part_witness(&parts, trait_id, 1)?,
            ])
        };
        let witnesses = match witnessed {
            Witnessed::Format(FmtTrait::Debug) => both(StdTrait::Fmt(FmtTrait::Debug))?,
            Witnessed::PartialEq => both(StdTrait::PartialEq)?,
            Witnessed::PartialOrd => both(StdTrait::PartialOrd)?,
            Witnessed::Ord => both(StdTrait::Ord)?,
            Witnessed::Hash => both(StdTrait::Hash)?,
            Witnessed::Clone => both(StdTrait::Clone)?,
            Witnessed::Format(_) | Witnessed::Copy | Witnessed::Hasher => {
                return self.unsupported_witness(witnessed, span);
            }
        };
        Some(
            self.swift_type(ty, Some(span))?
                .member(witnessed.name(), witnesses),
        )
    }

    /// The witness of `witnessed` for `ty`, a set of the tree or a binary heap, whose impls are
    /// at the witness of what it holds.
    pub(super) fn element_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let parts = Parts {
            proof,
            arguments,
            span,
        };
        let heap = matches!(ty, Type::Std(StdType::BinaryHeap, _));
        // A heap's clone is its vector's, which drops the clones made where one panics, and a
        // witness, a type, cannot carry the drop.
        if heap && matches!(witnessed, Witnessed::Clone) && self.has_glue(ty, span)? {
            return self.unsupported(Some(span), "a clone of a heap of values with a destructor");
        }
        let trait_id = match witnessed {
            Witnessed::Format(FmtTrait::Debug) => StdTrait::Fmt(FmtTrait::Debug),
            Witnessed::Clone => StdTrait::Clone,
            Witnessed::PartialEq if !heap => StdTrait::PartialEq,
            Witnessed::PartialOrd if !heap => StdTrait::PartialOrd,
            Witnessed::Ord if !heap => StdTrait::Ord,
            Witnessed::Hash if !heap => StdTrait::Hash,
            Witnessed::Format(_)
            | Witnessed::Copy
            | Witnessed::PartialEq
            | Witnessed::PartialOrd
            | Witnessed::Ord
            | Witnessed::Hash
            | Witnessed::Hasher => return self.unsupported_witness(witnessed, span),
        };
        let element = self.part_witness(&parts, trait_id, 0)?;
        Some(
            self.swift_type(ty, Some(span))?
                .member(witnessed.name(), vec![element]),
        )
    }

    /// The witness of `Default` for `ty`, a map or a set of the tree: an empty one, made with
    /// how its keys order. A tree is made with the drops of what it holds, which a witness, a
    /// type, cannot carry.
    pub(super) fn tree_default_witness(
        &self,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        if self.has_glue(ty, span)? {
            return self.unsupported(
                Some(span),
                "the standard library's `Default` of a tree that holds values with a destructor",
            );
        }
        let parts = Parts {
            proof,
            arguments,
            span,
        };
        let ordered = self.part_witness(&parts, StdTrait::Ord, 0)?;
        Some(
            self.swift_type(ty, Some(span))?
                .member("Default", vec![ordered]),
        )
    }

    /// The witness of `witnessed` for `ty`, `RandomState` or `BuildHasherDefault`, which hold
    /// nothing a clone copies.
    pub(super) fn state_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        match witnessed {
            Witnessed::Clone => Some(self.swift_type(ty, Some(span))?.member("Clone", Vec::new())),
            Witnessed::Format(_)
            | Witnessed::Copy
            | Witnessed::PartialEq
            | Witnessed::PartialOrd
            | Witnessed::Ord
            | Witnessed::Hash
            | Witnessed::Hasher => self.unsupported_witness(witnessed, span),
        }
    }

    /// The witness of `BuildHasher` for `ty`: `RandomState`'s, or `BuildHasherDefault<H>`'s,
    /// which makes each hasher by `H`'s `Default` and hashes by its `Hasher`.
    pub(super) fn build_hasher_witness(
        &self,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let unsupported = || {
            self.unsupported(
                Some(span),
                "the standard library's `BuildHasher` of this type",
            )
        };
        match ty {
            Type::Std(StdType::RandomState, _) => Some(
                runtime_type(Runtime::RandomState, Vec::new()).member("BuildHasher", Vec::new()),
            ),
            Type::Std(StdType::BuildHasherDefault, arguments) => {
                let Some(hasher) = arguments.first() else {
                    self.error(span, "rydshift: a `BuildHasherDefault` without its hasher");
                    return None;
                };
                let hashing = self.nested_witness(proof, StdTrait::Hasher, hasher, span)?;
                let making = self.nested_witness(proof, StdTrait::Default, hasher, span)?;
                Some(
                    self.swift_type(ty, Some(span))?
                        .member("BuildHasher", vec![hashing, making]),
                )
            }
            Type::Std(other, _) => self.unsupported(
                Some(span),
                &format!("the standard library's `BuildHasher` of `{other:?}`"),
            ),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => unsupported(),
        }
    }
}
