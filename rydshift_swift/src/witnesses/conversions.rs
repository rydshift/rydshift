//! The witnesses of the standard library's impls of the traits generic code converts, borrows and
//! iterates through: the runtime's, by the types they are of. This module chooses the module of
//! each and has those of `From`, `Into`, `TryFrom`, `TryInto` and `FromStr`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::non_zero::{held_integer, integer_of};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, Type};

use super::associated::{associated_bound_member, bound_member, supertrait_bounds};
use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Type as SwiftType};
use crate::types::{float, integer, parameter};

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

    /// What the witness of `implementation`, the crate's impl of the trait `trait_id`, names of
    /// the runtime's protocol of a trait of the standard library's beside its `Value`: the trait's
    /// argument and associated types, what it lends, the witness of the `Iterator` that an
    /// `IntoIterator` makes, and the witness of each supertrait.
    pub(crate) fn library_members(
        &self,
        implementation: &Impl,
        trait_id: TraitId,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let Some(library) = Library::of(trait_id) else {
            return Some(Vec::new());
        };
        // An associated type that is the witness's own type parameter of its name is that.
        let alias = |name: &str, ty: &Type| -> Option<Vec<Declaration>> {
            if let Type::Parameter(id) = ty
                && parameter(id) == name
            {
                return Some(Vec::new());
            }
            Some(vec![Declaration::TypeAlias {
                name: name.to_owned(),
                ty: self.swift_type(ty, Some(place))?,
            }])
        };
        let associated = |id: StdAssociatedType| {
            let found = implementation
                .associated_types
                .iter()
                .find(|value| value.id == AssociatedTypeId::Std(id));
            if found.is_none() {
                self.error(
                    place,
                    "rydshift: a trait impl without an associated type its trait declares",
                );
            }
            found
        };
        let argument = || {
            let found = implementation
                .trait_ref
                .as_ref()
                .and_then(|trait_ref| trait_ref.arguments.first());
            if found.is_none() {
                self.error(
                    place,
                    "rydshift: a bound by a generic trait of the standard library's without its argument",
                );
            }
            found
        };
        let mut members = match library.parameter() {
            Some((name, lending)) => alias(name, &lending.of(argument()?))?,
            None => Vec::new(),
        };
        members.extend(match library {
            Library::From
            | Library::Into
            | Library::ToString
            | Library::View(
                ViewTrait::AsRef | ViewTrait::Borrow | ViewTrait::AsMut | ViewTrait::BorrowMut,
            )
            | Library::FromIterator
            | Library::DoubleEndedIterator
            | Library::ExactSizeIterator
            | Library::Sum
            | Library::Product
            | Library::Extend
            | Library::Error
            | Library::Any => Vec::new(),
            // What its error is, and the member generic code drops one through.
            Library::FromStr | Library::TryFrom | Library::TryInto => {
                let given = if library == Library::FromStr {
                    StdAssociatedType::Err
                } else {
                    StdAssociatedType::Error
                };
                let error = &associated(given)?.ty;
                let mut made = alias(given.as_str(), error)?;
                made.push(self.given_drop_member(given, error, place)?);
                made
            }
            Library::Deref => alias("Target", &associated(StdAssociatedType::Target)?.ty)?,
            Library::Index => alias("Output", &associated(StdAssociatedType::Output)?.ty)?,
            Library::DerefMut | Library::IndexMut => vec![self.lent_member(implementation, place)?],
            // The runtime's protocol takes what a panic leaves of a value it was making, which no
            // impl of the crate's is handed.
            Library::ToOwned => {
                return self.unsupported(Some(place), "an impl of `ToOwned` of the crate's");
            }
            // `contains` is the trait's own, which an impl that writes its own would not be.
            Library::RangeBounds => {
                if implementation.functions.iter().any(|function| {
                    self.symbol_name(function.symbol).as_deref() == Some("contains")
                }) {
                    return self.unsupported(
                        Some(place),
                        "an impl of `RangeBounds` that writes its own `contains`",
                    );
                }
                Vec::new()
            }
            Library::IntoIterator => {
                let made = associated(StdAssociatedType::IntoIter)?;
                let Some(stepped) = made.proofs.first() else {
                    self.error(
                        place,
                        "rydshift: a trait impl without the proof of a bound its associated type declares",
                    );
                    return None;
                };
                let mut made_members = alias("Item", &associated(StdAssociatedType::Item)?.ty)?;
                made_members.extend(alias("IntoIter", &made.ty)?);
                made_members.push(Declaration::TypeAlias {
                    name: associated_bound_member(StdAssociatedType::IntoIter.as_str(), 0),
                    ty: self.witness_type(stepped, place)?,
                });
                made_members
            }
        });
        // The witness of the impl of each supertrait the protocol names as a bound.
        for (position, supertrait) in supertrait_bounds(trait_id).iter().enumerate() {
            let proved = implementation
                .trait_bounds
                .iter()
                .flatten()
                .find(|proof| proof.trait_ref.trait_id == *supertrait);
            let Some(proved) = proved else {
                self.error(
                    place,
                    "rydshift: a trait impl without the proof of a bound its trait declares",
                );
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: bound_member(position),
                ty: self.witness_type(proved, place)?,
            });
        }
        Some(members)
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
            return self.unsupported(
                Some(span),
                "the standard library's `Into` of this type handed on as a witness",
            );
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
            return self.unsupported(
                Some(span),
                "the standard library's `TryInto` of this type handed on as a witness",
            );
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
                return self.unsupported(
                    Some(span),
                    "the standard library's `FromStr` of this type handed on as a witness",
                );
            }
        };
        Some(namespace.member("FromStr", Vec::new()))
    }
}
