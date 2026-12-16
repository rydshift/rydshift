//! The codecs of the standard library's collections, ranges and wrappers. A collection that finds
//! its keys by the program's code is made again with the witnesses of the impls the crate's island
//! proofs name, or with none where its key has no such impl, as it then holds nothing.

use rydshift_ir::call::TraitId;
use rydshift_ir::operator::Overflow;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::codecs;
use crate::SwiftCodegen;
use crate::runtime::island::Codec;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Argument, Expression};
use crate::types::stepped;

/// `name: value`.
fn labelled(name: &str, value: Expression) -> Argument {
    Argument {
        label: Some(name.to_owned()),
        value,
    }
}

impl SwiftCodegen<'_> {
    /// The codec of `ty`, where it is the standard collection, range or wrapper `standard` at
    /// `arguments`, or `None` where it is none of them.
    pub(super) fn collection_codec(
        &self,
        standard: StdType,
        arguments: &[Type],
        span: SpanId,
    ) -> Option<Option<Expression>> {
        let parts =
            |codec: Codec, count: usize| self.parts_codec(codec, arguments.get(..count), span);
        let steps = arguments.first().is_some_and(stepped);
        Some(match standard {
            StdType::HashMap => self.hashed_codec(Codec::HashMap, arguments, span),
            StdType::HashSet => self.hashed_codec(Codec::HashSet, arguments, span),
            StdType::BTreeMap => self.ordered_codec(Codec::BTreeMap, arguments, span),
            StdType::BTreeSet => self.ordered_codec(Codec::BTreeSet, arguments, span),
            StdType::BinaryHeap => self.heap_codec(arguments, span),
            StdType::VecDeque => parts(Codec::VecDeque, 1),
            StdType::LinkedList => parts(Codec::LinkedList, 1),
            StdType::Reverse => parts(Codec::Reverse, 1),
            StdType::Bound => parts(Codec::Bound, 1),
            StdType::Poll => parts(Codec::Poll, 1),
            StdType::RangeTo => parts(Codec::RangeTo, 1),
            StdType::RangeToInclusive => parts(Codec::RangeToInclusive, 1),
            StdType::RangeFull => Some(codecs(Codec::RangeFull)),
            // A range is its ends, as the runtime holds it: stepped or as a value.
            StdType::Range if steps => parts(Codec::Range, 1),
            StdType::Range => parts(Codec::ValueRange, 1),
            StdType::RangeInclusive if steps => parts(Codec::RangeInclusive, 1),
            StdType::RangeInclusive => parts(Codec::ValueRangeInclusive, 1),
            StdType::RangeFrom if steps => self.stepped_from_codec(arguments, span),
            StdType::RangeFrom => parts(Codec::ValueRangeFrom, 1),
            // Each is held as its integer, and crosses as one.
            StdType::NonZero | StdType::Wrapping | StdType::Saturating => match arguments.first() {
                Some(integer) => self.island_codec(integer, span),
                None => self.uncrossed(span, "a wrapped number of no integer"),
            },
            StdType::BuildHasherDefault => match arguments.first() {
                Some(hasher) => self.swift_type(hasher, Some(span)).map(|hasher| {
                    Expression::TypeName(
                        Runtime::Island(IslandType::DefaultedHashers).ty(vec![hasher]),
                    )
                    .member("codec")
                }),
                None => self.uncrossed(span, "a `BuildHasherDefault` of no hasher"),
            },
            _ => return None,
        })
    }

    /// `IslandCodecs.<codec>(part, ..)`.
    fn parts_codec(
        &self,
        codec: Codec,
        parts: Option<&[Type]>,
        span: SpanId,
    ) -> Option<Expression> {
        let Some(parts) = parts else {
            return self.uncrossed(span, "a standard type without its type arguments");
        };
        let parts = parts
            .iter()
            .map(|part| self.island_codec(part, span))
            .collect::<Option<Vec<_>>>()?;
        Some(codecs(codec).call(parts))
    }

    /// `start..` of what the runtime steps, which steps on as the crate checks overflow.
    fn stepped_from_codec(&self, arguments: &[Type], span: SpanId) -> Option<Expression> {
        let Some(bound) = arguments.first() else {
            return self.uncrossed(span, "a range of no type");
        };
        let checks = match self.context.krate.decisions.crate_wide().overflow {
            Overflow::Checked => "checked",
            Overflow::Wrapping | Overflow::Unchecked => "wrapping",
        };
        Some(codecs(Codec::RangeFrom).call(vec![
            self.island_codec(bound, span)?,
            Runtime::OverflowChecks.value().member(checks),
        ]))
    }

    /// The codec of a hash map or set, of its parts', its hasher's and how its keys are found.
    fn hashed_codec(&self, codec: Codec, arguments: &[Type], span: SpanId) -> Option<Expression> {
        let held = if let Codec::HashMap = codec { 3 } else { 2 };
        let (Some(parts), Some(key), Some(state)) = (
            arguments.get(..held),
            arguments.first(),
            arguments.get(held.saturating_sub(1)),
        ) else {
            return self.uncrossed(span, "a hash map or set without its type arguments");
        };
        let mut handed = parts
            .iter()
            .map(|part| self.island_codec(part, span).map(Argument::unlabelled))
            .collect::<Option<Vec<_>>>()?;
        handed.push(Argument::unlabelled(self.table_group()));
        let keys = [
            (StdTrait::Hash, key),
            (StdTrait::PartialEq, key),
            (StdTrait::BuildHasher, state),
        ];
        handed.extend(self.finding_keys(IslandType::Hashing, &keys, span)?);
        Some(codecs(codec).call_with(handed))
    }

    /// The codec of an ordered map or set, of its parts', how its keys compare and what drops
    /// them.
    fn ordered_codec(&self, codec: Codec, arguments: &[Type], span: SpanId) -> Option<Expression> {
        let held = if let Codec::BTreeMap = codec { 2 } else { 1 };
        let (Some(parts), Some(key)) = (arguments.get(..held), arguments.first()) else {
            return self.uncrossed(span, "an ordered collection without its keys");
        };
        let mut handed = parts
            .iter()
            .map(|part| self.island_codec(part, span).map(Argument::unlabelled))
            .collect::<Option<Vec<_>>>()?;
        handed.extend(self.finding_keys(IslandType::Ordering, &[(StdTrait::Ord, key)], span)?);
        let value = parts.get(1).unwrap_or(&Type::Unit);
        handed.extend(
            self.map_drops(key, value, span)?
                .map(|drops| labelled("drops", drops)),
        );
        Some(codecs(codec).call_with(handed))
    }

    /// The codec of a heap, of its elements' and how they compare.
    fn heap_codec(&self, arguments: &[Type], span: SpanId) -> Option<Expression> {
        let Some(element) = arguments.first() else {
            return self.uncrossed(span, "a heap of nothing");
        };
        let mut handed = vec![Argument::unlabelled(self.island_codec(element, span)?)];
        handed.extend(self.finding_keys(
            IslandType::Heaping,
            &[(StdTrait::PartialOrd, element)],
            span,
        )?);
        Some(codecs(Codec::BinaryHeap).call_with(handed))
    }

    /// `keys: <of>(witness, ..)` of the impls of `wanted`, or nothing where the island proofs lack
    /// one: the type has no such impl, so what keeps it was never given a value to find.
    fn finding_keys(
        &self,
        of: IslandType,
        wanted: &[(StdTrait, &Type)],
        span: SpanId,
    ) -> Option<Option<Argument>> {
        let mut witnesses = Vec::new();
        for (trait_id, ty) in wanted {
            let Some(proof) = self.context.krate.island_proofs.iter().find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(*trait_id)
                    && proof.trait_ref.self_ty == **ty
            }) else {
                return Some(None);
            };
            witnesses.push(Expression::Metatype(self.witness_type(proof, span)?));
        }
        Some(Some(labelled(
            "keys",
            Runtime::Island(of).value().call(witnesses),
        )))
    }
}
