//! The `Debug` record of a standard iterator: the runtime's `IterDebug` record of its kind, made
//! of the records the proof nests of what the iterator holds, its items' or its source's.
//!
//! This module makes the record; `record.rs` names the runtime's records, and `of_type.rs` tells
//! which a type of iterator is and which of its proof's nested proofs make it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId, TrustedCapability};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::of_type::{Parts, record_of};
use self::record::IterDebugRecord;
use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::records::RefRecordMethod;
use crate::types::yielded::yielded;

mod of_type;
mod record;

impl<'a> TsCodegen<'_, 'a> {
    /// What the references an iterator of type `iterator` yields refer to whose places the crate
    /// keeps, each of which it holds as the `Ref` of its place.
    fn lent_places(&self, iterator: &Type) -> Vec<Type> {
        let mut lent = Vec::new();
        if let Some(item) = yielded(iterator.peel_references()) {
            item.shared_pointees(&mut lent);
        }
        lent.retain(|pointee| self.addressed_pointee(pointee));
        lent
    }

    /// The `Debug` record of the standard iterator `bound` proves it of; `None` where its type
    /// is no iterator the runtime writes, and `Some(None)` where a record it is made of is not.
    pub(super) fn iterator_debug_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<Option<JsExpression<'a>>> {
        const ZIP_PARTS: Parts = Parts::At(&[0, 1]);
        // A `Zip` of two iterators Rust reads by position writes its name alone.
        let (record, nested) = match bound.trusted {
            TrustedCapability::Yes if matches!(bound.source, ProofSource::OpaqueZip) => {
                (IterDebugRecord::OpaqueZip, Parts::At(&[]))
            }
            TrustedCapability::Handed
                if matches!(
                    bound.trait_ref.self_ty,
                    Type::Std(StdType::Iterated(StdIterator::Zip), _)
                ) =>
            {
                (IterDebugRecord::AdaptiveZip, ZIP_PARTS)
            }
            TrustedCapability::No | TrustedCapability::Yes | TrustedCapability::Handed => {
                match record_of(&bound.trait_ref.self_ty)? {
                    (IterDebugRecord::StrPieces, parts) if self.places_pieces() => {
                        (IterDebugRecord::PlacedPieces, parts)
                    }
                    found => found,
                }
            }
        };
        let parts: Vec<&Proof> = match nested {
            Parts::At(positions) => {
                let mut parts = Vec::with_capacity(positions.len());
                for index in positions {
                    let Some(proof) = bound.nested.get(*index) else {
                        self.error(
                            span,
                            "rydshift: an iterator's `Debug` without its nested proof",
                        );
                        return Some(None);
                    };
                    parts.push(proof);
                }
                parts
            }
            Parts::Debugs => bound
                .nested
                .iter()
                .filter(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
                })
                .collect(),
        };
        // A hash map's drain is handed the keys' and the values' records, a hash set's its items'.
        let record = if record == IterDebugRecord::HashDrainListed && parts.len() == 2 {
            IterDebugRecord::HashDrainEntries
        } else {
            record
        };
        let lent = self.lent_places(&bound.trait_ref.self_ty);
        let mut records = Vec::with_capacity(parts.len());
        for (position, proof) in parts.iter().copied().enumerate() {
            let Some(mut made) = self.fmt_record_for_bound(proof, span) else {
                return Some(None);
            };
            // An iterator that lends what this writes holds the `Ref` of each place it keeps.
            if lent.contains(&proof.trait_ref.self_ty) {
                made = self.js.call(
                    self.runtime_member(RuntimeValue::RefRecord, RefRecordMethod::Fmt.as_str()),
                    [made],
                );
            }
            // An adapter holds a program's iterator as the runtime steps it, by its record: the
            // iterator's `Debug` writes the value the record steps. What the record holds of
            // another kind, an item or a state, its `Debug` writes as itself.
            if record.holds_iterator_at(position)
                && matches!(
                    proof.trait_ref.self_ty.peel_references(),
                    Type::Parameter(_) | Type::Projection { .. } | Type::Adt(..)
                )
            {
                made = self.js.call(
                    self.runtime_member(RuntimeValue::IterDebug, IterDebugRecord::Program.as_str()),
                    [made],
                );
            }
            if record == IterDebugRecord::AdaptiveZip {
                made = match proof.trusted {
                    TrustedCapability::Yes => self.js.object_with_spread(
                        made,
                        [("trustedRandomAccess".to_string(), self.js.bool(true))],
                    ),
                    TrustedCapability::No => self.js.object_with_spread(
                        made,
                        [("trustedRandomAccess".to_string(), self.js.bool(false))],
                    ),
                    TrustedCapability::Handed => made,
                };
            }
            records.push(made);
        }
        if record == IterDebugRecord::MutWindows {
            records.extend(self.site_layouts(bound.layouts, span));
        }
        let member = self.runtime_member(RuntimeValue::IterDebug, record.as_str());
        let made = if matches!(nested, Parts::At([])) {
            member
        } else if record == IterDebugRecord::Flatten
            && let Type::Std(StdType::Iterated(StdIterator::Flatten), arguments) =
                bound.trait_ref.self_ty.peel_references()
            && let [item, source, ..] = arguments.as_slice()
        {
            // The records of what it flattens are each of the type it holds, whatever more
            // they write, as a vector's of a slice's elements too.
            self.js.call_typed(
                member,
                vec![self.compile_type(source), self.compile_type(item)],
                records,
            )
        } else if record.of_element()
            && let [element] = parts.as_slice()
        {
            // A record of the elements it holds is typed by the element, whatever more it writes,
            // as a vector's record of a slice's elements: the iterator's type is of the element.
            let element = &element.trait_ref.self_ty;
            let held = if lent.contains(element) {
                self.addressed_type(element)
            } else {
                self.compile_type(element)
            };
            self.js.call_typed(member, vec![held], records)
        } else {
            self.js.call(member, records)
        };
        Some(Some(if self.crossed_iterator(&bound.trait_ref.self_ty) {
            self.js.call(
                self.runtime_member(RuntimeValue::IterDebug, IterDebugRecord::Crossed.as_str()),
                [made],
            )
        } else {
            made
        }))
    }
}
