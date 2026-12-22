//! The records of `Iterator` and its extensions where an impl forwards to another: `Box<I>` and
//! `&mut I` to `I`'s, and a trait object through its vtable.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::DynField;
use super::super::super::runtime::iterator::{IterMethod, IteratorMethod, IteratorRecordMethod};
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::IteratorSupertrait;

impl<'a> TsCodegen<'_, 'a> {
    /// `record`, of the crate's own `Iterator` impl proved of a mutable borrow of its type, as
    /// Rust's `impl Iterator for &mut I` reaches it, once for each borrow: that impl forwards
    /// only part of the impl's own methods.
    pub(crate) fn borrowed_local_iterator(
        &self,
        bound: &Proof,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        if !matches!(bound.source, ProofSource::Local(_)) {
            return record;
        }
        self.borrowed_record(&bound.trait_ref.self_ty, bound.trait_ref.trait_id, record)
    }

    fn borrowed_record(
        &self,
        borrowed: &Type,
        trait_id: TraitId,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let Type::Reference {
            mutable: true,
            pointee,
        } = borrowed
        else {
            return record;
        };
        let record = self.borrowed_record(pointee, trait_id, record);
        let record = self.record_through_place(pointee, trait_id, record);
        self.js.call(
            self.runtime_member(RuntimeValue::Iter, IteratorMethod::MutRefRecord.as_str()),
            [record, self.js.bool(true)],
        )
    }

    /// `record`, of `pointee`, as a `&mut` of it reaches it: through the place that holds a borrow,
    /// which a borrow of one is.
    pub(crate) fn record_through_place(
        &self,
        pointee: &Type,
        trait_id: TraitId,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let placed = self.reference_is_boxed(pointee)
            && matches!(
                pointee,
                Type::Reference { mutable: true, .. }
                    | Type::Parameter(_)
                    | Type::Projection { .. }
            );
        let Some(method) = IteratorMethod::of_held(trait_id).filter(|_| placed) else {
            return record;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Iter, method.as_str()),
            std::iter::once(record).chain((!matches!(pointee, Type::Reference { .. })).then(
                || {
                    self.js.instantiated(
                        self.runtime(RuntimeValue::Lent),
                        vec![self.compile_type(pointee)],
                    )
                },
            )),
        )
    }

    /// The record of a standard impl of `DoubleEndedIterator` or `ExactSizeIterator` for an
    /// iterator of the runtime: its `next_back`, or its `len`.
    pub(crate) fn iterator_extension_record(
        &self,
        bound: &Proof,
        member: IteratorRecordMethod,
        method: IterMethod,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // The impls for `Box<I>` and `&mut I` forward to `I`'s, a box being what it holds and a
        // `&mut` of an iterator the iterator.
        let held = if let Type::Std(StdType::Box, held) = &bound.trait_ref.self_ty {
            held.first()
        } else if let Type::Reference {
            mutable: true,
            pointee,
        } = &bound.trait_ref.self_ty
        {
            Some(&**pointee)
        } else {
            None
        };
        if let Some(held) = held
            && let Some(inner) = bound.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == bound.trait_ref.trait_id
                    && nested.trait_ref.self_ty == *held
            })
        {
            let record = self.trait_record(inner, span)?;
            if !matches!(bound.trait_ref.self_ty, Type::Reference { .. }) {
                return Some(record);
            }
            return Some(self.record_through_place(held, bound.trait_ref.trait_id, record));
        }
        // A double-ended or exact-size object steps what it holds through its vtable, which
        // holds that trait's own method by its name.
        let principal = match (bound.trait_ref.self_ty.peel_references(), member) {
            (Type::TraitObject(_), IteratorRecordMethod::NextBack) => {
                Some(IteratorSupertrait::DoubleEnded)
            }
            (Type::TraitObject(_), IteratorRecordMethod::Len) => {
                Some(IteratorSupertrait::ExactSize)
            }
            (_, IteratorRecordMethod::Next | IteratorRecordMethod::SizeHint)
            | (_, IteratorRecordMethod::NextBack | IteratorRecordMethod::Len) => None,
        };
        let stepped = self.iterator_member(&bound.trait_ref.self_ty, |iterator| {
            let stepped = match principal {
                Some(principal) => {
                    // The member's parameter, the object, read for its vtable and its value,
                    // stepped by the records of `Iterator` and of its own trait its vtable
                    // holds, over which Rust's default stands where the impl writes none.
                    let object = || self.js.ident(RecordParameter::Iterator.as_str());
                    let vtable = || self.js.member(object(), DynField::Vtable.as_str());
                    let record = self.object_members(vec![
                        self.js
                            .member(vtable(), IteratorSupertrait::Iterator.as_str()),
                        self.js.member(vtable(), principal.as_str()),
                    ]);
                    let stepped = self.js.call(
                        self.runtime_member(
                            RuntimeValue::Iter,
                            IteratorMethod::from_record(self.program.integers).as_str(),
                        ),
                        [self.object_place(object()), record],
                    );
                    self.js.call(
                        self.runtime_member(RuntimeValue::Iter, method.as_str()),
                        [stepped],
                    )
                }
                None => self.js.call(
                    self.runtime_member(RuntimeValue::Iter, method.as_str()),
                    [iterator],
                ),
            };
            // An exact size iterator's length is a `usize`, which the crate holds its own way.
            match member {
                IteratorRecordMethod::Len => self.runtime_index_held(stepped),
                IteratorRecordMethod::Next
                | IteratorRecordMethod::NextBack
                | IteratorRecordMethod::SizeHint => stepped,
            }
        });
        Some(self.js.object([(member.as_str().to_string(), stepped)]))
    }

    /// Whether the record `iterator_record` writes for `bound` is typed with the glue of its
    /// items as a member: a bound's dictionary, or the runtime's boxed record over one. A record
    /// written out for a concrete iterator holds that member only where its items have glue.
    pub(crate) fn iterator_record_types_item_glue(&self, bound: &Proof) -> bool {
        if matches!(
            bound.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) {
            return true;
        }
        if let Type::Reference { pointee, .. } = &bound.trait_ref.self_ty
            && let Some(inner) = bound.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == bound.trait_ref.trait_id
                    && nested.trait_ref.self_ty == **pointee
            })
        {
            return self.iterator_record_types_item_glue(inner);
        }
        matches!(
            bound.trait_ref.self_ty.peel_references(),
            Type::Std(StdType::Box, held) if bound.nested.iter().any(|nested| {
                nested.trait_ref.trait_id == bound.trait_ref.trait_id
                    && Some(&nested.trait_ref.self_ty) == held.first()
            })
        )
    }
}
