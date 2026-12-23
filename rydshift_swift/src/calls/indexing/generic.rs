//! An index of a slice, a vector or text by a type generic code is handed: through the witness of
//! the `SliceIndex` the index is bound by, which reaches what Rust's impl for the index does.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::IndexSite;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};

/// What a generic index is lowered for: the value read, the place written, or the `&mut` lent.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GenericAccess {
    Read,
    Write,
    Lent,
}

/// The proof of `SliceIndex` among `proofs`.
pub(crate) fn slice_index_of(proofs: &[Proof]) -> Option<&Proof> {
    proofs
        .iter()
        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::SliceIndex))
}

impl<'ir> Lowering<'ir, '_> {
    /// `get` or `get_mut` of `base`, a slice or text borrowed or lent, by `index`, through the
    /// `SliceIndex` among the call's `proofs`: what it reaches, or none where an index panics.
    pub(crate) fn generic_got(
        &mut self,
        proofs: &'ir [Proof],
        base: &'ir Expression,
        index: &'ir Expression,
        mutable: bool,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(indexing) = slice_index_of(proofs) else {
            self.module.error(
                span,
                "rydshift: an index generic code is handed, without its `SliceIndex`",
            );
            return None;
        };
        let witness = self.witness(indexing, span)?;
        let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
        let (Some(container), Some(position)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a position",
            );
            return None;
        };
        let got = witness
            .member(if mutable { "getMut" } else { "get" })
            .call(vec![position, container]);
        if mutable {
            self.module.lent_by_bound(got, indexing, span)
        } else {
            Some(got)
        }
    }

    /// What `base` reaches at `index` by the `SliceIndex` the impl `proof` selects is bound by.
    pub(crate) fn generic_indexed(
        &mut self,
        site: IndexSite<'ir>,
        access: GenericAccess,
        proof: Option<&'ir Proof>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let IndexSite {
            base,
            index,
            caller,
        } = site;
        let Some(indexing) = proof.and_then(|proof| slice_index_of(&proof.nested)) else {
            self.module.error(
                span,
                "rydshift: an index generic code is handed, without its `SliceIndex`",
            );
            return None;
        };
        let Some(caller) = caller else {
            self.module.error(
                span,
                "rydshift: a checked index without its caller location",
            );
            return None;
        };
        let location = self.caller_location(caller, span)?;
        let witness = self.witness(indexing, span)?;
        let mutable = access != GenericAccess::Read;
        // A place written is the slice's own `MutSlice`; a `&mut` lent is the borrow itself.
        let held = if access == GenericAccess::Write {
            self.place(base, out)?
        } else {
            self.value(base, out)?
        };
        let held = self.spill(held, out);
        let position = self.value(index, out)?;
        // What the witness indexes is a slice or text, which a vector and a string lend theirs as.
        let container = match base.ty.peel_references() {
            Type::Slice(_) | Type::Str => held,
            Type::Std(StdType::Vec, _) if mutable => {
                SwiftExpression::TypeName(Runtime::MutSlice.ty(Vec::new())).call_with(vec![
                    Argument {
                        label: Some("vector".to_owned()),
                        value: held,
                    },
                ])
            }
            Type::Std(StdType::Vec, _) => SwiftExpression::Whole(Box::new(held.member("elements"))),
            Type::Std(StdType::String, _) if mutable => held.member("lentStr").call(Vec::new()),
            Type::Std(StdType::String, _) => held.member("str"),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => {
                self.module.error(
                    span,
                    "rydshift: an index generic code is handed, of what is no slice, vector or text",
                );
                return None;
            }
        };
        let reached = witness
            .member(if mutable { "indexMut" } else { "index" })
            .call_with(vec![
                Argument::unlabelled(position),
                Argument::unlabelled(container),
                Argument {
                    label: Some("at".to_owned()),
                    value: location,
                },
            ])
            .tried();
        let reached = if mutable {
            self.module.lent_by_bound(reached, indexing, span)?
        } else {
            reached
        };
        // A place written is what the `&mut` lent reaches.
        Some(if access == GenericAccess::Write {
            reached.member("value")
        } else {
            reached
        })
    }
}
