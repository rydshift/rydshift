//! The witnesses of the traits that lend a place: `Index` and `IndexMut`, by a position, and
//! `DerefMut`. A `&mut` of what they lend is their protocol's `Lent`, the Swift type of that
//! borrow, which an impl names and a bound requires of what it fixes them to borrow.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::traits::place_projection;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::conversions::Library;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Type as SwiftType};
use crate::types::changed_in_place;

/// The associated type of `DerefMutWitness` and `IndexMutWitness` that is what they lend.
pub(super) const LENT: &str = "Lent";

/// Whether `trait_id` lends a `&mut` its protocol names as `Lent`.
fn lends(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(StdTrait::DerefMut | StdTrait::IndexMut)
    )
}

/// What a `&mut` of `place` is.
fn mutable(place: &Type) -> Type {
    Type::Reference {
        mutable: true,
        pointee: Box::new(place.clone()),
    }
}

impl SwiftCodegen<'_> {
    /// The `&mut` a bound by `DerefMut` or `IndexMut` lends, of what `projections` fix it to
    /// borrow: refused where they fix nothing, since what Swift holds a `&mut` of a type it does
    /// not know as differs from what a type's own impl lends.
    pub(super) fn lent_place(
        &self,
        bound: &TraitRef,
        projections: &[ProjectionEquality],
        span: SpanId,
    ) -> Option<Option<Type>> {
        if !lends(bound.trait_id) {
            return Some(None);
        }
        let fixed = place_projection(bound).and_then(|projection| {
            projections
                .iter()
                .find(|equality| equality.projection == projection)
        });
        let Some(fixed) = fixed else {
            return self.unsupported(
                Some(span),
                "a bound by `DerefMut` or `IndexMut` that does not fix what it lends",
            );
        };
        Some(Some(mutable(&fixed.value)))
    }

    /// The `Lent` of the witness of `implementation`, the crate's impl of `DerefMut` or
    /// `IndexMut`: a `&mut` of what its supertrait's impl names.
    pub(super) fn lent_member(&self, implementation: &Impl, place: SpanId) -> Option<Declaration> {
        let projection = implementation.trait_ref.as_ref().and_then(place_projection);
        let borrowed = projection.and_then(|projection| {
            implementation
                .generics
                .projections
                .iter()
                .find(|equality| equality.projection == projection)
        });
        let Some(borrowed) = borrowed else {
            self.error(
                place,
                "rydshift: an impl of `DerefMut` or `IndexMut` without what it lends",
            );
            return None;
        };
        Some(Declaration::TypeAlias {
            name: LENT.to_owned(),
            ty: self.swift_type(&mutable(&borrowed.value), Some(place))?,
        })
    }

    /// The witness of the standard library's `Index` or `IndexMut` that `proof` selects: a
    /// vector's by a position. A `&mut` of an element that is an object of the runtime's is the
    /// object, which no place of the vector is, so `IndexMut` of one is refused.
    pub(super) fn witness_index(
        &self,
        library: Library,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let unsupported = || {
            self.unsupported(
                Some(span),
                &format!(
                    "the standard library's `{library:?}` of this type handed on as a witness"
                ),
            )
        };
        let position = self.library_argument(proof, span)?;
        let (Type::Std(StdType::Vec, arguments), Type::Int(IntType::Usize)) =
            (&proof.trait_ref.self_ty, position)
        else {
            return unsupported();
        };
        let Some(element) = arguments.first() else {
            return unsupported();
        };
        let name = if library != Library::IndexMut {
            "IndexPosition"
        } else if changed_in_place(element) {
            return unsupported();
        } else {
            "IndexMutPosition"
        };
        Some(
            runtime_type(Runtime::Vec, vec![self.swift_type(element, Some(span))?])
                .member(name, Vec::new()),
        )
    }

    /// The witness of the standard library's `DerefMut` of `held`: a vector's elements as a
    /// window of them, and a string's text.
    pub(super) fn deref_mut_witness(&self, held: &Type, span: SpanId) -> Option<SwiftType> {
        match held {
            Type::Std(StdType::AssertUnwindSafe, arguments)
                if crate::types::erased_assertion(held)
                    && let Some(function) = arguments.first() =>
            {
                self.callable_wrapper_type(
                    Runtime::AssertUnwindSafeFunctionDerefMut,
                    function,
                    Some(span),
                )
            }
            Type::Std(StdType::AssertUnwindSafe, arguments)
                if let Some(inner) = arguments.first() =>
            {
                let witness = if changed_in_place(inner) {
                    "DerefMutHeld"
                } else {
                    "DerefMut"
                };
                Some(
                    self.swift_type(held, Some(span))?
                        .member(witness, Vec::new()),
                )
            }
            Type::Std(StdType::Vec, arguments) if let Some(element) = arguments.first() => Some(
                runtime_type(Runtime::Vec, vec![self.swift_type(element, Some(span))?])
                    .member("AsMutSlice", Vec::new()),
            ),
            Type::Std(StdType::String, _) => {
                Some(runtime_type(Runtime::RustString, Vec::new()).member("AsMutStr", Vec::new()))
            }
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
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => self.unsupported(
                Some(span),
                "the standard library's `DerefMut` of this type handed on as a witness",
            ),
        }
    }
}
