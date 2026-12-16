//! The witnesses of the traits that lend a place: `Index` and `IndexMut`, by a position, and
//! `DerefMut`. A `&mut` of what they lend is their protocol's `Lent`, the Swift type of that
//! borrow, which an impl names and a bound requires of what it fixes them to borrow.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::traits::{place_projection, supertrait_projection};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, StdAssociatedType, Ty, Type};

use super::conversions::Library;
use super::owning_boxes::Reach;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{LendingName, Runtime};
use crate::swift::{Declaration, Type as SwiftType};
use crate::types::changed_in_place;

/// The associated type of `DerefMutWitness` and `IndexMutWitness` that is what they lend.
pub(super) const LENT: &str = "Lent";

/// What a bound whose protocol names a `&mut` it lends as `Lent` lends a `&mut` of: the place
/// supertrait's associated type of `DerefMut` and `IndexMut`, and a `SliceIndex`'s own `Output`.
pub(super) fn lent_projection(bound: &TraitRef) -> Option<Type> {
    match bound.trait_id {
        TraitId::Std(StdTrait::DerefMut | StdTrait::IndexMut) => place_projection(bound),
        TraitId::Std(StdTrait::SliceIndex) => Some(supertrait_projection(
            bound,
            StdTrait::SliceIndex,
            StdAssociatedType::Output,
        )),
        TraitId::Std(_) | TraitId::User(_) => None,
    }
}

/// Whether generic code names `ty` by a parameter or a projection alone, whose form it does not
/// know.
pub(super) const fn generic(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(_) | Type::Projection { .. })
}

/// What a `&mut` of `place` is.
fn mutable(place: &Type) -> Type {
    Type::Reference {
        mutable: true,
        pointee: Ty::new(place.clone()),
    }
}

fn nested_standard<'a>(proof: &'a Proof, wanted: StdTrait, self_ty: &Type) -> Option<&'a Proof> {
    proof.nested.iter().find_map(|nested| {
        if nested.trait_ref.trait_id == TraitId::Std(wanted) && nested.trait_ref.self_ty == *self_ty
        {
            Some(nested)
        } else {
            nested_standard(nested, wanted, self_ty)
        }
    })
}

