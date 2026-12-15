//! The witness at the view of an iterator of closures generic code holds crossed of a bound of
//! the standard library's beside the iterator traits, `Clone`, `Debug` and `Default`, each a
//! trait a standard iterator meets. An impl of every type, which the caller's iterator meets the
//! trait by, is written at the view as at any type: `From`, `Into`, `TryFrom` and `TryInto` of
//! itself, `Borrow` and `BorrowMut` of itself, and `IntoIterator` of an iterator. The caller's
//! own impl is reached through the view otherwise: `AsRef<[T]>` gives the elements it views
//! crossed, `ToOwned` clones by the view's `Clone`, and `Any` is the identity of the caller's
//! type. A marker has no witness, and no standard iterator meets any other trait.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::View;
use crate::SwiftCodegen;
use crate::runtime::{LendingName, Runtime, Viewed};
use crate::swift::Type as SwiftType;

/// What a forwarder of the view of an iterator is never asked for: the witness of a trait no
/// standard iterator meets, or of a marker, which has none.
const UNMET: &str =
    "rydshift: the witness at the view of an iterator of a trait no standard iterator has one of";

/// The type arguments of `caller`, a witness of the runtime's.
pub(super) fn arguments(caller: &SwiftType) -> &[SwiftType] {
    match caller {
        SwiftType::Named { arguments, .. } => arguments,
        SwiftType::Member { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Opaque(_)
        | SwiftType::Metatype(_)
        | SwiftType::Existential(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming
        | SwiftType::Any => &[],
    }
}

impl SwiftCodegen<'_> {
    /// The witness at `view` of `bound`, a bound of the standard library's trait `standard`, of
    /// which `caller` is the caller's iterator's own.
    pub(super) fn standard_view_witness(
        &self,
        view: &View,
        (standard, bound): (StdTrait, &TraitRef),
        (caller, seen): (&SwiftType, &[Option<SwiftType>]),
        span: SpanId,
    ) -> Option<SwiftType> {
        let held = || view.held.clone();
        // A conversion or a borrow of the iterator into itself, the only one a standard iterator
        // has, by the impl of every type.
        let reflexive = || {
            if bound.types().next() == Some(&bound.self_ty) {
                Some(())
            } else {
                self.error(span, UNMET);
                None
            }
        };
        let from = || Runtime::Reflexive.ty(vec![held()]);
        let into = || Runtime::IntoByFrom.ty(vec![from()]);
        let try_from = || Runtime::TryFromByInto.ty(vec![into()]);
        Some(match standard {
            StdTrait::From => {
                reflexive()?;
                from()
            }
            StdTrait::Into => {
                reflexive()?;
                into()
            }
            StdTrait::TryFrom => {
                reflexive()?;
                try_from()
            }
            StdTrait::TryInto => {
                reflexive()?;
                Runtime::TryIntoByTryFrom.ty(vec![try_from()])
            }
            StdTrait::View(ViewTrait::Borrow) => {
                reflexive()?;
                Runtime::Itself.ty(vec![held()])
            }
            StdTrait::View(ViewTrait::BorrowMut) => {
                reflexive()?;
                Runtime::Lending(LendingName::Iter).ty(vec![held(), view.item.clone()])
            }
            StdTrait::IntoIterator => Runtime::Iterable.ty(vec![view.witness.clone()]),
            StdTrait::View(ViewTrait::AsRef) => {
                if !matches!(bound.types().next(), Some(Type::Slice(_))) {
                    self.error(span, UNMET);
                    return None;
                }
                // What the callee holds the elements as, which `forwarded.rs` gives.
                let Some(Some(element)) = seen.first() else {
                    self.error(span, UNMET);
                    return None;
                };
                Runtime::Viewed(Viewed::CrossedAsRef).ty(vec![
                    caller.clone(),
                    view.source.clone(),
                    view.item.clone(),
                    element.clone(),
                ])
            }
            // `impl<T: Clone> ToOwned for T`, which clones by the caller's iterator's `Clone`.
            StdTrait::ToOwned => {
                let Some(cloned) = arguments(caller).first() else {
                    self.error(
                        span,
                        "rydshift: a standard iterator's `ToOwned` other than by its `Clone`",
                    );
                    return None;
                };
                let crossed = Runtime::Viewed(Viewed::CrossedClone).ty(vec![
                    view.source_item.clone(),
                    view.item.clone(),
                    cloned.clone(),
                ]);
                Runtime::OwnedClone.ty(vec![crossed])
            }
            // The identity of the caller's iterator's type, which is Rust's type of the view.
            StdTrait::Any => {
                let Some(identity) = arguments(caller).get(1) else {
                    self.error(
                        span,
                        "rydshift: a standard iterator's `Any` other than by the identity of its type",
                    );
                    return None;
                };
                Runtime::Identified.ty(vec![held(), identity.clone()])
            }
            StdTrait::Iterator
            | StdTrait::DoubleEndedIterator
            | StdTrait::ExactSizeIterator
            | StdTrait::Clone
            | StdTrait::Default
            | StdTrait::Fmt(_)
            | StdTrait::Copy
            | StdTrait::PartialEq
            | StdTrait::Eq
            | StdTrait::PartialOrd
            | StdTrait::Ord
            | StdTrait::Hash
            | StdTrait::Hasher
            | StdTrait::FmtWrite
            | StdTrait::IoWrite
            | StdTrait::IoRead
            | StdTrait::BufRead
            | StdTrait::Seek
            | StdTrait::BuildHasher
            | StdTrait::StructuralPartialEq
            | StdTrait::TrivialClone
            | StdTrait::Freeze
            | StdTrait::Tuple
            | StdTrait::FusedIterator
            | StdTrait::TrustedLen
            | StdTrait::Sized
            | StdTrait::MetaSized
            | StdTrait::Binary(_)
            | StdTrait::Assign(_)
            | StdTrait::Unary(_)
            | StdTrait::Deref
            | StdTrait::DerefMut
            | StdTrait::Index
            | StdTrait::IndexMut
            | StdTrait::FromStr
            | StdTrait::FromIterator
            | StdTrait::Drop
            | StdTrait::Future
            | StdTrait::Try
            | StdTrait::FromResidual
            | StdTrait::Residual
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Error
            | StdTrait::Destruct
            | StdTrait::Send
            | StdTrait::Sync
            | StdTrait::UnwindSafe
            | StdTrait::RefUnwindSafe
            | StdTrait::Unpin
            | StdTrait::ConstParamTy
            | StdTrait::DerefPure
            | StdTrait::View(ViewTrait::AsMut)
            | StdTrait::ToString
            | StdTrait::Sum
            | StdTrait::Product
            | StdTrait::Extend
            | StdTrait::RangeBounds
            | StdTrait::AtomicPrimitive
            | StdTrait::Termination
            | StdTrait::Wake
            | StdTrait::LocalWake
            | StdTrait::Descriptor(_)
            | StdTrait::SliceIndex => {
                self.error(span, UNMET);
                return None;
            }
        })
    }
}

/// Whether `trait_id` is a trait whose witness at a view `standard_view_witness` writes without
/// anything the code handing the view registers: all but `AsRef<[T]>`, whose elements cross.
pub(super) fn unregistered_view(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(
            StdTrait::From
                | StdTrait::Into
                | StdTrait::TryFrom
                | StdTrait::TryInto
                | StdTrait::View(ViewTrait::Borrow | ViewTrait::BorrowMut)
                | StdTrait::IntoIterator
                | StdTrait::ToOwned
                | StdTrait::Any
        )
    )
}
