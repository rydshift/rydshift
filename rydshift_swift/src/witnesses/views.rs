//! The witnesses of the standard library's impls of the traits that borrow one type as another:
//! `AsRef`, `Borrow` and `Deref`, which Swift holds as the value reached, and `AsMut` and
//! `BorrowMut`, which lend a place of it. A shared reference is the value it refers to, so its
//! impls that forward to what it refers to are that value's.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::owning_boxes::Reach;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::{mutable_reference_is_object, yielded};

/// What a type of the standard library's is viewed as by its own impls.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Viewed {
    /// A vector's or an array's elements, as a slice.
    Elements,
    /// A string's text, as a `str`.
    Text,
    /// A string's or a `str`'s bytes.
    Bytes,
    /// What a box or an `Rc` holds.
    Contents,
}

/// The runtime's namespace of the witnesses of `held` viewed as `target`, with the part of
/// `held` it is generic at, and what of it is viewed, where the standard library views it so.
fn viewed<'held>(
    held: &'held Type,
    target: &Type,
) -> Option<(Runtime, Option<&'held Type>, Viewed)> {
    let element_of = |element: &Type| Type::Slice(Box::new(element.clone())) == *target;
    let bytes = Type::Slice(Box::new(Type::Int(IntType::U8))) == *target;
    match held {
        Type::Std(StdType::Vec, arguments)
            if let Some(element) = arguments.first()
                && element_of(element) =>
        {
            Some((Runtime::Vec, Some(element), Viewed::Elements))
        }
        Type::Array { element, .. } if element_of(element) => {
            Some((Runtime::Arrays, Some(element), Viewed::Elements))
        }
        Type::Std(StdType::String, _) if *target == Type::Str => {
            Some((Runtime::RustString, None, Viewed::Text))
        }
        Type::Std(StdType::String, _) if bytes => Some((Runtime::RustString, None, Viewed::Bytes)),
        Type::Str if bytes => Some((Runtime::Str, None, Viewed::Bytes)),
        Type::Std(StdType::Box, arguments)
            if let Some(contents) = arguments.first()
                && contents == target =>
        {
            Some((Runtime::Box, Some(contents), Viewed::Contents))
        }
        Type::Std(StdType::Rc, arguments)
            if let Some(contents) = arguments.first()
                && contents == target =>
        {
            Some((Runtime::Rc, Some(contents), Viewed::Contents))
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
        | Type::Host(_) => None,
    }
}

impl SwiftCodegen<'_> {
    /// The witness of the standard library's impl of `view` that `proof` selects.
    pub(super) fn view_witness(
        &self,
        view: ViewTrait,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        let target = self.library_argument(proof, span)?;
        let declared_target = proof
            .declared_trait_ref
            .as_ref()
            .and_then(|declared| declared.arguments.first());
        let generic_target = matches!(
            declared_target,
            Some(Type::Parameter(_) | Type::Projection { .. })
        );
        let lends_held = mutable_reference_is_object(declared_target.unwrap_or(target));
        let swift = |ty: &Type| self.swift_type(ty, Some(span));
        let unsupported = || {
            self.unsupported(
                Some(span),
                &format!("the standard library's `{view:?}` of this type handed on as a witness"),
            )
        };
        // A value viewed as itself.
        if held == target {
            return Some(match view {
                ViewTrait::AsRef | ViewTrait::Borrow => {
                    runtime_type(Runtime::Itself, vec![swift(held)?])
                }
                ViewTrait::AsMut | ViewTrait::BorrowMut => {
                    self.lent_view(lends_held, held, held, span)?
                }
            });
        }
        // A box of a callable views what it holds through the `Owning` Swift holds it as.
        if let Type::Std(StdType::Box, arguments) = held
            && arguments.first() == Some(target)
        {
            let reach = match view {
                ViewTrait::AsRef | ViewTrait::Borrow => Reach::Shared,
                ViewTrait::AsMut | ViewTrait::BorrowMut => Reach::Lent,
            };
            if let Some(witness) = self.owning_box_view(held, reach, span) {
                return witness;
            }
        }
        // A mutable slice is the window it is: read as its elements, and lent again as itself.
        if let Type::Reference {
            mutable: true,
            pointee,
        } = held
            && let Type::Slice(element) = &**pointee
            && **pointee == *target
        {
            let member = match view {
                ViewTrait::AsRef | ViewTrait::Borrow => "Shared",
                ViewTrait::AsMut | ViewTrait::BorrowMut if generic_target => "GenericLent",
                ViewTrait::AsMut | ViewTrait::BorrowMut => "Lent",
            };
            return Some(
                runtime_type(Runtime::MutSlice, vec![swift(element)?]).member(member, Vec::new()),
            );
        }
        if let Type::Reference { mutable, pointee } = held {
            // Swift holds the reference as what it refers to where it is shared, or where that
            // is an object of the runtime's.
            let represented_pointee = proof
                .declared_trait_ref
                .as_ref()
                .and_then(|declared| match &declared.self_ty {
                    Type::Reference { pointee, .. } => Some(&**pointee),
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Slice(_)
                    | Type::Array { .. }
                    | Type::Tuple(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Adt(..)
                    | Type::Std(..)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Host(_) => None,
                })
                .unwrap_or(pointee);
            let as_value = !*mutable || mutable_reference_is_object(represented_pointee);
            // What forwards to the impl of what the reference refers to.
            let forwarded = || -> Option<SwiftType> {
                let Some(inner) = proof.nested.first() else {
                    return unsupported();
                };
                let mut inner = inner.clone();
                if let Some(declared) = &proof.declared_trait_ref {
                    let mut nested_declared = (**declared).clone();
                    nested_declared.self_ty = inner.trait_ref.self_ty.clone();
                    inner.declared_trait_ref = Some(Box::new(nested_declared));
                }
                self.witness_type(&inner, span)
            };
            return match view {
                ViewTrait::AsRef if as_value => forwarded(),
                ViewTrait::AsRef if *mutable => {
                    Some(runtime_type(Runtime::AsRefThrough, vec![forwarded()?]))
                }
                ViewTrait::Borrow if as_value && **pointee == *target => {
                    Some(runtime_type(Runtime::Itself, vec![swift(target)?]))
                }
                ViewTrait::Borrow if **pointee == *target => {
                    Some(runtime_type(Runtime::BorrowedThrough, vec![swift(target)?]))
                }
                ViewTrait::BorrowMut if *mutable && as_value && **pointee == *target => {
                    self.lent_view(lends_held, target, held, span)
                }
                ViewTrait::BorrowMut if *mutable && **pointee == *target => {
                    Some(runtime_type(Runtime::LentThrough, vec![swift(target)?]))
                }
                ViewTrait::AsMut if *mutable && as_value => forwarded(),
                ViewTrait::AsMut if *mutable => {
                    Some(runtime_type(Runtime::AsMutThrough, vec![forwarded()?]))
                }
                ViewTrait::AsRef | ViewTrait::Borrow | ViewTrait::AsMut | ViewTrait::BorrowMut => {
                    unsupported()
                }
            };
        }
        // A `Cow` views what it dereferences to, by the `ToOwned` of what it borrows.
        if let Type::Std(StdType::Cow, parts) = held
            && parts.first() == Some(target)
            && matches!(view, ViewTrait::AsRef | ViewTrait::Borrow)
        {
            let Some(owning) = proof
                .nested
                .iter()
                .find(|bound| bound.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned))
            else {
                self.error(
                    span,
                    "rydshift: a method of `Cow` without the `ToOwned` it owns by",
                );
                return None;
            };
            return Some(swift(held)?.member("Viewed", vec![self.owned_witness(owning, span)?]));
        }
        let Some((runtime, part, seen)) = viewed(held, target) else {
            return unsupported();
        };
        let name = match (view, seen) {
            (ViewTrait::AsRef | ViewTrait::Borrow, Viewed::Elements) => "AsSlice",
            (ViewTrait::AsRef | ViewTrait::Borrow, Viewed::Text) => "AsStr",
            (ViewTrait::AsRef, Viewed::Bytes) => "AsBytes",
            (ViewTrait::AsRef | ViewTrait::Borrow, Viewed::Contents) => "Contents",
            (ViewTrait::AsMut | ViewTrait::BorrowMut, Viewed::Elements) => "AsMutSlice",
            (ViewTrait::AsMut | ViewTrait::BorrowMut, Viewed::Text) => "AsMutStr",
            // A box lends the place of what it holds, a window of it where that is a slice.
            (ViewTrait::AsMut | ViewTrait::BorrowMut, Viewed::Contents) => {
                let Some(contents) = part else {
                    return unsupported();
                };
                let box_type = runtime_type(runtime, vec![swift(contents)?]);
                return Some(if let Type::Slice(element) = contents {
                    box_type.member("AsMutSlice", vec![swift(element)?])
                } else if lends_held {
                    box_type.member("AsMutHeld", Vec::new())
                } else {
                    box_type.member("AsMutPlace", Vec::new())
                });
            }
            (ViewTrait::Borrow | ViewTrait::AsMut | ViewTrait::BorrowMut, Viewed::Bytes) => {
                return unsupported();
            }
        };
        let arguments = match part {
            Some(part) => vec![swift(part)?],
            None => Vec::new(),
        };
        Some(runtime_type(runtime, arguments).member(name, Vec::new()))
    }

    /// The witness of the standard library's `Deref` of `held`, whose impl is bound by `nested`.
    pub(super) fn deref_witness(
        &self,
        held: &Type,
        nested: &[Proof],
        span: SpanId,
    ) -> Option<SwiftType> {
        let unsupported = || {
            self.unsupported(
                Some(span),
                "the standard library's `Deref` of this type handed on as a witness",
            )
        };
        // A reference Swift holds as what it refers to is that; a mutable slice reads its
        // elements, and any other `&mut` what its place holds.
        if let Type::Reference { mutable, pointee } = held {
            if *mutable && let Type::Slice(element) = &**pointee {
                return Some(
                    runtime_type(
                        Runtime::MutSlice,
                        vec![self.swift_type(element, Some(span))?],
                    )
                    .member("Shared", Vec::new()),
                );
            }
            let runtime = if *mutable && !mutable_reference_is_object(pointee) {
                Runtime::BorrowedThrough
            } else {
                Runtime::Itself
            };
            return Some(runtime_type(
                runtime,
                vec![self.swift_type(pointee, Some(span))?],
            ));
        }
        // A buffer of vectored io is the slice of bytes it views.
        if let Type::Std(StdType::IoSlice, _) = held {
            return Some(runtime_type(
                Runtime::Itself,
                vec![self.swift_type(held, Some(span))?],
            ));
        }
        if let Type::Std(StdType::IoSliceMut, _) = held {
            return Some(
                runtime_type(
                    Runtime::MutSlice,
                    vec![self.swift_type(&Type::Int(IntType::U8), Some(span))?],
                )
                .member("Shared", Vec::new()),
            );
        }
        // A guard reads what it lends, and a lazy cell what it makes; Swift holds a `ManuallyDrop`
        // as the value it holds.
        match held {
            Type::Std(
                StdType::Ref
                | StdType::RefMut
                | StdType::MutexGuard
                | StdType::RwLockReadGuard
                | StdType::RwLockWriteGuard
                | StdType::PeekMut
                | StdType::LazyCell
                | StdType::LazyLock,
                _,
            ) => {
                return Some(
                    self.swift_type(held, Some(span))?
                        .member("Deref", Vec::new()),
                );
            }
            Type::Std(StdType::ManuallyDrop, arguments) if let Some(inner) = arguments.first() => {
                return Some(runtime_type(
                    Runtime::Itself,
                    vec![self.swift_type(inner, Some(span))?],
                ));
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
            | Type::Host(_) => {}
        }
        if let Some(signature) = crate::generics::callables::asserted_function(held) {
            return self.callable_wrapper_type(
                Runtime::AssertUnwindSafeFunctionDeref,
                &signature,
                Some(span),
            );
        }
        if matches!(held, Type::Std(StdType::AssertUnwindSafe, _)) {
            return Some(
                self.swift_type(held, Some(span))?
                    .member("Deref", Vec::new()),
            );
        }
        if let Some(witness) = self.owning_box_view(held, Reach::Shared, span) {
            return witness;
        }
        // Swift erases `Pin<P>` to `P`, so its shared dereference uses `P`'s witness.
        if let Type::Std(StdType::Pin, arguments) = held
            && let Some(pinned) = arguments.first()
        {
            return self.deref_witness(pinned, nested, span);
        }
        // A `Cow` dereferences to what it borrows, or by the `ToOwned` of that to what it owns.
        if let Type::Std(StdType::Cow, _) = held {
            let Some(owning) = nested
                .iter()
                .find(|bound| bound.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned))
            else {
                self.error(
                    span,
                    "rydshift: a method of `Cow` without the `ToOwned` it owns by",
                );
                return None;
            };
            return Some(
                self.swift_type(held, Some(span))?
                    .member("Deref", vec![self.owned_witness(owning, span)?]),
            );
        }
        let target = match held {
            Type::Std(StdType::Vec, arguments) => arguments
                .first()
                .map(|element| Type::Slice(Box::new(element.clone()))),
            Type::Std(StdType::String, _) => Some(Type::Str),
            Type::Std(StdType::Box | StdType::Rc, arguments) => arguments.first().cloned(),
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
            | Type::Host(_) => None,
        };
        let Some((runtime, part, seen)) = target.and_then(|target| viewed(held, &target)) else {
            return unsupported();
        };
        let name = match seen {
            Viewed::Elements => "AsSlice",
            Viewed::Text => "AsStr",
            Viewed::Contents => "Contents",
            Viewed::Bytes => return unsupported(),
        };
        let arguments = match part {
            Some(part) => vec![self.swift_type(part, Some(span))?],
            None => Vec::new(),
        };
        Some(runtime_type(runtime, arguments).member(name, Vec::new()))
    }
}

