//! The witnesses of the standard library's impls of the traits generic code converts, borrows and
//! iterates through: the runtime's, by the types they are of. This module chooses the module of
//! each and has those of `From`, `Into`, `TryFrom`, `TryInto` and `FromStr`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::non_zero::{held_integer, integer_of};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::{float, integer};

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
    Error,
    Any,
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
            (StdTrait::Error, Library::Error),
            (StdTrait::Any, Library::Any),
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
                Some(("A", Lending::Value))
            }
            Library::RangeBounds => Some(("Bounded", Lending::Value)),
            Library::FromStr
            | Library::ToString
            | Library::ToOwned
            | Library::Deref
            | Library::DerefMut
            | Library::IntoIterator
            | Library::DoubleEndedIterator
            | Library::ExactSizeIterator
            | Library::Error
            | Library::Any => None,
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
                pointee: Box::new(argument.clone()),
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
            Library::From => self.witness_from(proof, span),
            Library::Into => self.witness_into(proof, span),
            Library::TryFrom => self.witness_try_from(proof, span),
            Library::TryInto => self.witness_try_into(proof, span),
            Library::FromStr => self.witness_from_str(held, span),
            Library::ToString => self.witness_to_string(proof, span),
            Library::ToOwned => self.witness_to_owned(proof, span),
            Library::View(view) => self.view_witness(view, proof, span),
            Library::Deref => self.deref_witness(held, span),
            Library::DerefMut => self.deref_mut_witness(held, span),
            Library::Index | Library::IndexMut => self.witness_index(library, proof, span),
            Library::IntoIterator => self.witness_into_iterator(proof, span),
            Library::FromIterator => self.witness_from_iterator(proof, span),
            Library::DoubleEndedIterator => self.double_ended_witness(held, span),
            Library::ExactSizeIterator => self.exact_size_witness(held, span),
            Library::Sum | Library::Product => self.accumulation_witness(library, proof, span),
            Library::Extend => self.extend_witness(proof, span),
            Library::RangeBounds => self.range_bounds_witness(proof, span),
            Library::Error => self.error_witness(proof, span),
            Library::Any => {
                self.error(span, "rydshift: an `Any` proof without its type's identity");
                None
            }
        }
    }

    /// What an impl of a generic trait of the standard library's, `proof`, takes as its argument.
    pub(super) fn library_argument<'proof>(
        &self,
        proof: &'proof Proof,
        span: SpanId,
    ) -> Option<&'proof Type> {
        let argument = proof.trait_ref.arguments.first();
        if argument.is_none() {
            self.error(
                span,
                "rydshift: a bound by a generic trait of the standard library's without its argument",
            );
        }
        argument
    }

    /// The witness of the standard library's `From` that `proof` selects: a value as itself, or
    /// one primitive as another that holds each of its values. A `NonZero` is the integer it
    /// holds, and its `From`s the integers'.
    fn witness_from(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let target = integer_of(&proof.trait_ref.self_ty);
        let source = integer_of(self.library_argument(proof, span)?);
        if source == target {
            return Some(runtime_type(
                Runtime::Reflexive,
                vec![self.swift_type(target, Some(span))?],
            ));
        }
        let pair = (source, target);
        Some(if let (Type::Int(from), Type::Int(to)) = pair {
            runtime_type(Runtime::IntegerFrom, vec![integer(*from), integer(*to)])
        } else if let (Type::Bool, Type::Int(to)) = pair {
            runtime_type(Runtime::IntegerFromBool, vec![integer(*to)])
        } else if let (Type::Char, Type::Int(to)) = pair {
            runtime_type(Runtime::IntegerFromChar, vec![integer(*to)])
        } else if let (Type::Int(IntType::U8), Type::Char) = pair {
            runtime_type(Runtime::CharFromByte, Vec::new())
        } else if let (Type::Int(from), Type::Float(to)) = pair {
            runtime_type(Runtime::FloatFromInteger, vec![integer(*from), float(*to)])
        } else if let (Type::Float(from), Type::Float(to)) = pair {
            runtime_type(Runtime::FloatFromFloat, vec![float(*from), float(*to)])
        } else if let (
            Type::Reference {
                mutable: false,
                pointee,
            },
            Type::Std(StdType::String, _),
        ) = pair
            && **pointee == Type::Str
        {
            runtime_type(Runtime::StringFromStr, Vec::new())
        } else if let (Type::Char, Type::Std(StdType::String, _)) = pair {
            runtime_type(Runtime::StringFromChar, Vec::new())
        } else if let (Type::Std(StdType::String, _), Type::Std(StdType::Vec, arguments)) = pair
            && arguments.as_slice() == [Type::Int(IntType::U8)]
        {
            runtime_type(Runtime::StringIntoVec, Vec::new())
        } else if let (
            Type::Reference {
                mutable: false,
                pointee,
            },
            Type::Std(StdType::Box, arguments),
        ) = pair
            && **pointee == Type::Str
            && arguments.as_slice() == [Type::Str]
        {
            runtime_type(Runtime::BoxStrFromStr, Vec::new())
        } else if let (
            Type::Array {
                element: source, ..
            },
            Type::Std(StdType::Box, arguments),
        ) = pair
            && matches!(arguments.as_slice(), [Type::Slice(target)] if source == target)
        {
            runtime_type(
                Runtime::BoxSliceFromArray,
                vec![self.swift_type(source, Some(span))?],
            )
        } else if let (source, Type::Std(StdType::Box, arguments)) = pair
            && arguments.first() == Some(source)
        {
            runtime_type(
                Runtime::BoxFromValue,
                vec![self.swift_type(source, Some(span))?],
            )
        } else if let Type::Std(StdType::Option, arguments) = &proof.trait_ref.self_ty
            && let Some(held) = arguments.first()
            && Some(held) == proof.trait_ref.arguments.first()
        {
            runtime_type(
                Runtime::OptionFromValue,
                vec![self.swift_type(held, Some(span))?],
            )
        } else if let (Type::Reference { pointee, .. }, Type::Std(StdType::String, _)) = pair
            && matches!(**pointee, Type::Std(StdType::String, _))
        {
            runtime_type(Runtime::StringFromString, Vec::new())
        } else if let (Type::Std(StdType::VecDeque, held), Type::Std(StdType::Vec, _)) = pair
            && let Some(element) = held.first()
        {
            runtime_type(
                Runtime::VecFromDeque,
                vec![self.swift_type(element, Some(span))?],
            )
        } else if let (Type::Std(StdType::BinaryHeap, held), Type::Std(StdType::Vec, _)) = pair
            && let Some(element) = held.first()
        {
            runtime_type(
                Runtime::VecFromHeap,
                vec![self.swift_type(element, Some(span))?],
            )
        } else if let (Type::Std(StdType::IoErrorKind, _), Type::Std(StdType::IoError, _)) = pair {
            runtime_type(Runtime::IoErrorFromKind, Vec::new())
        } else if let (Type::Int(IntType::U8), Type::Std(StdType::ExitCode, _)) = pair {
            runtime_type(Runtime::ExitCodeFromByte, Vec::new())
        } else {
            return self.unsupported(
                Some(span),
                "the standard library's `From` of this type handed on as a witness",
            );
        })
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
            runtime_type(Runtime::StringTryFromVec, Vec::new())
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
            Type::Std(StdType::String, _) => runtime_type(Runtime::RustString, Vec::new()),
            Type::Unit
            | Type::Never
            | Type::Str
            | Type::Reference { .. }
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
                    "rydshift: a standard FromStr proof has a self type outside rustc's supported primitives, String and NonZero integers",
                );
                return None;
            }
        };
        Some(namespace.member("FromStr", Vec::new()))
    }
}
