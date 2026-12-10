//! A loop over an iterator of the crate's: one the loop takes, or one it reaches through the
//! standard library's `&mut I` or `Box<I>`, stepped by the impl or bound the proof names.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Iterated, Place};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// The loop over the iterator of the crate's `taken`, which `proof` says how to step.
    pub(super) fn crate_iterator(
        &mut self,
        proof: &'ir Proof,
        taken: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Iterated<'ir>> {
        let span = taken.span;
        match (&proof.source, &taken.ty) {
            // The crate's impl for the type itself, a bound on it, and what the `into_iter` of
            // an `IntoIterator` a bound hands in makes, which the impl its witness names steps.
            (
                ProofSource::Local(_)
                | ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. },
                _,
            ) => {
                let value = self.value(taken, out)?;
                let name = self.fresh("iterator");
                let ty = self.ty(&taken.ty, span)?;
                out.push(Statement::Var {
                    name: name.clone(),
                    ty: Some(ty),
                    value: Some(value),
                });
                Some(Iterated::Next {
                    proof,
                    place: Place::Owned(SwiftExpression::Name(name)),
                })
            }
            // `&mut I` steps the `I` it borrows, and `Box<I>` the `I` it holds, through any
            // number of either, by the impl or bound of `I` the innermost proof holds.
            (ProofSource::Standard, _) => {
                let value = self.value(taken, out)?;
                let value = self.spill(value, out);
                let (proof, reference) = self.stepped_through(proof, &taken.ty, value, span)?;
                Some(Iterated::Next {
                    proof,
                    place: Place::Borrowed(reference),
                })
            }
            (
                ProofSource::Builtin
                | ProofSource::Vtable { .. }
                | ProofSource::TypeName(_)
                | ProofSource::HandedTypeName(_)
                | ProofSource::TypeIdentity(_)
                | ProofSource::HandedTypeIdentity(_)
                | ProofSource::Platform
                | ProofSource::OpaqueZip,
                _,
            ) => {
                self.module.error(
                    span,
                    "rydshift: a loop over an iterator of the crate's without the impl that steps it",
                );
                None
            }
        }
    }

    /// The proof of the `Iterator` that the standard library's `&mut I` or `Box<I>` of `ty`
    /// forwards to, through any number of either, and a `&mut` of the `I` it steps; `value` is
    /// the value of `ty`.
    fn stepped_through(
        &mut self,
        proof: &'ir Proof,
        ty: &Type,
        value: SwiftExpression,
        span: SpanId,
    ) -> Option<(&'ir Proof, SwiftExpression)> {
        let held = match ty {
            Type::Reference {
                mutable: true,
                pointee,
            } => Some(pointee.as_ref()),
            Type::Std(StdType::Box, held) => held.first(),
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: false, .. }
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
        let (Some(inner), Some(held)) = (proof.nested.first(), held) else {
            self.module.error(
                span,
                "rydshift: the standard library's iterator of an iterator of the crate's that is no `&mut` or box of one",
            );
            return None;
        };
        // A `&mut` of an object of the runtime's is the object, and of anything else its place;
        // a box holds its value.
        let borrowed = matches!(ty, Type::Reference { .. });
        match inner.source {
            ProofSource::Local(_)
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. } => Some((
                inner,
                if borrowed {
                    value
                } else {
                    self.place_reference(value.member("value"), held, span)?
                },
            )),
            ProofSource::Standard => {
                let held_value = if borrowed && mutable_reference_is_object(held) {
                    value
                } else {
                    value.member("value")
                };
                self.stepped_through(inner, held, held_value, span)
            }
            ProofSource::Builtin
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip => {
                self.module.error(
                    span,
                    "rydshift: the standard library's iterator of an iterator of the crate's without the impl it steps",
                );
                None
            }
        }
    }
}
