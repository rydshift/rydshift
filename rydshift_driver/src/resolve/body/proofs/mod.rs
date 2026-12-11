//! Selection of the implementation evidence carried by calls.

pub(in crate::resolve) mod associated_own;
pub(in crate::resolve) mod bounds;
mod collections;
mod copies;
pub(in crate::resolve) mod copy_parts;
mod defaults;
pub(in crate::resolve) mod entry;
pub(in crate::resolve) mod fixed;
mod impl_bounds;
mod members;
mod objects;
pub(in crate::resolve) mod proved;
mod specialized;
mod standard;
pub(in crate::resolve) mod store;
mod vtables;

use std::cell::{Cell, RefCell};

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt, TypingEnv};
use rustc_span::Span;
use rydshift_ir::call::{
    Proof, ProofNode, ProofSource, Recurrence, TraitId, TrustedCapability, TypeIdentity,
};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::{Lender, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::Resolver;
use super::super::paths::std_path;
use super::super::selection::{SelectedImpl, obligation_arguments, revealed_obligation};
use crate::resolve::calls::addressed::{ADDRESSED, addressed};
use crate::resolve::layouts::DemandKind;

struct ProofCx<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    typing_env: TypingEnv<'tcx>,
    owner: DefId,
    /// Bounds of an associated type's own parameters that hold past `owner`'s, handed after them.
    following: Vec<rustc_middle::ty::Clause<'tcx>>,
    /// How deep the proofs of members' bounds being made nest (`members.rs`).
    members: Cell<usize>,
    /// Whether a proof is being made: what it proves on the way carries no proofs of members or
    /// objects, which a back end reads only of a proof asked for, of its members and of its
    /// supertraits. Each level of them proves bounds again, so carrying them everywhere makes the
    /// proofs, and the work, grow with the power of the levels.
    inside: Cell<bool>,
    /// Whether the proof of a program's `Eq` that writes `assert_receiver_is_total_eq` is being
    /// made: the proof of its supertrait `PartialEq` does not carry it again.
    asserting: Cell<bool>,
    /// The bounds whose proofs are being made, outermost first. A supertrait's record can reach
    /// one again, whose record is that proof's (`Recurrence::Enclosing`).
    making: RefCell<Vec<RustTraitRef<'tcx>>>,
    /// The outermost of `making` a proof made since it was reset refers back to.
    recurred: Cell<usize>,
}

impl<'r, 'tcx> ProofCx<'r, 'tcx> {
    fn new(resolver: &'r Resolver<'tcx>, owner: DefId) -> Self {
        Self {
            resolver,
            typing_env: TypingEnv::post_analysis(resolver.tcx, owner),
            owner,
            following: Vec::new(),
            members: Cell::new(0),
            inside: Cell::new(false),
            asserting: Cell::new(false),
            making: RefCell::default(),
            recurred: Cell::new(usize::MAX),
        }
    }

    fn of(resolver: &'r Resolver<'tcx>, typing_env: TypingEnv<'tcx>, owner: DefId) -> Self {
        Self {
            resolver,
            typing_env,
            owner,
            following: Vec::new(),
            members: Cell::new(0),
            inside: Cell::new(false),
            asserting: Cell::new(false),
            making: RefCell::default(),
            recurred: Cell::new(usize::MAX),
        }
    }

    /// What the arithmetic of the item the proof is made for does on overflow.
    fn overflow(&self) -> Option<rydshift_ir::operator::Overflow> {
        self.owner
            .as_local()
            .map(|owner| self.resolver.decided_for(owner).overflow)
    }

    fn ty(&self, ty: Ty<'tcx>, span: Span) -> Type {
        self.resolver.resolve_type(ty, span)
    }

    /// `selected` written as the body sees it, and as the IR names it: a callee's bound at what
    /// the call instantiates it at may name a projection rustc normalizes there, as
    /// `<Enumerate<I> as Iterator>::Item`.
    fn written(&self, selected: RustTraitRef<'tcx>, span: Span) -> (RustTraitRef<'tcx>, TraitRef) {
        let tcx = self.resolver.tcx;
        let selected = self.normalized(tcx.erase_and_anonymize_regions(revealed_obligation(
            tcx,
            tcx.erase_and_anonymize_regions(selected),
        )));
        let trait_ref = self
            .resolver
            .resolve_trait_ref(selected, span)
            .unwrap_or_else(|| TraitRef {
                trait_id: TraitId::Std(StdTrait::Sized),
                self_ty: Type::Never,
                arguments: Vec::new(),
            });
        (selected, trait_ref)
    }

