//! The witnesses of the standard library's impls of the traits that borrow one type as another:
//! `AsRef`, `Borrow` and `Deref`, which Swift holds as the value reached, and `AsMut` and
//! `BorrowMut`, which lend a place of it. A shared reference is the value it refers to, so its
//! impls that forward to what it refers to are that value's.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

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
                // A mutable slice is a window of what holds it, which no place of a slice is.
                ViewTrait::AsMut | ViewTrait::BorrowMut if matches!(held, Type::Slice(_)) => {
                    return unsupported();
                }
                ViewTrait::AsMut | ViewTrait::BorrowMut if mutable_reference_is_object(held) => {
                    runtime_type(Runtime::LentHeld, vec![swift(held)?])
                }
                ViewTrait::AsMut | ViewTrait::BorrowMut => {
                    runtime_type(Runtime::LentPlace, vec![swift(held)?])
                }
            });
        }
        if let Type::Reference { mutable, pointee } = held {
            // Swift holds the reference as what it refers to where it is shared, or where that
            // is an object of the runtime's.
            let as_value = !*mutable || mutable_reference_is_object(pointee);
            // What forwards to the impl of what the reference refers to.
            let forwarded = || -> Option<SwiftType> {
                let Some(inner) = proof.nested.first() else {
                    return unsupported();
                };
                self.witness_type(inner, span)
            };
            return match view {
                ViewTrait::AsRef if as_value => forwarded(),
                ViewTrait::Borrow if as_value && **pointee == *target => {
                    Some(runtime_type(Runtime::Itself, vec![swift(target)?]))
                }
                ViewTrait::Borrow if **pointee == *target => {
                    Some(runtime_type(Runtime::BorrowedThrough, vec![swift(target)?]))
                }
                ViewTrait::BorrowMut if *mutable && as_value && **pointee == *target => {
                    Some(runtime_type(Runtime::LentHeld, vec![swift(held)?]))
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
            (ViewTrait::AsMut | ViewTrait::BorrowMut, Viewed::Contents)
                if runtime == Runtime::Box =>
            {
                "Contents"
            }
            (ViewTrait::Borrow | ViewTrait::AsMut | ViewTrait::BorrowMut, Viewed::Bytes)
            | (ViewTrait::AsMut | ViewTrait::BorrowMut, Viewed::Contents) => return unsupported(),
        };
        let arguments = match part {
            Some(part) => vec![swift(part)?],
            None => Vec::new(),
        };
        Some(runtime_type(runtime, arguments).member(name, Vec::new()))
    }

    /// The witness of the standard library's `Deref` of `held`.
    pub(super) fn deref_witness(&self, held: &Type, span: SpanId) -> Option<SwiftType> {
        let unsupported = || {
            self.unsupported(
                Some(span),
                "the standard library's `Deref` of this type handed on as a witness",
            )
        };
        // A reference Swift holds as what it refers to is that.
        if let Type::Reference { mutable, pointee } = held {
            if *mutable && !mutable_reference_is_object(pointee) {
                return Some(
                    runtime_type(Runtime::MutRef, vec![self.swift_type(pointee, Some(span))?])
                        .member("Deref", Vec::new()),
                );
            }
            return Some(runtime_type(
                Runtime::Itself,
                vec![self.swift_type(pointee, Some(span))?],
            ));
        }
        if let Type::Std(StdType::Pin, arguments) = held
            && let Some(pinned) = arguments.first()
        {
            return self.deref_witness(pinned, span);
        }
        if let Type::Std(
            StdType::Ref
            | StdType::RefMut
            | StdType::MutexGuard
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard
            | StdType::PeekMut,
            arguments,
        ) = held
            && !arguments.is_empty()
        {
            return Some(
                self.swift_type(held, Some(span))?
                    .member("Deref", Vec::new()),
            );
        }
        if let Type::Std(StdType::ManuallyDrop, arguments) = held
            && let Some(inner) = arguments.first()
        {
            return Some(runtime_type(
                Runtime::Itself,
                vec![self.swift_type(inner, Some(span))?],
            ));
        }
        if let Type::Std(StdType::AssertUnwindSafe, arguments) = held
            && crate::types::erased_assertion(held)
            && let Some(function) = arguments.first()
        {
            return self.callable_wrapper_type(
                Runtime::AssertUnwindSafeFunctionDeref,
                function,
                Some(span),
            );
        }
        if matches!(held, Type::Std(StdType::AssertUnwindSafe, _)) {
            return Some(
                self.swift_type(held, Some(span))?
                    .member("Deref", Vec::new()),
            );
        }
        // Swift erases `Pin<P>` to `P`, so its shared dereference uses `P`'s witness.
        if let Type::Std(StdType::Pin, arguments) = held
            && let Some(pinned) = arguments.first()
        {
            return self.deref_witness(pinned, span);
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
