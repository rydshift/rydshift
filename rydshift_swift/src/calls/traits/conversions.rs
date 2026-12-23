//! The standard library's conversions: `From` and `Into`, and `TryFrom` and `TryInto`.

use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::non_zero::held_integer;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::items::objects::errors::boxes_error;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// A call of `name`, one of the four conversions, which `call` makes of `arguments`.
    pub(super) fn std_conversion(
        &mut self,
        name: StdTraitMethodName,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match name {
            StdTraitMethodName::From | StdTraitMethodName::Into => {
                // `Into` hands its caller to `From::from`, which tracks none in an impl that is
                // translated: its location is handed to nothing.
                self.caller_consumed = true;
                // `From`'s `Self` is what it makes, and `Into`'s what it is called on.
                let target = if name == StdTraitMethodName::From {
                    call.type_arguments.first()
                } else {
                    call.type_arguments.get(1)
                };
                // A collection of `std::collections` made from an array or a vector is built as
                // its `collect` builds it, by what the proof of its `From` is handed.
                if let Some(made) = target.filter(|made| CollectionKind::of(made).is_some()) {
                    let from = call.proofs.iter().find_map(|proof| {
                        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::From) {
                            Some(proof)
                        } else {
                            proof.nested.iter().find(|nested| {
                                nested.trait_ref.trait_id == TraitId::Std(StdTrait::From)
                            })
                        }
                    });
                    let (Some(from), Some(source)) = (from, arguments.first()) else {
                        self.module.error(
                            span,
                            "rydshift: a collection made from values without its impl",
                        );
                        return None;
                    };
                    let value = self.one(arguments, span, out)?;
                    let iterator = self.iterator_of(value, &source.ty, &[], span)?;
                    return self.gathered_collection(
                        iterator,
                        made,
                        &from.nested,
                        call.layouts,
                        span,
                    );
                }
                if let ([argument], Some(target)) = (arguments, target)
                    && let Some(made) = self.cow_of_place(argument, target, span, out)
                {
                    return made;
                }
                // A `Box<dyn Error>` is made of text or of an error, which it then owns.
                if target.is_some_and(boxes_error)
                    && let Some(source) = arguments.first()
                {
                    let value = self.one(arguments, span, out)?;
                    return self.boxed_error(value, &source.ty, &call.proofs, span, out);
                }
                let (source, target) = self.conversion(target, arguments, span)?;
                let value = self.one(arguments, span, out)?;
                // A buffer filled from its start is made of the slice it lends, initialized or
                // not, or of what a cursor has not filled.
                if matches!(target, Type::Std(StdType::BorrowedBuf, _)) {
                    let made = if let Type::Reference { pointee, .. } = source
                        && let Type::Slice(element) = &**pointee
                    {
                        Some(if matches!(**element, Type::Std(StdType::MaybeUninit, _)) {
                            "fromUninit"
                        } else {
                            "fromInit"
                        })
                    } else if matches!(source, Type::Std(StdType::BorrowedCursor, _)) {
                        Some("fromCursor")
                    } else {
                        None
                    };
                    if let Some(made) = made {
                        let buffer = SwiftExpression::TypeName(self.ty(target, span)?);
                        return Some(buffer.member(made).call(vec![value]));
                    }
                }
                self.converted(value, source, target, &call.proofs, call.layouts, span)
            }
            StdTraitMethodName::TryFrom | StdTraitMethodName::TryInto => {
                let target = if name == StdTraitMethodName::TryFrom {
                    call.type_arguments.first()
                } else {
                    call.type_arguments.get(1)
                };
                let (source, target) = self.conversion(target, arguments, span)?;
                // A slice that keeps its place is read as its view (`witnesses/conversions/`).
                let value = if let [argument] = arguments
                    && self.module.held_reference(&argument.ty)
                {
                    self.unread_in(arguments, |lowering| {
                        lowering.addressed(argument, Keeping::Elsewhere, out)
                    })?
                } else {
                    self.one(arguments, span, out)?
                };
                // The impl of every type by its `Into`, which never fails, is its witness's,
                // where no conversion of numbers makes it.
                if let Some(proof) = call.proofs.first()
                    && by_into(proof)
                    && !numeric(source)
                {
                    let member = if name == StdTraitMethodName::TryFrom {
                        "tryFrom"
                    } else {
                        "tryInto"
                    };
                    let witness = self.module.witness_type(proof, span)?;
                    return Some(
                        SwiftExpression::TypeName(witness)
                            .member(member)
                            .call(vec![value])
                            .tried(),
                    );
                }
                self.try_converted(value, source, target, span)
            }
            StdTraitMethodName::Index
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::CloneInto
            | StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_)
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            | StdTraitMethodName::Hash
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::Source
            | StdTraitMethodName::Description
            | StdTraitMethodName::Cause
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(_)
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne => {
                self.module
                    .error(span, "rydshift: a conversion lowered for another method");
                None
            }
        }
    }

    /// What a conversion converts from, its argument's type, and to, `target`.
    fn conversion(
        &self,
        target: Option<&'ir Type>,
        arguments: &'ir [Expression],
        span: SpanId,
    ) -> Option<(&'ir Type, &'ir Type)> {
        let source = arguments.first().map(|argument| &argument.ty);
        let (Some(source), Some(target)) = (source, target) else {
            self.module.error(
                span,
                "rydshift: a conversion without what it converts or to what",
            );
            return None;
        };
        Some((source, target))
    }
}

/// Whether `proof`, of the standard library's `TryFrom` or `TryInto`, is of the impl of every type
/// whose `Into` makes it: `TryFrom`'s bound by `Into`, or `TryInto`'s by such a `TryFrom`.
fn by_into(proof: &Proof) -> bool {
    let by = |proof: &Proof, trait_id: StdTrait| {
        matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
            && proof
                .nested
                .iter()
                .any(|nested| nested.trait_ref.trait_id == TraitId::Std(trait_id))
    };
    if proof.trait_ref.trait_id == TraitId::Std(StdTrait::TryFrom) {
        return by(proof, StdTrait::Into);
    }
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::TryInto)
        && proof.nested.iter().any(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(StdTrait::TryFrom)
                && by(nested, StdTrait::Into)
        })
}

/// Whether a conversion of numbers makes a value of `source`: an integer, a `char` or a
/// `NonZero`.
fn numeric(source: &Type) -> bool {
    let source = source.peel_references();
    matches!(source, Type::Int(_) | Type::Char) || held_integer(source).is_some()
}
