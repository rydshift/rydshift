//! The witness of an impl a trait object's vtable proves, which generic code is handed: the
//! object's own of its trait, a supertrait's, `Error`'s, `Iterator`'s and its formatting's, and
//! the runtime's of an object of a trait of the standard library's.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::holding::HeldTypes;
use super::shape::Formatted;
use super::standard_kinds::Standard;
use super::{ANY_WITNESS, ERROR_WITNESS, ITERATOR_VIEW, WITNESS};
use crate::SwiftCodegen;
use crate::runtime::dyn_witness::DynWitness;
use crate::runtime::{Descriptors, LentDescriptor, Reading, Runtime, Viewed};
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of an impl for a trait object that `proof` proves by the object's vtable: the
    /// object's `Witness` for its own trait, and its `Display` or `Debug` for a supertrait of
    /// `std::fmt`'s it has itself.
    pub(crate) fn object_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let (ProofSource::Vtable { supertraits, .. }, Type::TraitObject(object)) =
            (&proof.source, &proof.trait_ref.self_ty)
        else {
            self.error(
                span,
                "rydshift: a vtable proof handed as a witness is not of a trait object",
            );
            return None;
        };
        match (proof.trait_ref.trait_id, object.trait_id) {
            // A supertrait's is the witness of it the object's namespace declares.
            (TraitId::User(_), TraitId::User(owner)) if !supertraits.is_empty() => {
                let shape = self.object_shape_at(owner, Some(span))?;
                if !shape.complete {
                    return self.unsupported(
                        Some(span),
                        "the impl of a supertrait for a trait object whose vtable does not hold all of it",
                    );
                }
                let name = self.reached_witness_name(&shape, supertraits, span)?;
                Some(self.object_namespace_type(owner, Some(span))?.member(
                    &name,
                    self.object_witness_arguments(&shape, object, proof, span)?,
                ))
            }
            (TraitId::User(symbol), TraitId::User(_) | TraitId::Std(_)) => {
                let shape = self.object_shape_at(symbol, Some(span))?;
                if !supertraits.is_empty() || !shape.complete {
                    return self.unsupported(
                        Some(span),
                        "the impl of a trait for a trait object whose vtable does not hold all of it",
                    );
                }
                Some(self.object_namespace_type(symbol, Some(span))?.member(
                    WITNESS,
                    self.object_witness_arguments(&shape, object, proof, span)?,
                ))
            }
            // A `dyn Error` is its own `Error`.
            (TraitId::Std(StdTrait::Error), TraitId::Std(StdTrait::Error))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Dyn(DynWitness::Error)
                        .ty(Vec::new())
                        .member("Error", Vec::new()),
                )
            }
            // A `dyn io::Write` dispatches through the closures captured from its concrete witness.
            (TraitId::Std(StdTrait::IoWrite), TraitId::Std(StdTrait::IoWrite))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Dyn(DynWitness::IoWrite)
                        .ty(Vec::new())
                        .member("Write", Vec::new()),
                )
            }
            // A `dyn io::Read`, `dyn io::BufRead` and `dyn io::Seek` read through the closures
            // captured from the concrete reader's witnesses; a `dyn BufRead` reads as its `Read`
            // supertrait too.
            (TraitId::Std(StdTrait::IoRead), TraitId::Std(StdTrait::IoRead))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Reading(Reading::DynIoRead)
                        .ty(Vec::new())
                        .member("Read", Vec::new()),
                )
            }
            (
                TraitId::Std(StdTrait::IoRead | StdTrait::BufRead),
                TraitId::Std(StdTrait::BufRead),
            ) => {
                let member = if proof.trait_ref.trait_id == TraitId::Std(StdTrait::IoRead) {
                    "Read"
                } else {
                    "BufRead"
                };
                Some(
                    Runtime::Reading(Reading::DynBufRead)
                        .ty(Vec::new())
                        .member(member, Vec::new()),
                )
            }
            (TraitId::Std(StdTrait::Seek), TraitId::Std(StdTrait::Seek))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Reading(Reading::DynSeek)
                        .ty(Vec::new())
                        .member("Seek", Vec::new()),
                )
            }
            // A view's object views through the concrete type's witness, and a `dyn BorrowMut`
            // borrows as its `Borrow` supertrait too; a `dyn ToString` writes through its own.
            (TraitId::Std(StdTrait::View(view)), TraitId::Std(StdTrait::View(owner)))
                if view == owner && supertraits.is_empty() =>
            {
                let standard = Standard::View(owner);
                Some(
                    self.standard_object_type(standard, object, Some(span))?
                        .member(view_witness(view), Vec::new()),
                )
            }
            (
                TraitId::Std(StdTrait::View(ViewTrait::Borrow)),
                TraitId::Std(StdTrait::View(ViewTrait::BorrowMut)),
            ) => Some(
                self.standard_object_type(
                    Standard::View(ViewTrait::BorrowMut),
                    object,
                    Some(span),
                )?
                .member(view_witness(ViewTrait::Borrow), Vec::new()),
            ),
            (TraitId::Std(StdTrait::ToString), TraitId::Std(StdTrait::ToString))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Dyn(DynWitness::ToString)
                        .ty(Vec::new())
                        .member("ToString", Vec::new()),
                )
            }
            (
                TraitId::Std(StdTrait::Descriptor(asked)),
                TraitId::Std(StdTrait::Descriptor(owner)),
            ) if asked == owner
                && supertraits.is_empty()
                && let Some(lent) = LentDescriptor::of(owner) =>
            {
                Some(
                    Runtime::Descriptors(Descriptors::Object(lent))
                        .ty(Vec::new())
                        .member(lent.witness_name(), Vec::new()),
                )
            }
            // A compound assignment's object assigns through its own witness of its operator.
            (TraitId::Std(StdTrait::Assign(op)), TraitId::Std(StdTrait::Assign(owner)))
                if op == owner =>
            {
                let Some(name) = crate::witnesses::operators::assign_name(op) else {
                    self.error(span, "rydshift: a compound assignment's object of an operator that assigns nothing");
                    return None;
                };
                Some(
                    self.standard_object_type(Standard::Assign(op), object, Some(span))?
                        .member(&name, Vec::new()),
                )
            }
            // An object of a trait whose methods take the value by value only holds the value,
            // which Rust never moves: its impl is the runtime's, never called, generic at the
            // types the object fixes, and of an `IntoIterator`, at the impl of `Iterator` of what
            // it makes, which the vtable proof carries.
            (TraitId::Std(asked), TraitId::Std(owner))
                if asked == owner && asked.object_only_holds() && supertraits.is_empty() =>
            {
                let types = HeldTypes::of_object(object);
                let iterated = if asked == StdTrait::IntoIterator {
                    let Some(iterated) = proof.nested.first() else {
                        self.error(
                            span,
                            "rydshift: a trait object's vtable proof without the impl of a bound of its associated type",
                        );
                        return None;
                    };
                    Some(self.witness_type(iterated, span)?)
                } else {
                    None
                };
                self.holding_witness(
                    asked,
                    Runtime::Dyn(DynWitness::Auto).ty(Vec::new()),
                    &types,
                    iterated,
                    span,
                )
            }
            // A supertrait whose methods take the value by value the object holds: its impl is
            // the runtime's, never called, of the object.
            (TraitId::Std(asked), TraitId::User(owner))
                if asked.object_only_holds()
                    && supertraits.last().map(|step| step.trait_id)
                        == Some(TraitId::Std(asked)) =>
            {
                self.held_object_witness(owner, object, supertraits, asked, proof, span)
            }
            // What makes a hasher makes it by the impl it was made of, and the hasher it makes is
            // stepped by that hasher's impl, which the vtable proof carries.
            (TraitId::Std(StdTrait::BuildHasher), TraitId::Std(StdTrait::BuildHasher))
                if supertraits.is_empty() =>
            {
                let Some(hashing) = proof.nested.first() else {
                    self.error(
                        span,
                        "rydshift: a trait object's vtable proof without the impl of a bound of its associated type",
                    );
                    return None;
                };
                Some(
                    self.standard_object_type(Standard::BuildHasher, object, Some(span))?
                        .member("BuildHasher", vec![self.witness_type(hashing, span)?]),
                )
            }
            // A comparison's, a dereference's or an index's object is its own impl of its trait
            // and of the supertrait it stands on.
            (TraitId::Std(asked), TraitId::Std(owner))
                if let Some(standard) = Standard::of(owner)
                    && let Some(member) = standard.own_witness(asked) =>
            {
                Some(
                    self.standard_object_type(standard, object, Some(span))?
                        .member(member, Vec::new()),
                )
            }
            // A `dyn fmt::Write` dispatches through the closures captured from its concrete witness.
            (TraitId::Std(StdTrait::FmtWrite), TraitId::Std(StdTrait::FmtWrite))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Dyn(DynWitness::FmtWrite)
                        .ty(Vec::new())
                        .member("Write", Vec::new()),
                )
            }
            // A `dyn Hasher` dispatches through the closures captured from its concrete witness.
            (TraitId::Std(StdTrait::Hasher), TraitId::Std(StdTrait::Hasher))
                if supertraits.is_empty() =>
            {
                Some(
                    Runtime::Dyn(DynWitness::Hasher)
                        .ty(Vec::new())
                        .member("Hasher", Vec::new()),
                )
            }
            (TraitId::Std(StdTrait::Fmt(format)), TraitId::Std(StdTrait::Fmt(owner)))
                if format == owner && supertraits.is_empty() =>
            {
                let standard = Standard::of(StdTrait::Fmt(owner))?;
                Some(
                    standard
                        .runtime()
                        .ty(Vec::new())
                        .member(Standard::format_witness(format), Vec::new()),
                )
            }
            // An object of the runtime's is its own `Display` or `Debug`, where it has it.
            (TraitId::Std(_), TraitId::Std(owner))
                if let Some(formatted) = Formatted::of(proof.trait_ref.trait_id)
                    && let Some(standard) = Standard::of(owner)
                    && standard.formats().contains(&formatted) =>
            {
                Some(
                    standard
                        .runtime()
                        .ty(Vec::new())
                        .member(formatted.witness(), Vec::new()),
                )
            }
            // `Any` of an object is asked of the value, of which it gives the identity of the value
            // it was made of, apart from that of the object's type, which the proof carries.
            (TraitId::Std(StdTrait::Any), TraitId::Std(StdTrait::Any))
                if supertraits.is_empty() =>
            {
                let identity = self.object_identity(proof, span)?;
                Some(
                    Runtime::Dyn(DynWitness::Any)
                        .ty(Vec::new())
                        .member("Vtable", vec![identity]),
                )
            }
            (TraitId::Std(StdTrait::Any), TraitId::User(owner))
                if supertraits.last().map(|step| step.trait_id)
                    == Some(TraitId::Std(StdTrait::Any)) =>
            {
                let shape = self.object_shape_at(owner, Some(span))?;
                if !self.object_holds_any(&shape) {
                    self.error(span, "rydshift: a supertrait a trait object does not hold");
                    return None;
                }
                let mut arguments = self.object_arguments(&shape, object, Some(span))?;
                arguments.push(self.object_identity(proof, span)?);
                Some(
                    self.object_namespace_type(owner, Some(span))?
                        .member(ANY_WITNESS, arguments),
                )
            }
            // An `Error` supertrait's is the object's own, which its namespace declares.
            (TraitId::Std(StdTrait::Error), TraitId::User(owner))
                if supertraits.last().map(|step| step.trait_id)
                    == Some(TraitId::Std(StdTrait::Error)) =>
            {
                let shape = self.object_shape_at(owner, Some(span))?;
                if !shape.errors {
                    self.error(span, "rydshift: a supertrait a trait object does not hold");
                    return None;
                }
                Some(self.object_namespace_type(owner, Some(span))?.member(
                    ERROR_WITNESS,
                    self.object_arguments(&shape, object, Some(span))?,
                ))
            }
            // A supertrait of the standard library's the object views the value as is the
            // runtime's impl of it, through the namespace's view of the object (`viewed.rs`).
            (TraitId::Std(asked), TraitId::User(owner))
                if Formatted::of(proof.trait_ref.trait_id).is_none()
                    && let Some(witness) = self.viewed_object_witness(
                        owner,
                        object,
                        supertraits,
                        asked,
                        proof,
                        span,
                    )? =>
            {
                Some(witness)
            }
            // An `Iterator` supertrait's is the runtime's, which steps the object through the view
            // of it its namespace declares.
            (
                TraitId::Std(
                    asked @ (StdTrait::Iterator
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator),
                ),
                TraitId::User(owner),
            ) if supertraits.last().map(|step| step.trait_id) == Some(TraitId::Std(asked)) => {
                let shape = self.object_shape_at(owner, Some(span))?;
                Some(Runtime::Viewed(iterating_object(asked)).ty(vec![
                    self.object_namespace_type(owner, Some(span))?.member(
                        ITERATOR_VIEW,
                        self.object_arguments(&shape, object, Some(span))?,
                    ),
                ]))
            }
            (TraitId::Std(_), TraitId::User(owner))
                if let Some(formatted) = Formatted::of(proof.trait_ref.trait_id) =>
            {
                let shape = self.object_shape_at(owner, Some(span))?;
                if supertraits.last().map(|step| step.trait_id) != Some(formatted.trait_id())
                    || !shape.formats.contains(&formatted)
                {
                    return self.unsupported(
                        Some(span),
                        "the formatting of a trait object by a supertrait of its trait's supertraits",
                    );
                }
                Some(self.object_namespace_type(owner, Some(span))?.member(
                    formatted.witness(),
                    self.object_arguments(&shape, object, Some(span))?,
                ))
            }
            (TraitId::Std(_), TraitId::User(_) | TraitId::Std(_)) => {
                self.unsupported(Some(span), "an impl a generic item is handed")
            }
        }
    }

    /// The witness of `Any` of the trait object's type itself, which `proof`, the object's `Any`,
    /// carries last.
    fn object_identity(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let Some(identity) = proof.nested.last() else {
            self.error(
                span,
                "rydshift: a trait object's `Any` without the identity of the object's type",
            );
            return None;
        };
        self.witness_type(identity, span)
    }
}

/// The name of the witness of `view` an object of the runtime's holds.
pub(super) const fn view_witness(view: ViewTrait) -> &'static str {
    match view {
        ViewTrait::AsRef => "AsRef",
        ViewTrait::Borrow => "Borrow",
        ViewTrait::AsMut => "AsMut",
        ViewTrait::BorrowMut => "BorrowMut",
    }
}

/// The runtime's impl of the iterator trait `asked` of a trait object whose trait has it as a
/// supertrait, through the view of the object its namespace declares.
pub(super) fn iterating_object(asked: StdTrait) -> Viewed {
    if asked == StdTrait::DoubleEndedIterator {
        Viewed::BackIteratingObject
    } else if asked == StdTrait::ExactSizeIterator {
        Viewed::ExactIteratingObject
    } else {
        Viewed::IteratingObject
    }
}