    fn made_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
        expanding: bool,
        recurrence: Recurrence,
    ) -> Proof {
        let tcx = self.resolver.tcx;
        let (selected, trait_ref) = self.written(selected, span);
        let mut type_arguments = Vec::new();
        let mut const_arguments = Vec::new();
        let mut nested = Vec::new();
        let mut supertraits = Vec::new();
        let mut layouts = None;
        let overflow = self.overflow();
        let source = match self.resolver.select_impl(self.typing_env, selected) {
            Some(SelectedImpl::Impl { impl_id, .. }) if self.resolver.is_pending_impl(impl_id) => {
                ProofSource::Builtin
            }
            // The platform's own conformance is not translated: what its type is says it.
            Some(SelectedImpl::Impl { impl_id, arguments })
                if self.resolver.is_platform_conformance(impl_id) =>
            {
                nested = self.impl_bound_proofs(impl_id, arguments, span);
                ProofSource::Platform
            }
            Some(SelectedImpl::Impl { impl_id, arguments }) if self.resolver.is_user(impl_id) => {
                type_arguments.extend(arguments.types().map(|ty| self.ty(ty, span)));
                layouts = Some(self.resolver.layout_site(
                    self.owner,
                    span,
                    DemandKind::Impl {
                        implementation: impl_id,
                        arguments,
                    },
                ));
                const_arguments = self.resolver.const_arguments(arguments, span);
                nested = self.impl_bound_proofs(impl_id, arguments, span);
                supertraits = self.supertrait_proofs(selected, span, expanding, recurrence);
                match self.resolver.symbol_of(impl_id) {
                    Some(symbol) => ProofSource::Local(symbol),
                    None => {
                        self.resolver
                            .error(span, "rydshift: selected impl has no identity");
                        ProofSource::Standard
                    }
                }
            }
            Some(SelectedImpl::Impl { .. })
                if let Some(source) = self.phantom_debug(selected, span) =>
            {
                source
            }
            Some(SelectedImpl::Impl { impl_id, arguments }) => {
                nested = self.impl_bound_proofs(impl_id, arguments, span);
                nested.extend(self.default_key_proofs(selected, span));
                nested.extend(self.default_adapter_proofs(selected, span));
                layouts = self.default_growth(selected, span);
                // A collection gathered through a bound's record is built as `collect` builds it.
                if let Some((building, sorted)) = self.collected(selected, span) {
                    nested = building;
                    layouts = sorted;
                }
                if let Some((building, built)) = self.converted(selected, span) {
                    nested.extend(building);
                    layouts = built;
                }
                if let Some((building, built)) = self.set_operation(selected, span) {
                    nested.extend(building);
                    layouts = built;
                }
                // A box of an error keeps the layout of the error it boxes.
                if let Some(boxed) = self.boxed_error_layout(selected, span) {
                    layouts = Some(boxed);
                }
                if let Some(held) = self.held_error_layout(selected, span) {
                    layouts = Some(held);
                }
                let made = self.made_iterator_proof(selected, &nested, span);
                nested.extend(made);
                let cloned = self.cloned_item_proof(selected, &nested, span);
                nested.extend(cloned);
                supertraits = self.supertrait_proofs(selected, span, expanding, recurrence);
                ProofSource::Standard
            }
            Some(SelectedImpl::Builtin {
                nested: obligations,
            }) => {
                // A builtin `Copy` or `Clone` of a tuple or an array carries one proof of that
                // trait per part, in order. Selection reports none once the parts hold.
                nested = if self.builtin_product(selected) {
                    self.product_part_proofs(selected, span)
                } else if self.builtin_closure(selected) {
                    Vec::new()
                } else {
                    obligations
                        .into_iter()
                        .filter(|trait_ref| self.runtime_trait(trait_ref.def_id))
                        .map(|trait_ref| self.selected_proof(trait_ref, span))
                        .collect()
                };
                supertraits = self.supertrait_proofs(selected, span, expanding, recurrence);
                ProofSource::Builtin
            }
            Some(SelectedImpl::Vtable) => {
                nested = self.vtable_associated_proofs(selected, span);
                nested.extend(self.vtable_identity(selected, span));
                let reached = nested.len();
                nested.extend(self.vtable_reached_proofs(selected, span));
                ProofSource::Vtable {
                    supertraits: self.vtable_supertrait_steps(selected, span),
                    reached,
                }
            }
            // What a requirement gives of a type generic code is handed, only the platform knows.
            Some(SelectedImpl::Enclosing)
                if self.resolver.platform_alias(selected.self_ty()).is_some() =>
            {
                ProofSource::Platform
            }
            Some(SelectedImpl::Enclosing) => {
                if let Some(source) = self.associated_type_bound_source(selected, span) {
                    source
                } else if let Some((index, supertraits)) =
                    self.enclosing_bound_source(selected, span)
                {
                    ProofSource::EnclosingBound { index, supertraits }
                } else {
                    self.resolver
                        .error(span, "rydshift: selected enclosing bound is not declared");
                    ProofSource::Standard
                }
            }
            None => {
                self.resolver.error(
                    span,
                    format!("rydshift: no implementation satisfies `{selected}`"),
                );
                ProofSource::Standard
            }
        };
        // The standard library's `Any` of a type is its identity, rustc's `TypeId` of it, which
        // generic code is handed by its callers.
        let trusted = self.trusted_capability(selected, trait_ref.trait_id);
        let source = match source {
            ProofSource::Standard | ProofSource::Builtin
                if trait_ref.trait_id == TraitId::Std(StdTrait::Any) =>
            {
                if selected.self_ty().has_param() {
                    // Generic code is handed the identity of the whole type its callers know.
                    ProofSource::HandedTypeIdentity(self.resolver.identity_site(
                        self.owner,
                        span,
                        selected.self_ty(),
                    ))
                } else {
                    ProofSource::TypeIdentity(TypeIdentity(
                        tcx.type_id_hash(selected.self_ty()).as_u128(),
                    ))
                }
            }
            ProofSource::Standard
                if trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
                    && matches!(
                        trait_ref.self_ty,
                        Type::Std(StdType::Iterated(StdIterator::Zip), _)
                    )
                    && trusted == TrustedCapability::Yes =>
            {
                ProofSource::OpaqueZip
            }
            source => source,
        };
        // The standard library's `fmt::Pointer` writes where a value is in memory: a reference's
        // and a raw pointer's is the address the program gives what it points at, and no other
        // value of the translated program has one.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Pointer))
            && matches!(source, ProofSource::Standard | ProofSource::Builtin)
            && !matches!(
                trait_ref.self_ty,
                Type::Reference { .. } | Type::RawPointer { .. }
            )
        {
            self.resolver.error(
                span,
                "rydshift: the standard library's `fmt::Pointer` writes the address of a value, which no value of the translated program has",
            );
        }
        // A function pointer is hashed and ordered by its address, which no function has here.
        // A collection is built with the records of its keys, which it uses only where a method
        // bound by them is called, which is refused there (`calls/addressed.rs`).
        if !self.resolver.constructing.get() && addressed(&trait_ref) {
            self.resolver.error(span, ADDRESSED);
        }
        // `Debug` of `chunks_mut` and its kin writes the address of the slice it windows.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            && matches!(source, ProofSource::Standard)
            && matches!(
                trait_ref.self_ty,
                Type::Std(
                    StdType::Iterated(StdIterator::Borrowing(Lender::ChunksMut)),
                    _
                )
            )
        {
            self.resolver.error(
                span,
                "rydshift: the standard library's `Debug` of a slice's mutable chunks writes the address of the slice, which no value of the translated program has",
            );
        }
        let eq = self.eq_capability(selected, trait_ref.trait_id);
        let asserted = self.asserted_eq(selected, eq, span);
        let object_copy = self.object_copy(selected, span);
        // A proof carries the proofs of its members' bounds and of the methods of the objects its
        // trait's methods reach where it is asked for, and the latter too where its type holds a
        // closure, which a view of an iterator handed by a nested proof crosses them for.
        let members = if expanding {
            self.member_proofs(selected, span)
        } else {
            Vec::new()
        };
        let objects = if expanding
            || selected
                .self_ty()
                .walk()
                .filter_map(|part| part.as_type())
                .any(|part| matches!(part.kind(), TyKind::Closure(..)))
        {
            self.requirement_objects(selected, span)
        } else {
            Vec::new()
        };
        Proof::new(ProofNode {
            trait_ref,
            declared_trait_ref: None,
            source,
            type_arguments,
            const_arguments,
            nested: nested.into_boxed_slice(),
            supertraits,
            members,
            objects,
            overflow,
            layouts,
            eq,
            asserted,
            trusted,
            object_copy,
            recurrence,
        })
    }

    fn builtin_product(&self, selected: RustTraitRef<'tcx>) -> bool {
        matches!(
            StdTrait::parse(&std_path(self.resolver.tcx, selected.def_id)),
            Some(StdTrait::Copy | StdTrait::Clone)
        ) && matches!(
            selected.self_ty().kind(),
            TyKind::Tuple(_) | TyKind::Array(_, _)
        )
    }

    fn builtin_closure(&self, selected: RustTraitRef<'tcx>) -> bool {
        matches!(
            StdTrait::parse(&std_path(self.resolver.tcx, selected.def_id)),
            Some(StdTrait::Copy | StdTrait::Clone)
        ) && matches!(selected.self_ty().kind(), TyKind::Closure(..))
    }

    fn product_part_proofs(&self, selected: RustTraitRef<'tcx>, span: Span) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        let parts: Vec<Ty<'tcx>> = match selected.self_ty().kind() {
            TyKind::Tuple(fields) => fields.iter().collect(),
            TyKind::Array(element, _) => vec![*element],
            _ => return Vec::new(),
        };
        parts
            .into_iter()
            .map(|part| {
                self.selected_proof(
                    RustTraitRef::new(
                        tcx,
                        selected.def_id,
                        obligation_arguments(tcx, selected.def_id, part, &[]),
                    ),
                    span,
                )
            })
            .collect()
    }

    /// The proofs of the supertraits of `trait_ref` a record holds, each asked for where the
    /// proof they are of is `expanding`.
    fn supertrait_proofs(
        &self,
        trait_ref: RustTraitRef<'tcx>,
        span: Span,
        expanding: bool,
        recurrence: Recurrence,
    ) -> Vec<Proof> {
        match recurrence {
            Recurrence::Own => self
                .record_supertraits(trait_ref)
                .into_iter()
                .map(|supertrait| {
                    if expanding {
                        self.asked_proof(supertrait, span)
                    } else {
                        self.selected_proof(supertrait, span)
                    }
                })
                .collect(),
            // The record is the enclosing proof's, which holds them.
            Recurrence::Enclosing => Vec::new(),
        }
    }

    fn runtime_trait(&self, trait_id: DefId) -> bool {
        let path = std_path(self.resolver.tcx, trait_id);
        matches!(
            StdTrait::parse(&path),
            Some(
                StdTrait::Fmt(_)
                    | StdTrait::Copy
                    | StdTrait::Clone
                    | StdTrait::PartialEq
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
                    | StdTrait::Default
                    | StdTrait::Iterator
                    | StdTrait::Binary(_)
                    | StdTrait::Assign(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::Index
                    | StdTrait::IndexMut
                    | StdTrait::From
                    | StdTrait::FromStr
                    | StdTrait::TryFrom
                    | StdTrait::Into
                    | StdTrait::TryInto
                    | StdTrait::IntoIterator
                    | StdTrait::FromIterator
                    | StdTrait::Drop
                    | StdTrait::Future
                    | StdTrait::Error
                    | StdTrait::Any
                    | StdTrait::View(_)
                    | StdTrait::ToString
                    | StdTrait::ToOwned
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator
                    | StdTrait::Sum
                    | StdTrait::Product
                    | StdTrait::Extend
                    | StdTrait::Termination
                    | StdTrait::RangeBounds
                    | StdTrait::SliceIndex
                    | StdTrait::Try
                    | StdTrait::FromResidual
                    | StdTrait::Residual
            )
        ) || self.resolver.is_user(trait_id)
    }

    fn runtime_trait_id(&self, trait_id: TraitId) -> bool {
        match trait_id {
            TraitId::Std(trait_id) => !trait_id.is_marker(),
            TraitId::User(_) => true,
        }
    }
}
