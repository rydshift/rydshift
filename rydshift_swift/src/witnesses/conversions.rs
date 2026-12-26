//! The witnesses of the standard library's impls of the traits generic code converts, borrows and
//! iterates through: the runtime's, by the types they are of. This module chooses the module of
//! each and has those of `From`, `Into`, `TryFrom`, `TryInto` and `FromStr`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::non_zero::held_integer;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::calls::net::net_runtime_of;
use crate::runtime::{PlacedName, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::{float, integer};

mod arrays;
mod boxed_text;
mod from;
pub(super) mod net;
mod owned_text;
mod shaped;
mod shared;

/// A trait of the standard library whose impls of its own have their witness here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Library {
    From,
    Into,
    TryFrom,
    TryInto,
    FromStr,
    ToString,
    ToOwned,
    View(ViewTrait),
    Deref,
    DerefMut,
    Index,
    IndexMut,
    IntoIterator,
    FromIterator,
    DoubleEndedIterator,
    ExactSizeIterator,
    Sum,
    Product,
    Extend,
    RangeBounds,
    SliceIndex,
    Error,
    Any,
    Try,
    FromResidual,
    Residual,
}

impl Library {
    pub(super) fn of(trait_id: TraitId) -> Option<Library> {
        let TraitId::Std(std_trait) = trait_id else {
            return None;
        };
        if let StdTrait::View(view) = std_trait {
            return Some(Library::View(view));
        }
        [
            (StdTrait::From, Library::From),
            (StdTrait::Into, Library::Into),
            (StdTrait::TryFrom, Library::TryFrom),
            (StdTrait::TryInto, Library::TryInto),
            (StdTrait::FromStr, Library::FromStr),
            (StdTrait::ToString, Library::ToString),
            (StdTrait::ToOwned, Library::ToOwned),
            (StdTrait::Deref, Library::Deref),
            (StdTrait::DerefMut, Library::DerefMut),
            (StdTrait::Index, Library::Index),
            (StdTrait::IndexMut, Library::IndexMut),
            (StdTrait::IntoIterator, Library::IntoIterator),
            (StdTrait::FromIterator, Library::FromIterator),
            (StdTrait::DoubleEndedIterator, Library::DoubleEndedIterator),
            (StdTrait::ExactSizeIterator, Library::ExactSizeIterator),
            (StdTrait::Sum, Library::Sum),
            (StdTrait::Product, Library::Product),
            (StdTrait::Extend, Library::Extend),
            (StdTrait::RangeBounds, Library::RangeBounds),
            (StdTrait::SliceIndex, Library::SliceIndex),
            (StdTrait::Error, Library::Error),
            (StdTrait::Any, Library::Any),
            (StdTrait::Try, Library::Try),
            (StdTrait::FromResidual, Library::FromResidual),
            (StdTrait::Residual, Library::Residual),
        ]
        .into_iter()
        .find(|(known, _)| *known == std_trait)
        .map(|(_, library)| library)
    }

    /// The associated type the runtime's protocol names the trait's parameter as, where it names
    /// it, and whether it is a `&mut` of the parameter: what `From` and `TryFrom` convert from,
    /// what `Into`, `TryInto`, `AsRef` and `Borrow` give, what `AsMut` and `BorrowMut` lend, what
    /// `Index` takes, what `FromIterator`, `Sum`, `Product` and `Extend` take the items of, and
    /// what `RangeBounds` bounds.
    pub(super) fn parameter(self) -> Option<(&'static str, Lending)> {
        match self {
            Library::From | Library::TryFrom => Some(("Source", Lending::Value)),
            Library::Into | Library::TryInto | Library::View(ViewTrait::AsRef) => {
                Some(("Target", Lending::Value))
            }
            Library::View(ViewTrait::Borrow) => Some(("Borrowed", Lending::Value)),
            Library::View(ViewTrait::AsMut | ViewTrait::BorrowMut) => {
                Some(("Lent", Lending::Mutable))
            }
            Library::Index | Library::IndexMut => Some(("Idx", Lending::Value)),
            Library::FromIterator | Library::Sum | Library::Product | Library::Extend => {
                Some(("Item", Lending::Value))
            }
            Library::RangeBounds => Some(("Bounded", Lending::Value)),
            Library::FromResidual => Some(("Residual", Lending::Value)),
            Library::Residual => Some(("Output", Lending::Value)),
            Library::SliceIndex => Some(("Container", Lending::Value)),
            Library::FromStr
            | Library::ToString
            | Library::ToOwned
            | Library::Deref
            | Library::DerefMut
            | Library::IntoIterator
            | Library::DoubleEndedIterator
            | Library::ExactSizeIterator
            | Library::Error
            | Library::Any
            | Library::Try => None,
        }
    }
}

