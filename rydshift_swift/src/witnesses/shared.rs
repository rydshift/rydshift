//! The witnesses of the standard library's impls for `Rc`, `Weak`, `Cell`, `RefCell`, the locks,
//! their guards and their errors: the runtime's, over the witness of what each holds.

use rydshift_ir::call::{EqCapability, Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Witnessed;
use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

/// A pointer, a cell or a lock of the standard library's, a guard of one or a lock's error, which
/// the runtime has a class, a struct or an enum of.
#[derive(Clone, Copy)]
pub(super) enum Shared {
    Rc,
    Weak,
    Cell,
    RefCell,
    Ref,
    RefMut,
    Mutex,
    RwLock,
    /// A `MutexGuard`, an `RwLockReadGuard` or an `RwLockWriteGuard`.
    LockGuard,
    /// A `PoisonError` or a `TryLockError`.
    LockError,
}

/// How the impl of a trait for a pointer or a cell is the runtime's.
enum Selected {
    /// Its own, which asks nothing of what it holds.
    Own,
    /// One over the witness of this trait of what it holds.
    Over(StdTrait),
    /// `Rc`'s `PartialEq` for what is `Eq`, which Rust specializes to compare identity first.
    Identity,
    Adaptive,
    Absent,
}

impl Shared {
    fn selected(self, witnessed: Witnessed, eq: EqCapability) -> Selected {
        let debug = StdTrait::Fmt(FmtTrait::Debug);
        let display = StdTrait::Fmt(FmtTrait::Display);
        match (self, witnessed) {
            (Shared::Rc | Shared::Weak | Shared::Cell, Witnessed::Clone)
            | (Shared::Weak, Witnessed::Format(FmtTrait::Debug))
            | (Shared::LockError, Witnessed::Format(FmtTrait::Debug | FmtTrait::Display)) => {
                Selected::Own
            }
            (Shared::RefCell, Witnessed::Clone) => Selected::Over(StdTrait::Clone),
            (
                Shared::Rc
                | Shared::Cell
                | Shared::RefCell
                | Shared::Ref
                | Shared::RefMut
                | Shared::Mutex
                | Shared::RwLock
                | Shared::LockGuard,
                Witnessed::Format(FmtTrait::Debug),
            ) => Selected::Over(debug),
            (
                Shared::Rc | Shared::Ref | Shared::RefMut | Shared::LockGuard,
                Witnessed::Format(FmtTrait::Display),
            ) => Selected::Over(display),
            (Shared::Rc, Witnessed::PartialEq) if eq == EqCapability::Yes => Selected::Identity,
            (Shared::Rc, Witnessed::PartialEq) if eq == EqCapability::Handed => Selected::Adaptive,
            (Shared::Rc | Shared::Cell | Shared::RefCell, Witnessed::PartialEq) => {
                Selected::Over(StdTrait::PartialEq)
            }
            (Shared::Rc | Shared::Cell | Shared::RefCell, Witnessed::PartialOrd) => {
                Selected::Over(StdTrait::PartialOrd)
            }
            (Shared::Rc | Shared::Cell | Shared::RefCell, Witnessed::Ord) => {
                Selected::Over(StdTrait::Ord)
            }
            (Shared::Rc, Witnessed::Hash) => Selected::Over(StdTrait::Hash),
            (
                Shared::Rc
                | Shared::Weak
                | Shared::Cell
                | Shared::RefCell
                | Shared::Ref
                | Shared::RefMut
                | Shared::Mutex
                | Shared::RwLock
                | Shared::LockGuard
                | Shared::LockError,
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher,
            ) => Selected::Absent,
        }
    }
}

impl SwiftCodegen<'_> {
    pub(super) fn shared_witness(
        &self,
        shared: Shared,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let eq = proof.eq;
        // What is held's witness of `trait_id`, which the proof hands on.
        let held = |trait_id: StdTrait| -> Option<SwiftType> {
            let Some(inner) = proof
                .nested
                .iter()
                .find(|inner| inner.trait_ref.trait_id == TraitId::Std(trait_id))
                .or_else(|| proof.nested.first())
            else {
                self.error(
                    span,
                    "rydshift: an impl of a generic type without its parameter's",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        let own = self.swift_type(ty, Some(span))?;
        Some(match shared.selected(witnessed, eq) {
            Selected::Own => own.member(name, Vec::new()),
            Selected::Over(trait_id) => own.member(name, vec![held(trait_id)?]),
            Selected::Identity => own.member("PartialEqIdentity", vec![held(StdTrait::PartialEq)?]),
            Selected::Adaptive => own.member("PartialEqAdaptive", vec![held(StdTrait::PartialEq)?]),
            Selected::Absent => {
                self.error(
                    span,
                    "rydshift: rustc selected a standard witness for a trait the type does not implement",
                );
                return None;
            }
        })
    }
}
