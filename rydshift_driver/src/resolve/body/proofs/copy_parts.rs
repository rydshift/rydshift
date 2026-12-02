//! Parts of a copied type that are `Copy` because a bound in scope proves it.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::ProofCx;
use crate::resolve::Resolver;
use crate::resolve::paths::std_path;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// One proof per distinct type that is `Copy` through a bound. An impl is walked into; a
    /// bound is kept and not walked past.
    pub(super) fn copy_bound_parts(&self, ty: Ty<'tcx>, span: Span) -> Vec<Proof> {
        let mut parts = Vec::new();
        let mut stack = Vec::new();
        self.walk_copy(ty, span, &mut parts, &mut stack);
        parts
    }

    fn walk_copy(
        &self,
        ty: Ty<'tcx>,
        span: Span,
        parts: &mut Vec<Proof>,
        stack: &mut Vec<Ty<'tcx>>,
    ) {
        let ty = self.normalize(ty);
        // What is copied as it is copies by a builtin impl, which copies through no bound; its
        // proof would resolve a type, such as a pointer's, that only an island may have.
        if stack.contains(&ty) || copied_as_value(ty) {
            return;
        }
        stack.push(ty);
        if let Some(proof) = self.try_prove(StdTrait::Copy, ty, &[], span) {
            match proof.source {
                ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. } => {
                    insert_bound_part(parts, proof);
                }
                ProofSource::Local(_) | ProofSource::Standard | ProofSource::Builtin => {
                    for part in self.value_parts(ty) {
                        self.walk_copy(part, span, parts, stack);
                    }
                }
                ProofSource::Vtable { .. }
                | ProofSource::TypeName(_)
                | ProofSource::HandedTypeName(_)
                | ProofSource::TypeIdentity(_)
                | ProofSource::Platform
                | ProofSource::OpaqueZip
                | ProofSource::HandedTypeIdentity(_) => {}
            }
        }
        let _frame = stack.pop();
    }

    /// What an impl holds by value. A reference, a pointer, a function pointer and a closure
    /// are not asked: they are copied as they are.
    fn value_parts(&self, ty: Ty<'tcx>) -> Vec<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        match ty.kind() {
            TyKind::Tuple(fields) => fields.iter().collect(),
            TyKind::Array(element, _) => vec![*element],
            TyKind::Adt(adt, args) if self.holds_value(adt.did()) => adt
                .variants()
                .iter()
                .flat_map(|variant| variant.fields.iter())
                .map(|field| field.ty(tcx, args).skip_normalization())
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Whether a copy of a value of `def_id` copies its parts: a platform's type is copied as
    /// itself, and none of its fields is translated.
    fn holds_value(&self, def_id: DefId) -> bool {
        (self.resolver.is_user(def_id) && !self.resolver.is_host_type(def_id))
            || matches!(
                StdType::parse(&std_path(self.resolver.tcx, def_id)),
                Some(
                    StdType::Option
                        | StdType::Result
                        | StdType::Reverse
                        | StdType::Bound
                        | StdType::Poll
                        | StdType::SendError
                        | StdType::TrySendError
                        | StdType::Range
                        | StdType::RangeInclusive
                        | StdType::RangeFrom
                        | StdType::RangeTo
                        | StdType::RangeToInclusive
                )
            )
    }

    /// A projection with no concrete binding stands as written.
    pub(super) fn normalize(&self, ty: Ty<'tcx>) -> Ty<'tcx> {
        match self
            .resolver
            .tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
        {
            Ok(normalized) => normalized,
            Err(_) => ty,
        }
    }
}

fn copied_as_value(ty: Ty<'_>) -> bool {
    matches!(
        ty.kind(),
        TyKind::Ref(..)
            | TyKind::RawPtr(..)
            | TyKind::FnPtr(..)
            | TyKind::Closure(..)
            | TyKind::CoroutineClosure(..)
    )
}

pub(super) fn insert_bound_part(parts: &mut Vec<Proof>, proof: Proof) {
    if parts
        .iter()
        .any(|existing| existing.trait_ref.self_ty == proof.trait_ref.self_ty)
    {
        return;
    }
    parts.push(proof);
}

/// Parts a `Copy` impl copies through a bound. Empty for every other impl.
pub(in crate::resolve) fn copy_impl_parts<'tcx>(
    resolver: &Resolver<'tcx>,
    impl_id: DefId,
    self_ty: Ty<'tcx>,
    span: Span,
    trait_ref: Option<&TraitRef>,
) -> Vec<Proof> {
    let Some(trait_ref) = trait_ref else {
        return Vec::new();
    };
    if trait_ref.trait_id != TraitId::Std(StdTrait::Copy) {
        return Vec::new();
    }
    ProofCx::new(resolver, impl_id).copy_bound_parts(self_ty, span)
}
