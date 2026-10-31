//! Methods of the standard library's traits, called by name: `Index::index`, `From::from`,
//! `ToString::to_string` and their kin, by the impl their proof selects.

use rydshift_ir::call::{Call, Proof, ProofSource, StdTraitMethod, StdTraitMethodName, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{StdAssociatedType, Type};

use super::indexing::Access;
use crate::body::Lowering;
use crate::items::method_name;
use crate::runtime::Runtime;
use crate::swift::{Cast, Expression as SwiftExpression, Statement};
use crate::types::{changed_in_place, yielded};

/// Whether the impl `proof` selects is one a bound hands in or the crate writes, whose methods
/// its witness has.
fn handed(proof: &Proof) -> bool {
    matches!(
        proof.source,
        ProofSource::Local(_)
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
    )
}

/// Whether `ty`, a type behind any references, is text: a `str` or a `String`.
fn text(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Str | Type::Std(StdType::String, _)
    )
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn std_trait_method(
        &mut self,
        method: StdTraitMethod,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let self_type = call.type_arguments.first();
        if let Some(called) = self.witnessed_call(method.method, call, arguments, span, out)? {
            return Some(called);
        }
        match method.method {
            StdTraitMethodName::Index | StdTraitMethodName::IndexMut => {
                let [base, index] = arguments else {
                    self.module.error(
                        span,
                        "rydshift: an index with other than a base and a position",
                    );
                    return None;
                };
                if method.method == StdTraitMethodName::IndexMut {
                    return self.index_mut(base, index, span, out);
                }
                self.indexed(base, index, Access::Read, span, out)
            }
            StdTraitMethodName::From | StdTraitMethodName::Into => {
                // `From`'s `Self` is what it makes, and `Into`'s what it is called on.
                let target = if method.method == StdTraitMethodName::From {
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
                let (source, target) = self.conversion(target, arguments, span)?;
                let value = self.one(arguments, span, out)?;
                self.converted(value, source, target, span)
            }
            StdTraitMethodName::TryFrom | StdTraitMethodName::TryInto => {
                let target = if method.method == StdTraitMethodName::TryFrom {
                    call.type_arguments.first()
                } else {
                    call.type_arguments.get(1)
                };
                let (source, target) = self.conversion(target, arguments, span)?;
                let value = self.one(arguments, span, out)?;
                self.try_converted(value, source, target, span)
            }
            StdTraitMethodName::FromStr => {
                let text = self.one(arguments, span, out)?;
                self.parsed(text, self_type, span)
            }
            StdTraitMethodName::ToString | StdTraitMethodName::ToOwned
                if self_type.is_some_and(text) =>
            {
                let value = self.one(arguments, span, out)?;
                Some(self.owned_text(value, self_type))
            }
            StdTraitMethodName::ToString => {
                let Some(display) = call.proofs.first().and_then(|proof| proof.nested.first())
                else {
                    return self
                        .module
                        .unsupported(Some(span), "`to_string` without the `Display` it writes by");
                };
                let witness = self.module.witness_type(display, span)?;
                let value = self.one(arguments, span, out)?;
                Some(
                    Runtime::RustString
                        .value()
                        .member("displayed")
                        .call(vec![value, SwiftExpression::Metatype(witness)])
                        .tried(),
                )
            }
            // A pin of a `&mut` is the reference: what it pins is read through it, and a `&mut` of
            // the pin is a reference to the reference, whose value is the one the pin is.
            StdTraitMethodName::Deref
                if let Some(Type::Std(StdType::Pin, pinned)) = self_type
                    && let Some(Type::Reference {
                        mutable: true,
                        pointee,
                    }) = pinned.first() =>
            {
                let pin = self.one(arguments, span, out)?;
                Some(if changed_in_place(pointee) {
                    pin
                } else {
                    pin.member("value")
                })
            }
            StdTraitMethodName::DerefMut
                if let Some(Type::Std(StdType::Pin, pinned)) = self_type
                    && let Some(Type::Reference { mutable: true, .. }) = pinned.first() =>
            {
                Some(self.one(arguments, span, out)?.member("value"))
            }
            StdTraitMethodName::Deref | StdTraitMethodName::DerefMut
                if matches!(self_type, Some(Type::Std(StdType::String, _))) =>
            {
                Some(self.one(arguments, span, out)?.member("str"))
            }
            // A pointer and a guard deref to what they hold, and a `&mut` through a guard is its
            // place, or the object it holds.
            StdTraitMethodName::Deref
                if matches!(
                    self_type,
                    Some(Type::Std(
                        StdType::Rc
                            | StdType::Ref
                            | StdType::RefMut
                            | StdType::MutexGuard
                            | StdType::RwLockReadGuard
                            | StdType::RwLockWriteGuard,
                        _
                    ))
                ) =>
            {
                Some(self.one(arguments, span, out)?.member("value"))
            }
            // The guard is reached through the `MutRef` of it a `&mut` of one is.
            StdTraitMethodName::DerefMut
                if let Some(Type::Std(
                    StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard,
                    held,
                )) = self_type =>
            {
                let guard = self.one(arguments, span, out)?.member("value");
                Some(if held.first().is_some_and(changed_in_place) {
                    guard.member("value")
                } else {
                    guard.member("place")
                })
            }
            // A shared borrow of a vector as a slice is a view of its elements.
            StdTraitMethodName::Deref if matches!(self_type, Some(Type::Std(StdType::Vec, _))) => {
                let vector = self.one(arguments, span, out)?;
                Some(SwiftExpression::Whole(Box::new(vector.member("elements"))))
            }
            // A mutable borrow of a vector as a slice is a window of all its elements.
            StdTraitMethodName::DerefMut
                if let Some(vector @ Type::Std(StdType::Vec, _)) = self_type =>
            {
                let lent = self.one(arguments, span, out)?;
                self.mutable_slice(lent, vector, span)
            }
            StdTraitMethodName::IntoIterator => {
                let value = self.one(arguments, span, out)?;
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                self.iterator_of(value, iterable, &call.proofs, span)
            }
            // A standard collection is gathered by the runtime, from what the iterable gives.
            StdTraitMethodName::FromIterator
                if call
                    .proofs
                    .first()
                    .is_some_and(|proof| matches!(proof.source, ProofSource::Standard)) =>
            {
                let (Some(output), Some(iterable)) = (self_type, arguments.first()) else {
                    self.module.error(
                        span,
                        "rydshift: a collection gathered without what it gathers",
                    );
                    return None;
                };
                let value = self.one(arguments, span, out)?;
                let iterator = self.iterator_of(value, &iterable.ty, &call.proofs, span)?;
                self.gathered(iterator, output, &iterable.ty, Some(call), span)
            }
            // `Hash::hash` is the value's witness, handed the hasher's.
            StdTraitMethodName::Hash => {
                let (Some(hashed), Some(hasher)) = (call.proofs.first(), call.proofs.get(1)) else {
                    self.module.error(
                        span,
                        "rydshift: a call of `Hash` without its impl or its hasher's",
                    );
                    return None;
                };
                let witness = self.witness(hashed, span)?;
                let hashing = self.module.witness_type(hasher, span)?;
                let mut values = self.operands(arguments.iter(), out)?;
                values.push(SwiftExpression::Metatype(hashing));
                Some(witness.member("hash").call(values).tried())
            }
            StdTraitMethodName::Hasher(hasher) => {
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: a call of `Hasher` without its impl");
                    return None;
                };
                let witness = self.witness(proof, span)?;
                let values = self.operands(arguments.iter(), out)?;
                let name = method_name(hasher.name(), TraitId::Std(StdTrait::Hasher));
                Some(witness.member(&name).call(values).tried())
            }
            StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::RangeBounds(_) => self.module.unsupported(
                Some(span),
                &format!(
                    "the standard library's `{:?}::{:?}`",
                    method.trait_id, method.method
                ),
            ),
        }
    }

    /// A call of `method` through the witness of the impl it is of, where it goes through one:
    /// an impl a bound hands in or the crate writes, which the witness's method is, and a view
    /// of the standard library's, which its runtime witness is. Nothing within where it does not.
    fn witnessed_call(
        &mut self,
        method: StdTraitMethodName,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Some(proof) = call.proofs.first() else {
            return Some(None);
        };
        let name = match method {
            StdTraitMethodName::From => "from",
            StdTraitMethodName::Into => "into",
            StdTraitMethodName::FromStr => "fromStr",
            StdTraitMethodName::Deref => "deref",
            StdTraitMethodName::IntoIterator => "intoIter",
            StdTraitMethodName::View(ViewTrait::AsRef) => "asRef",
            StdTraitMethodName::View(ViewTrait::AsMut) => "asMut",
            StdTraitMethodName::View(ViewTrait::Borrow) => "borrow",
            StdTraitMethodName::View(ViewTrait::BorrowMut) => "borrowMut",
            StdTraitMethodName::FromIterator => "fromIter",
            StdTraitMethodName::Sum => "sum",
            StdTraitMethodName::Product => "product",
            StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_) => return Some(None),
        };
        let (proof, name) = if handed(proof) {
            (proof, name)
        } else if let StdTraitMethodName::View(view) = method
            && (!view.mutable() || !call.type_arguments.first().is_some_and(changed_in_place))
        {
            // A view of the standard library's is its runtime witness, which takes a mutable
            // one's place as a `MutRef`: a `&mut` of an object of the runtime's is the object.
            (proof, name)
        } else if method == StdTraitMethodName::Into
            && let Some(from) = proof.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::From) && handed(nested)
            })
        {
            // The standard library's `Into` is the `From` it is bound by.
            (from, "from")
        } else {
            return Some(None);
        };
        let mut values = self.operands(arguments.iter(), out)?;
        // What makes a collection, a sum or a product is handed how what it takes is iterated.
        if matches!(
            method,
            StdTraitMethodName::FromIterator
                | StdTraitMethodName::Sum
                | StdTraitMethodName::Product
        ) {
            let (Some(taken), Some(value)) = (call.proofs.get(1), values.pop()) else {
                self.module.error(
                    span,
                    "rydshift: a collection, a sum or a product made by an impl without what it takes",
                );
                return None;
            };
            let value = self.iterated_by(value, taken, method, span)?;
            values.push(value);
            values.push(SwiftExpression::Metatype(
                self.module.witness_type(taken, span)?,
            ));
        }
        Some(Some(
            self.witness(proof, span)?.member(name).call(values).tried(),
        ))
    }

    /// `value`, what a collection, a sum or a product is made of, as the impl `taken` hands it:
    /// refused where what is iterated has a destructor, which nothing the witness is handed runs.
    fn iterated_by(
        &self,
        value: SwiftExpression,
        taken: &Proof,
        method: StdTraitMethodName,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let iterated = if method == StdTraitMethodName::FromIterator {
            self.module
                .given_type(taken, StdAssociatedType::IntoIter, span)?
        } else {
            taken.trait_ref.self_ty.clone()
        };
        // An iterator of the runtime's drops what it holds once it is gathered.
        let gathered = method == StdTraitMethodName::FromIterator && yielded(&iterated).is_some();
        if !gathered && self.module.has_glue(&iterated, span)? {
            return self.module.unsupported(
                Some(span),
                "an iterator with a destructor handed to an impl a bound hands in or the crate writes",
            );
        }
        // A standard iterator is stepped by the runtime's witness of an `Iter` of its items.
        let held = &taken.trait_ref.self_ty;
        if method != StdTraitMethodName::FromIterator
            && let Some(item) = yielded(held)
        {
            let stepped = Runtime::Iter.ty(vec![self.module.swift_type(&item, Some(span))?]);
            if self.module.swift_type(held, Some(span))? != stepped {
                return Some(SwiftExpression::Cast {
                    value: Box::new(value),
                    ty: stepped,
                    cast: Cast::Up,
                });
            }
        }
        Some(value)
    }

    /// `text` parsed as `target` by its `FromStr`, whose impl `proofs` holds first: through its
    /// witness where a bound hands it in or the crate writes it, and as `str::parse` parses a
    /// type of the standard library's otherwise.
    pub(crate) fn parsed_by(
        &self,
        text: SwiftExpression,
        target: Option<&Type>,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let Some(proof) = proofs.first()
            && handed(proof)
        {
            return Some(
                self.witness(proof, span)?
                    .member("fromStr")
                    .call(vec![text])
                    .tried(),
            );
        }
        self.parsed(text, target, span)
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

    /// A `String` of `value`, text of the type `ty`: a copy of a `str`'s bytes, or of a
    /// `String`'s.
    pub(super) fn owned_text(&self, value: SwiftExpression, ty: Option<&Type>) -> SwiftExpression {
        let text =
            if ty.is_some_and(|ty| matches!(ty.peel_references(), Type::Std(StdType::String, _))) {
                value.member("str")
            } else {
                value
            };
        Runtime::RustString.value().call(vec![text])
    }
}