/// The standard library's proof of `trait_id` for `&[u8]`, standing on its proofs for `[u8]` and
/// `u8`: what a buffer of vectored io's is, as the slice of bytes it views.
pub(super) fn viewed_bytes(trait_id: TraitId) -> Proof {
    let byte = Type::Int(IntType::U8);
    let proved = |self_ty: Type, nested: Vec<Proof>| {
        Proof::standard(
            TraitRef {
                trait_id,
                self_ty,
                arguments: Vec::new(),
            },
            nested,
        )
    };
    let element = proved(byte.clone(), Vec::new());
    let slice = proved(Type::Slice(Box::new(byte.clone())), vec![element]);
    proved(
        Type::Reference {
            mutable: false,
            pointee: Box::new(Type::Slice(Box::new(byte))),
        },
        vec![slice],
    )
}

impl SwiftCodegen<'_> {
    /// The runtime's witness of a mutable view of `held`, which Swift holds as `target` is held, as
    /// `target` itself: the object, where the view's target is the object's type. Where it is
    /// generic, a `MutRef` of it: one whose writes the object takes in place, where Swift holds
    /// `target` as an object of the runtime's, an iterator by swapping with what is written; the
    /// place otherwise.
    fn lent_view(
        &self,
        lends_held: bool,
        target: &Type,
        held: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let swift_held = self.swift_type(held, Some(span))?;
        if lends_held {
            return Some(runtime_type(Runtime::LentHeld, vec![swift_held]));
        }
        if mutable_reference_is_object(target) {
            if let Some(item) = yielded(target) {
                let item = self.swift_type(&item, Some(span))?;
                return Some(runtime_type(Runtime::LentIter, vec![swift_held, item]));
            }
            // Nothing is written into an unsized trait object.
            if !matches!(target, Type::TraitObject(_)) {
                return Some(runtime_type(Runtime::LentExchanged, vec![swift_held]));
            }
        }
        Some(runtime_type(Runtime::LentPlace, vec![swift_held]))
    }
}
