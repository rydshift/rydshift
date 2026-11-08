//! Methods of the standard library's traits, called by name: `Index::index`, `From::from`,
//! `ToString::to_string` and their kin, by the impl their proof selects.

use rydshift_ir::call::{Call, Proof, ProofSource, StdTraitMethod, StdTraitMethodName, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::indexing::Access;
use crate::body::Lowering;
use crate::items::names::method_name;
use crate::items::objects::errors::boxes_error;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::mutable_reference_is_object;
use crate::witnesses::calls::handed;
use rydshift_ir::located::handed_location;

/// Whether `ty`, a type behind any references, is text: a `str` or a `String`.
fn text(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Str | Type::Std(StdType::String, _)
    )
}

/// Whether the standard library's `to_string` of `ty` is its text made a string: `String`, and
/// `str` through as many as twelve shared references.
fn text_to_string(ty: &Type) -> bool {
    let mut depth = 0_usize;
    let mut current = ty;
    while let Type::Reference {
        mutable: false,
        pointee,
    } = current
    {
        depth = depth.saturating_add(1);
        current = pointee;
    }
    (*current == Type::Str && depth <= 12)
        || (matches!(current, Type::Std(StdType::String, _)) && depth == 0)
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
                    return self.index_mut(base, index, handed_location(call), span, out);
                }
                self.indexed(base, index, Access::Read, handed_location(call), span, out)
            }
            StdTraitMethodName::From | StdTraitMethodName::Into => {
                // `Into` hands its caller to `From::from`, which tracks none in an impl that is
                // translated: its location is handed to nothing.
                self.caller_consumed = true;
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
                // A `Box<dyn Error>` is made of text or of an error, which it then owns.
                if target.is_some_and(boxes_error)
                    && let Some(source) = arguments.first()
                {
                    let value = self.one(arguments, span, out)?;
                    return self.boxed_error(value, &source.ty, &call.proofs, span, out);
                }
                let (source, target) = self.conversion(target, arguments, span)?;
                let value = self.one(arguments, span, out)?;
                self.converted(value, source, target, &call.proofs, call.layouts, span)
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
            StdTraitMethodName::ToString if self_type.is_some_and(text_to_string) => {
                let value = self.one(arguments, span, out)?;
                Some(self.owned_text(value, self_type))
            }
            StdTraitMethodName::ToOwned if self_type.is_some_and(text) => {
                let value = self.one(arguments, span, out)?;
                Some(self.owned_text(value, self_type))
            }
            StdTraitMethodName::ToString => {
                let Some(display) = call.proofs.first().and_then(|proof| proof.nested.first())
                else {
                    self.module.error(
                        span,
                        "rydshift: a standard `ToString` call has no nested `Display` proof",
                    );
                    return None;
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
                Some(if mutable_reference_is_object(pointee) {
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
            // A pin of a shared reference is the reference, and a pinned box the box, whose value
            // is what it pins.
            StdTraitMethodName::Deref
                if let Some(Type::Std(StdType::Pin, pinned)) = self_type
                    && let Some(Type::Reference { mutable: false, .. }) = pinned.first() =>
            {
                self.one(arguments, span, out)
            }
            StdTraitMethodName::Deref
                if let Some(Type::Std(StdType::Pin, pinned)) = self_type
                    && let Some(Type::Std(StdType::Box, _)) = pinned.first() =>
            {
                Some(self.one(arguments, span, out)?.member("value"))
            }
            // A `ManuallyDrop` is the value it holds.
            StdTraitMethodName::Deref
                if matches!(self_type, Some(Type::Std(StdType::ManuallyDrop, _))) =>
            {
                self.one(arguments, span, out)
            }
            StdTraitMethodName::DerefMut
                if let Some(Type::Std(StdType::ManuallyDrop, held)) = self_type =>
            {
                let lent = self.one(arguments, span, out)?;
                Some(if held.first().is_some_and(mutable_reference_is_object) {
                    lent.member("value")
                } else {
                    lent
                })
            }
            // A box is an object whose `value` is the place it owns. A mutable borrow of an
            // object held there is the object; one of a value is a `MutRef` to the field.
            StdTraitMethodName::DerefMut
                if let Some(Type::Std(StdType::Box, held)) = self_type
                    && let Some(held) = held.first() =>
            {
                let boxed = self.one(arguments, span, out)?;
                let place = boxed.member("value");
                if changed_in_place(held) {
                    Some(place)
                } else {
                    self.place_reference(place, held, span)
                }
            }
            StdTraitMethodName::Deref
                if let Some(asserted @ Type::Std(StdType::AssertUnwindSafe, _)) = self_type =>
            {
                Some(
                    self.module
                        .asserted_field(self.one(arguments, span, out)?, asserted),
                )
            }
            StdTraitMethodName::DerefMut
                if let Some(asserted @ Type::Std(StdType::AssertUnwindSafe, held)) = self_type =>
            {
                let lent = self.one(arguments, span, out)?;
                if crate::types::erased_assertion(asserted) {
                    self.module.asserted_field_place(lent, asserted, span)
                } else if held.first().is_some_and(mutable_reference_is_object) {
                    Some(lent.member("value").member("_0"))
                } else {
                    Some(
                        Runtime::AssertUnwindSafe
                            .value()
                            .member("lent")
                            .call(vec![lent]),
                    )
                }
            }
            StdTraitMethodName::Format(_) => self.formatted(call, arguments, span, out),
            StdTraitMethodName::Write(written) => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let (Some(writer), Some(value)) = (values.next(), values.next()) else {
                    self.module
                        .error(span, "rydshift: a write without its writer and value");
                    return None;
                };
                let name = match written {
                    Written::Arguments => "writeFmt",
                    Written::Text => "writeStr",
                    Written::Char => "writeChar",
                };
                Some(writer.member(name).call(vec![value]).tried())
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
                            | StdType::RwLockWriteGuard
                            | StdType::PeekMut,
                        _
                    ))
                ) =>
            {
                Some(self.one(arguments, span, out)?.member("value"))
            }
            // A heap's guard sets the rest of the heap aside as it lends the greatest mutably;
            // a `&mut` of the guard is the guard.
            StdTraitMethodName::DerefMut
                if let Some(Type::Std(StdType::PeekMut, held)) = self_type =>
            {
                let place = self
                    .one(arguments, span, out)?
                    .member("place")
                    .call(Vec::new());
                Some(if held.first().is_some_and(mutable_reference_is_object) {
                    place.member("value")
                } else {
                    place
                })
            }
            // The guard is reached through the `MutRef` of it a `&mut` of one is; a `&mut` of
            // the slice it guards is a window of its place.
            StdTraitMethodName::DerefMut
                if let Some(Type::Std(
                    StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard,
                    held,
                )) = self_type =>
            {
                let guard = self.one(arguments, span, out)?.member("value");
                Some(match held.first() {
                    Some(Type::Slice(_)) => Runtime::MutSlice
                        .value()
                        .call_labelled("slice", guard.member("place")),
                    Some(held) if mutable_reference_is_object(held) => guard.member("value"),
                    Some(_) | None => guard.member("place"),
                })
            }
            // A `Cow` derefs to what it borrows, or to a borrow of what it owns.
            StdTraitMethodName::Deref if matches!(self_type, Some(Type::Std(StdType::Cow, _))) => {
                self.cow_deref(call, arguments, span, out)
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
            StdTraitMethodName::IntoIterator
                if matches!(self_type, Some(Type::Std(StdType::Result, _))) =>
            {
                let value = self.one(arguments, span, out)?;
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                self.result_items(value, iterable, true, span, out)
            }
            // A standard mutable view, of what its impl views as.
            StdTraitMethodName::View(view) if view.mutable() => {
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: a mutable view without its impl");
                    return None;
                };
                let lent = self.one(arguments, span, out)?;
                self.mutable_view(lent, view, proof, span)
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
            // What the standard library's `ToOwned` makes, a clone or a vector of clones, is
            // dropped as far as it was made where a clone panics.
            StdTraitMethodName::ToOwned => {
                let (Some(proof), Some(borrowed)) = (call.proofs.first(), self_type) else {
                    self.module
                        .error(span, "rydshift: a call of `ToOwned` without its impl");
                    return None;
                };
                let owned = match borrowed {
                    Type::Slice(element) => Type::Std(StdType::Vec, vec![element.as_ref().clone()]),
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
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Adt(..)
                    | Type::Std(..)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Host(_) => borrowed.clone(),
                };
                let witness = self.module.owned_witness(proof, span)?;
                let value = self.one(arguments, span, out)?;
                let dropping = self
                    .glue_drop(&owned, span)?
                    .unwrap_or(SwiftExpression::Literal(Literal::Nil));
                Some(
                    SwiftExpression::TypeName(witness)
                        .member("toOwned")
                        .call(vec![value, dropping])
                        .tried(),
                )
            }
            StdTraitMethodName::Source => {
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: a call of `Error::source` without its impl");
                    return None;
                };
                self.error_source(proof, arguments, span, out)
            }
            StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::RangeBounds(_) => self.module.unsupported(
                Some(span),
                &format!(
                    "the standard library's `{:?}::{:?}`",
                    method.trait_id, method.method
                ),
            ),
            // `witnessed_call` handles every valid `Any::type_id` before this match. rustc
            // always selects its `Any` impl, so reaching here means the IR lost that proof.
            StdTraitMethodName::TypeId => {
                self.module.error(
                    span,
                    "rydshift: an `Any::type_id` call reached Swift without its proof",
                );
                None
            }
            StdTraitMethodName::RangeBounds(_) => {
                self.module.error(
                    span,
                    "rydshift: a resolved `RangeBounds` method bypassed witness dispatch",
                );
                None
            }
        }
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
}
