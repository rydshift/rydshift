//! The witnesses of `AsRef` and `Borrow`, which Swift holds as the value reached, and of `AsMut`
//! and `BorrowMut`, which lend a place of it.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::iterator_type::{Drainer, Owner, StdIterator};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::owning_boxes::Reach;
use super::super::runtime_type;
use super::{Viewed, viewed};
use crate::SwiftCodegen;
use crate::runtime::{LendingName, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::iterators::yielded;
use crate::types::mutable_reference_is_object;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's impl of `view` that `proof` selects.
    pub(in crate::witnesses) fn view_witness(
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
            .and_then(|declared| declared.types().next());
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
        // A local waker is the waker it views, as it is the waker's `RawWaker` in Rust.
        if view == ViewTrait::AsRef
            && matches!(
                (held, target),
                (
                    Type::Std(StdType::Waker, _),
                    Type::Std(StdType::LocalWaker, _)
                )
            )
        {
            return Some(runtime_type(Runtime::Itself, vec![swift(held)?]));
        }
        // A vector's `IntoIter` and `Drain` and a slice's `Iter` and `IterMut` view the elements
        // they have left: a `Drain` is held as any iterator of them, and an `IterMut` of values
        // the runtime lends by place holds their places.
        if view == ViewTrait::AsRef
            && let Type::Slice(element) = target
            && let Type::Std(iterator, parts) = held
            && parts.first() == Some(&**element)
        {
            let lent = Type::Reference {
                mutable: true,
                pointee: element.clone(),
            };
            let elements = || {
                Some(
                    runtime_type(Runtime::Elements, vec![swift(element)?])
                        .member("AsSlice", Vec::new()),
                )
            };
            let places = Runtime::Viewed(crate::runtime::Viewed::PlacesAsSlice);
            let any_held = Runtime::Viewed(crate::runtime::Viewed::HeldAsSlice);
            let viewed = if matches!(
                iterator,
                StdType::Iterated(StdIterator::Owning(Owner::Vec)) | StdType::SliceIter
            ) {
                Some(elements()?)
            } else if *iterator == StdType::SliceIterMut {
                Some(if swift(&lent)? == swift(element)? {
                    elements()?
                } else {
                    places.ty(vec![swift(element)?])
                })
            } else if *iterator == StdType::Iterated(StdIterator::Draining(Drainer::Vec)) {
                Some(any_held.ty(vec![swift(element)?]))
            } else {
                None
            };
            if let Some(viewed) = viewed {
                return Some(viewed);
            }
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
                    Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                        Some(&**pointee)
                    }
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
                ViewTrait::BorrowMut if *mutable && **pointee == *target => Some(runtime_type(
                    Runtime::Lending(LendingName::Through),
                    vec![swift(target)?],
                )),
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
            return Some(runtime_type(
                Runtime::Lending(LendingName::Held),
                vec![swift_held],
            ));
        }
        if mutable_reference_is_object(target) {
            if let Some(item) = yielded(target) {
                let item = self.swift_type(&item, Some(span))?;
                return Some(runtime_type(
                    Runtime::Lending(LendingName::Iter),
                    vec![swift_held, item],
                ));
            }
            // Nothing is written into an unsized trait object.
            if !matches!(target, Type::TraitObject(_)) {
                return Some(runtime_type(
                    Runtime::Lending(LendingName::Exchanged),
                    vec![swift_held],
                ));
            }
        }
        Some(runtime_type(
            Runtime::Lending(LendingName::Place),
            vec![swift_held],
        ))
    }
}
