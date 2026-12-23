//! The witnesses of `Deref`: what a reference, a guard, a box or a `Cow` reads as.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::super::owning_boxes::Reach;
use super::super::runtime_type;
use super::{Viewed, viewed};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `Deref` of `held`, whose impl is bound by `nested`.
    pub(in crate::witnesses) fn deref_witness(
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
            // A shared reference that keeps its place is the `MutRef` of it, as a `&mut` is.
            let placed = self.addressed_reference(held);
            let runtime = if placed || *mutable && !mutable_reference_is_object(pointee) {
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
                .map(|element| Type::Slice(Ty::new(element.clone()))),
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
