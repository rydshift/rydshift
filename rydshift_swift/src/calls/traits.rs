//! Methods of the standard library's traits, called by name: `Index::index`, `From::from`,
//! `ToString::to_string` and their kin, by the impl their proof selects.

use rydshift_ir::call::std_methods::{StdTraitMethod, StdTraitMethodName};
use rydshift_ir::call::{Call, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

mod conversions;
mod owned;
mod parsed;

use super::indexing::{Access, IndexSite};
use crate::body::Lowering;
use crate::items::names::method_name;
use crate::items::objects::ErrorMethod;
use crate::items::objects::made::unwritten;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::{changed_in_place, mutable_reference_is_object};
use rydshift_ir::located::handed_location;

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
                    // A trait object lends through its own witness, by the impl its vtable holds.
                    if let Some(proof) = call.proofs.first()
                        && matches!(proof.source, ProofSource::Vtable { .. })
                    {
                        return self.object_index_mut(base, index, handed_location(call), proof, span, out);
                    }
                    return self.index_mut(base, index, handed_location(call), call.proofs.first(), span, out);
                }
                self.indexed(
                    IndexSite {
                        base,
                        index,
                        caller: handed_location(call),
                    },
                    Access::Read,
                    call.proofs.first(),
                    span,
                    out,
                )
            }
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto => {
                self.std_conversion(method.method, call, arguments, span, out)
            }
            StdTraitMethodName::FromStr => {
                let text = self.one(arguments, span, out)?;
                self.parsed(text, self_type, span)
            }
            StdTraitMethodName::ToString => self.std_to_string(call, arguments, span, out),
            StdTraitMethodName::ToOwned => self.std_to_owned(call, arguments, span, out),
            StdTraitMethodName::CloneInto => self.std_clone_into(call, arguments, span, out),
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
            // A box of a function is the function's `Owning`, which holds no `value`.
            StdTraitMethodName::Deref
                if let Some(Type::Std(StdType::Pin, pinned)) = self_type
                    && let Some(Type::Std(StdType::Box, boxed)) = pinned.first() =>
            {
                let pin = self.one(arguments, span, out)?;
                Some(
                    if boxed
                        .first()
                        .is_some_and(|held| self.module.callable_signature(held).is_some())
                    {
                        pin
                    } else {
                        pin.member("value")
                    },
                )
            }
            // A buffer of text or of a path is the vector of the bytes it dereferences to, and a
            // `CString` the bytes of the `CStr` it dereferences to.
            StdTraitMethodName::Deref | StdTraitMethodName::DerefMut
                if matches!(self_type, Some(Type::Std(StdType::Path(path), _)) if path.is_text()) =>
            {
                self.one(arguments, span, out)
            }
            StdTraitMethodName::Deref
                if matches!(self_type, Some(Type::Std(StdType::CStr(text), _)) if text.is_text()) =>
            {
                self.one(arguments, span, out)
            }
            // A buffer of vectored io is the slice of bytes it views, which a `&mut` of the
            // buffer is the place of.
            StdTraitMethodName::Deref
                if matches!(
                    self_type,
                    Some(Type::Std(StdType::IoSlice | StdType::IoSliceMut, _))
                ) =>
            {
                self.one(arguments, span, out)
            }
            StdTraitMethodName::DerefMut
                if matches!(self_type, Some(Type::Std(StdType::IoSliceMut, _))) =>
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
                if mutable_reference_is_object(held) {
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
            // What reads through its witness went through `witnessed_call`: the rest are adapters.
            StdTraitMethodName::IoRead(_) | StdTraitMethodName::BufRead(_) => {
                self.read_adapter(method.method, call, arguments, span, out)
            }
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
            // `DerefMut` lends the text to be written; `Deref` reads it.
            StdTraitMethodName::DerefMut
                if matches!(self_type, Some(Type::Std(StdType::String, _))) =>
            {
                Some(self.one(arguments, span, out)?.member("lentStr").call(Vec::new()))
            }
            StdTraitMethodName::Deref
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
            // A lazy cell derefs to the value it makes the first time.
            StdTraitMethodName::Deref
                if matches!(
                    self_type,
                    Some(Type::Std(StdType::LazyCell | StdType::LazyLock, _))
                ) =>
            {
                Some(self.one(arguments, span, out)?.member("force").call(Vec::new()).tried())
            }
            StdTraitMethodName::DerefMut
                if let Some(Type::Std(StdType::LazyCell | StdType::LazyLock, held)) = self_type =>
            {
                let name = if held.first().is_some_and(changed_in_place) {
                    "forceMutObject"
                } else {
                    "forceMut"
                };
                Some(self.one(arguments, span, out)?.member(name).call(Vec::new()).tried())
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
                // A hasher that is a `&mut` itself, as a `&mut dyn Hasher` is, comes as that
                // reference, which the `&mut` the call hands is of: a place generic code only
                // reads, as it has no hasher of its own to write to it.
                let mut values = match arguments {
                    [value, state] if state.ty == hasher.trait_ref.self_ty => {
                        let value = self.value(value, out)?;
                        let state_value = self.value(state, out)?;
                        let held = self.spill(state_value, out);
                        vec![value, unwritten(held, self.ty(&state.ty, span)?)]
                    }
                    _ => self.operands(arguments.iter(), out)?,
                };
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
            StdTraitMethodName::Source => {
                self.error_call(ErrorMethod::Source, call, arguments, span, out)
            }
            StdTraitMethodName::Description => {
                self.error_call(ErrorMethod::Description, call, arguments, span, out)
            }
            StdTraitMethodName::Cause => {
                self.error_call(ErrorMethod::Cause, call, arguments, span, out)
            }
            StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            // Each of these is lowered by the family of what it is called on, or through its
            // witness, before this match.
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::Seek(_) => {
                self.module.error(
                    span,
                    "rydshift: a method of a trait of the standard library's its family did not lower",
                );
                None
            }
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
            StdTraitMethodName::Wake(_) => {
                self.module.error(
                    span,
                    "rydshift: a `Wake` method call bypassed witness dispatch",
                );
                None
            }
            StdTraitMethodName::Report => {
                self.module.error(
                    span,
                    "rydshift: a `Termination::report` call bypassed witness dispatch",
                );
                None
            }
            StdTraitMethodName::Descriptor(_) => {
                self.module.error(
                    span,
                    "rydshift: a call of a method of a trait of descriptors bypassed witness dispatch",
                );
                None
            }
            StdTraitMethodName::BuildHasher | StdTraitMethodName::HashOne => {
                self.module.error(
                    span,
                    "rydshift: a `BuildHasher` method call bypassed witness dispatch",
                );
                None
            }
        }
    }
}