/// What a protocol's associated type of a trait's parameter is of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Lending {
    /// The parameter itself.
    Value,
    /// A `&mut` of the parameter, which Swift holds by what it borrows.
    Mutable,
}

impl Lending {
    /// The type the associated type is, of the trait's parameter `argument`.
    pub(super) fn of(self, argument: &Type) -> Type {
        match self {
            Lending::Value => argument.clone(),
            Lending::Mutable => Type::Reference {
                mutable: true,
                pointee: Ty::new(argument.clone()),
            },
        }
    }
}

impl SwiftCodegen<'_> {
    /// The runtime's witness of the impl of `library` of the standard library's that `proof`
    /// selects.
    pub(super) fn library_witness(
        &self,
        library: Library,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        match library {
            Library::From => {
                let own = self.witness_from(proof, span)?;
                let own = match proof.trait_ref.types().next() {
                    Some(source) => {
                        self.cow_conversion(own, source, PlacedName::FromHeldCow, span)?
                    }
                    None => own,
                };
                self.cow_conversion(own, held, PlacedName::IntoHeldCow, span)
            }
            Library::Into => self.witness_into(proof, span),
            Library::TryFrom => self.witness_try_from(proof, span),
            Library::TryInto => self.witness_try_into(proof, span),
            Library::FromStr => self.witness_from_str(held, span),
            Library::ToString => self.witness_to_string(proof, span),
            Library::ToOwned => self.owned_witness(proof, span),
            Library::View(ViewTrait::AsRef | ViewTrait::Borrow) | Library::Deref
                if let Some(witness) = self.placed_cow_witness(proof, span) =>
            {
                witness
            }
            Library::View(view) => {
                let own = self.view_witness(view, proof, span)?;
                self.placed_witness(library, proof, own, span)
            }
            Library::Deref if let Some(pointer) = proof.pinned_pointer(StdTrait::Deref) => {
                self.witness_type(pointer, span)
            }
            Library::DerefMut if let Some(pointer) = proof.pinned_pointer(StdTrait::DerefMut) => {
                self.witness_type(pointer, span)
            }
            Library::Deref => {
                let own = self.deref_witness(held, &proof.nested, span)?;
                self.placed_witness(library, proof, own, span)
            }
            Library::DerefMut => {
                let own = self.deref_mut_witness(held, span)?;
                self.placed_witness(library, proof, own, span)
            }
            Library::Index | Library::IndexMut => {
                let own =
                    match self.generic_index_witness(proof, library == Library::IndexMut, span) {
                        Some(witness) => witness,
                        None => self.witness_index(library, proof, span),
                    }?;
                let placed = self.placed_witness(library, proof, own, span)?;
                self.keyed_witness(proof, placed, span)
            }
            Library::SliceIndex => self.slice_index_witness(proof, span),
            Library::IntoIterator => self.witness_into_iterator(proof, span),
            Library::FromIterator => self.witness_from_iterator(proof, span),
            Library::DoubleEndedIterator => self.double_ended_witness(proof, span),
            Library::ExactSizeIterator => self.exact_size_witness(proof, span),
            Library::Sum | Library::Product => self.accumulation_witness(library, proof, span),
            Library::Extend => self.extend_witness(proof, span),
            Library::RangeBounds => self.range_bounds_witness(proof, span),
            Library::Error => self.error_witness(proof, span),
            Library::Any => {
                self.error(span, "rydshift: an `Any` proof without its type's identity");
                None
            }
            Library::Try | Library::FromResidual | Library::Residual => {
                self.try_witness(library, proof, span)
            }
        }
    }

    /// What an impl of a generic trait of the standard library's, `proof`, takes as its argument.
    pub(super) fn library_argument<'proof>(
        &self,
        proof: &'proof Proof,
        span: SpanId,
    ) -> Option<&'proof Type> {
        let argument = proof.trait_ref.types().next();
        if argument.is_none() {
            self.error(
                span,
                "rydshift: a bound by a generic trait of the standard library's without its argument",
            );
        }
        argument
    }

    /// The witness of the standard library's `Into` that `proof` selects: what the `From` it is
    /// bound by makes.
    fn witness_into(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let Some(from) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::From))
        else {
            self.error(
                span,
                "rydshift: a standard Into proof lacks its nested From proof",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::IntoByFrom,
            vec![self.witness_type(from, span)?],
        ))
    }

    /// The witness of the standard library's `TryFrom` that `proof` selects: what the `Into` it
    /// is bound by makes, which never fails, or one integer as another, or a `u32` as a `char`.
    fn witness_try_from(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        if let Some(into) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Into))
        {
            return Some(runtime_type(
                Runtime::TryFromByInto,
                vec![self.witness_type(into, span)?],
            ));
        }
        let pair = (
            self.library_argument(proof, span)?,
            &proof.trait_ref.self_ty,
        );
        if let Some(array) = self.array_try_from(pair.0, pair.1, span) {
            return array;
        }
        // A `NonZero` is made of its integer where it is not zero, and of a `NonZero` of another
        // as the integers convert.
        if let Some(held @ Type::Int(int)) = held_integer(pair.1)
            && pair.0 == held
        {
            return Some(
                runtime_type(Runtime::Integer, vec![integer(*int)])
                    .member("NonZeroTryFrom", Vec::new()),
            );
        }
        let pair = match (held_integer(pair.0), held_integer(pair.1)) {
            (Some(from), Some(to)) => (from, to),
            (Some(_) | None, Some(_) | None) => pair,
        };
        Some(if let (Type::Int(from), Type::Int(to)) = pair {
            runtime_type(Runtime::IntegerTryFrom, vec![integer(*from), integer(*to)])
        } else if let (Type::Int(IntType::U32), Type::Char) = pair {
            runtime_type(Runtime::CharTryFrom, Vec::new())
        } else if let (Type::Std(StdType::Vec, arguments), Type::Std(StdType::String, _)) = pair
            && arguments.as_slice() == [Type::Int(IntType::U8)]
        {
            // The vector's buffer, where it lies where the crate reads where.
            let witness = runtime_type(Runtime::StringTryFromVec, Vec::new());
            if self.places_viewed_text() {
                witness.member("Placed", Vec::new())
            } else {
                witness
            }
        } else if let (Type::Char, Type::Int(to)) = pair {
            runtime_type(Runtime::IntegerTryFromChar, vec![integer(*to)])
        } else {
            return self.unsupported(
                Some(span),
                "the standard library's `TryFrom` of this type handed on as a witness",
            );
        })
    }

    /// The witness of the standard library's `TryInto` that `proof` selects: what the `TryFrom`
    /// it is bound by makes.
    fn witness_try_into(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let Some(from) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::TryFrom))
        else {
            self.error(
                span,
                "rydshift: a standard TryInto proof lacks its nested TryFrom proof",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::TryIntoByTryFrom,
            vec![self.witness_type(from, span)?],
        ))
    }

    /// The witness of the standard library's `FromStr` of `ty`, which parses as `str::parse`
    /// does.
    fn witness_from_str(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        // A `NonZero` parses as its integer, and refuses a zero.
        if let Some(Type::Int(int)) = held_integer(ty) {
            return Some(
                runtime_type(Runtime::Integer, vec![integer(*int)])
                    .member("NonZeroFromStr", Vec::new()),
            );
        }
        let namespace = match ty {
            Type::Int(int) => runtime_type(Runtime::Integer, vec![integer(*int)]),
            Type::Float(float_type) => runtime_type(Runtime::Floating, vec![float(*float_type)]),
            Type::Bool => runtime_type(Runtime::Boolean, Vec::new()),
            Type::Char => runtime_type(Runtime::Char, Vec::new()),
            // Where the crate reads where text lies, the string is a copy of its own.
            Type::Std(StdType::String, _) if self.places_viewed_text() => {
                let namespace = runtime_type(Runtime::RustString, Vec::new());
                return Some(namespace.member("PlacedFromStr", Vec::new()));
            }
            Type::Std(StdType::String, _) => runtime_type(Runtime::RustString, Vec::new()),
            Type::Std(standard, _) if let Some(address) = net_runtime_of(*standard) => {
                runtime_type(address, Vec::new())
            }
            Type::Unit
            | Type::Never
            | Type::Str
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                self.error(
                    span,
                    "rydshift: a standard FromStr proof has a self type outside rustc's supported primitives, String, NonZero integers and addresses",
                );
                return None;
            }
        };
        Some(namespace.member("FromStr", Vec::new()))
    }
}