impl SwiftCodegen<'_> {
    /// The `&mut` a bound by `DerefMut` or `IndexMut` lends, where `projections` fix what it
    /// borrows to a type whose form every caller knows. Otherwise its witness lends it in the
    /// form of the type the caller has, which generic code holds the place of (`lent_by_bound`).
    pub(super) fn lent_place(
        &self,
        bound: &TraitRef,
        projections: &[ProjectionEquality],
        _span: SpanId,
    ) -> Option<Option<Type>> {
        let fixed = lent_projection(bound).and_then(|projection| {
            projections
                .iter()
                .find(|equality| equality.projection == projection)
        });
        Some(
            fixed
                .filter(|fixed| !generic(&fixed.value))
                .map(|fixed| mutable(&fixed.value)),
        )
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
    /// vector or deque's by a position. A `&mut` of an element that is an object of the runtime's
    /// is the object itself; other elements are lent through a mutable reference.
    pub(super) fn witness_index(
        &self,
        library: Library,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let position = self.library_argument(proof, span)?;
        let (container, access, element) = match &proof.trait_ref.self_ty {
            Type::Std(StdType::Vec, arguments) => {
                let Some(element) = arguments.first() else {
                    self.error(
                        span,
                        "rydshift: a vector's `Index` impl without its element",
                    );
                    return None;
                };
                (
                    runtime_type(Runtime::Vec, vec![self.swift_type(element, Some(span))?]),
                    runtime_type(
                        Runtime::VecRangeAccess,
                        vec![self.swift_type(element, Some(span))?],
                    ),
                    element,
                )
            }
            Type::Std(StdType::VecDeque, arguments)
                if matches!(position, Type::Int(IntType::Usize)) =>
            {
                let Some(element) = arguments.first() else {
                    self.error(span, "rydshift: a deque's `Index` impl without its element");
                    return None;
                };
                let container = runtime_type(
                    Runtime::VecDeque,
                    vec![self.swift_type(element, Some(span))?],
                );
                let name = if library != Library::IndexMut {
                    "IndexPosition"
                } else if changed_in_place(element) {
                    "IndexMutObject"
                } else {
                    "IndexMutPosition"
                };
                return Some(container.member(name, Vec::new()));
            }
            Type::Array { element, .. } => (
                self.swift_type(&proof.trait_ref.self_ty, Some(span))?,
                runtime_type(
                    Runtime::ArrayRangeAccess,
                    vec![self.swift_type(element, Some(span))?],
                ),
                &**element,
            ),
            // Generic code holds a slice as its elements, a `&mut` of one as their place.
            Type::Slice(element) => {
                let element_type = self.swift_type(element, Some(span))?;
                (
                    runtime_type(Runtime::Slices, vec![element_type.clone()]),
                    runtime_type(Runtime::SliceRangeAccess, vec![element_type]),
                    &**element,
                )
            }
            Type::Str | Type::Std(StdType::String, _)
                if !matches!(position, Type::Int(IntType::Usize)) =>
            {
                let access = if matches!(proof.trait_ref.self_ty, Type::Str) {
                    Runtime::StrRangeAccess
                } else {
                    Runtime::StringRangeAccess
                };
                let bounds = self.std_range_bounds(position, &Type::Int(IntType::Usize), span)?;
                let witness = if library == Library::IndexMut {
                    Runtime::TextIndexMutRange
                } else {
                    Runtime::TextIndexRange
                };
                return Some(runtime_type(
                    witness,
                    vec![runtime_type(access, Vec::new()), bounds],
                ));
            }
            Type::Std(StdType::HashMap, arguments) if library == Library::Index => {
                let [key, value, state] = arguments.as_slice() else {
                    self.error(
                        span,
                        "rydshift: a hash map's `Index` impl without its types",
                    );
                    return None;
                };
                let Type::Reference {
                    mutable: false,
                    pointee: query,
                } = position
                else {
                    self.error(
                        span,
                        "rydshift: a hash map's `Index` impl without a borrowed key",
                    );
                    return None;
                };
                let required = |witnessed, ty: &Type, what| {
                    let Some(nested) = nested_standard(proof, witnessed, ty) else {
                        self.error(span, what);
                        return None;
                    };
                    self.witness_type(nested, span)
                };
                return Some(runtime_type(
                    Runtime::HashMapIndex,
                    vec![
                        self.swift_type(key, Some(span))?,
                        self.swift_type(value, Some(span))?,
                        self.swift_type(state, Some(span))?,
                        self.swift_type(query, Some(span))?,
                        required(
                            StdTrait::View(ViewTrait::Borrow),
                            key,
                            "rydshift: a hash map's `Index` impl without its key's `Borrow` proof",
                        )?,
                        required(
                            StdTrait::Hash,
                            query,
                            "rydshift: a hash map's `Index` impl without its query's `Hash` proof",
                        )?,
                        required(
                            StdTrait::PartialEq,
                            query,
                            "rydshift: a hash map's `Index` impl without its query's equality proof",
                        )?,
                        required(
                            StdTrait::BuildHasher,
                            state,
                            "rydshift: a hash map's `Index` impl without its state's `BuildHasher` proof",
                        )?,
                    ],
                ));
            }
            Type::Std(StdType::BTreeMap, arguments) if library == Library::Index => {
                let [key, value] = arguments.as_slice() else {
                    self.error(
                        span,
                        "rydshift: a tree map's `Index` impl without its types",
                    );
                    return None;
                };
                let Type::Reference {
                    mutable: false,
                    pointee: query,
                } = position
                else {
                    self.error(
                        span,
                        "rydshift: a tree map's `Index` impl without a borrowed key",
                    );
                    return None;
                };
                let Some(borrowing) =
                    nested_standard(proof, StdTrait::View(ViewTrait::Borrow), key)
                else {
                    self.error(
                        span,
                        "rydshift: a tree map's `Index` impl without its key's `Borrow` proof",
                    );
                    return None;
                };
                let Some(ordering) = nested_standard(proof, StdTrait::Ord, query) else {
                    self.error(
                        span,
                        "rydshift: a tree map's `Index` impl without its query's `Ord` proof",
                    );
                    return None;
                };
                return Some(runtime_type(
                    Runtime::BTreeMapIndex,
                    vec![
                        self.swift_type(key, Some(span))?,
                        self.swift_type(value, Some(span))?,
                        self.swift_type(query, Some(span))?,
                        self.witness_type(borrowing, span)?,
                        self.witness_type(ordering, span)?,
                    ],
                ));
            }
            _ => {
                self.error(
                    span,
                    "rydshift: a standard `Index` proof named a type without a represented standard impl",
                );
                return None;
            }
        };
        if !matches!(position, Type::Int(IntType::Usize)) {
            let bounds = self.std_range_bounds(position, &Type::Int(IntType::Usize), span)?;
            let witness = if library == Library::IndexMut {
                Runtime::IndexMutRange
            } else {
                Runtime::IndexRange
            };
            return Some(runtime_type(witness, vec![access, bounds]));
        }
        let name = if library != Library::IndexMut {
            "IndexPosition"
        } else if changed_in_place(element) {
            "IndexMutObject"
        } else {
            "IndexMutPosition"
        };
        Some(container.member(name, Vec::new()))
    }

    /// The witness of the standard library's `DerefMut` of `held`: a vector's elements as a
    /// window of them, and a string's text.
    pub(super) fn deref_mut_witness(&self, held: &Type, span: SpanId) -> Option<SwiftType> {
        if let Some(witness) = self.owning_box_view(held, Reach::Lent, span) {
            return witness;
        }
        match held {
            // A buffer of vectored io lends the bytes it views, which change where they are.
            Type::Std(StdType::IoSliceMut, _) => Some(runtime_type(
                Runtime::Lending(LendingName::Held),
                vec![self.swift_type(held, Some(span))?],
            )),
            Type::Std(StdType::Pin, arguments) if let Some(pinned) = arguments.first() => {
                self.deref_mut_witness(pinned, span)
            }
            Type::Std(
                StdType::RefMut
                | StdType::MutexGuard
                | StdType::RwLockWriteGuard
                | StdType::PeekMut
                | StdType::LazyCell
                | StdType::LazyLock,
                arguments,
            ) if let Some(inner) = arguments.first() => {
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
            Type::Std(StdType::ManuallyDrop, arguments) if let Some(inner) = arguments.first() => {
                let witness = if changed_in_place(inner) {
                    Runtime::Lending(LendingName::Held)
                } else {
                    Runtime::Lending(LendingName::Place)
                };
                Some(runtime_type(
                    witness,
                    vec![self.swift_type(inner, Some(span))?],
                ))
            }
            Type::Std(StdType::AssertUnwindSafe, _)
                if let Some(signature) = crate::generics::callables::asserted_function(held) =>
            {
                self.callable_wrapper_type(
                    Runtime::AssertUnwindSafeFunctionDerefMut,
                    &signature,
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
            Type::Std(StdType::Box, arguments) if let Some(inner) = arguments.first() => {
                let witness = if changed_in_place(inner) {
                    "ContentsMutHeld"
                } else {
                    "ContentsMut"
                };
                Some(
                    runtime_type(Runtime::Box, vec![self.swift_type(inner, Some(span))?])
                        .member(witness, Vec::new()),
                )
            }
            Type::Std(StdType::String, _) => {
                Some(runtime_type(Runtime::RustString, Vec::new()).member("AsMutStr", Vec::new()))
            }
            // A `&mut [T]` is the window it lends, reborrowed.
            Type::Reference {
                mutable: true,
                pointee,
            } if let Type::Slice(element) = &**pointee => Some(
                runtime_type(
                    Runtime::MutSlice,
                    vec![self.swift_type(element, Some(span))?],
                )
                .member("Lent", Vec::new()),
            ),
            Type::Reference {
                mutable: true,
                pointee,
            } => {
                if crate::types::mutable_reference_is_object(pointee) {
                    Some(runtime_type(
                        Runtime::Lending(LendingName::Held),
                        vec![self.swift_type(pointee, Some(span))?],
                    ))
                } else {
                    Some(
                        runtime_type(Runtime::MutRef, vec![self.swift_type(pointee, Some(span))?])
                            .member("DerefMut", Vec::new()),
                    )
                }
            }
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
            | Type::Host(_) => {
                self.error(
                    span,
                    "rydshift: a standard `DerefMut` proof named a type without a represented standard impl",
                );
                None
            }
        }
    }
}
