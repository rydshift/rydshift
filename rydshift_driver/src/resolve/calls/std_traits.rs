//! Proofs required by selected standard trait implementations.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprId, ExprKind, LocalVarId, Pat, PatKind, StmtKind};
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::{FmtFunction, FmtTrait};
use rydshift_ir::std_item::item::StdItem;

use super::super::body::BodyResolver;
use super::super::paths::{std_key, std_path};
use super::site::CallSite;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(super) fn format_field_impls(
        &self,
        function: FmtFunction,
        site: &CallSite<'tcx>,
    ) -> Vec<Proof> {
        let Some(id) = site.thir else {
            return Vec::new();
        };
        let ExprKind::Call { args, .. } = &self.thir[id].kind else {
            return Vec::new();
        };
        let positions: Box<dyn Iterator<Item = usize>> = match function {
            FmtFunction::DebugStructFinish(fields) => {
                Box::new((3..).step_by(2).take(usize::from(fields)))
            }
            FmtFunction::DebugTupleFinish(fields) => Box::new((2..).take(usize::from(fields))),
            FmtFunction::ArgumentsFromStr
            | FmtFunction::ArgumentNew(_)
            | FmtFunction::ArgumentCount
            | FmtFunction::Format
            | FmtFunction::Print
            | FmtFunction::Eprint
            | FmtFunction::MustUse
            | FmtFunction::ArgumentsAsStr
            | FmtFunction::Write(_)
            | FmtFunction::Formatter(_)
            | FmtFunction::Builder(_, _) => return Vec::new(),
        };
        positions
            .filter_map(|position| args.get(position))
            .map(|argument| self.format_argument_type(*argument))
            .map(|self_ty| {
                self.prove(
                    StdTrait::Fmt(FmtTrait::Debug),
                    self_ty,
                    &[],
                    self.thir[id].span,
                )
            })
            .collect()
    }

    /// The coercion to a trait object that `id`, an argument of such a call, is or reborrows.
    fn format_argument_coercion(&self, mut id: ExprId) -> Option<ExprId> {
        loop {
            match &self.thir[id].kind {
                ExprKind::Scope { value, .. }
                | ExprKind::Borrow { arg: value, .. }
                | ExprKind::Deref { arg: value } => id = *value,
                ExprKind::PointerCoercion { .. } => return Some(id),
                _ => return None,
            }
        }
    }

    fn format_argument_type(&self, mut id: ExprId) -> Ty<'tcx> {
        loop {
            match &self.thir[id].kind {
                ExprKind::Scope { value, .. }
                | ExprKind::Borrow { arg: value, .. }
                | ExprKind::Deref { arg: value }
                | ExprKind::PointerCoercion { source: value, .. } => id = *value,
                _ => return self.thir[id].ty,
            }
        }
    }

    /// Whether `id` is a field a derived `Debug` hands `debug_struct_field1_finish` or one of the
    /// calls beside it as a trait object, which is the field itself: each field's own impl writes
    /// it.
    pub(in crate::resolve) fn derived_debug_field(&self, id: ExprId) -> bool {
        let tcx = self.resolver.tcx;
        self.thir.exprs.iter().any(|expr| {
            let ExprKind::Call { fun, args, .. } = &expr.kind else {
                return false;
            };
            args.iter()
                .any(|argument| self.format_argument_coercion(*argument) == Some(id))
                && matches!(self.thir[*fun].ty.kind(), TyKind::FnDef(callee, _)
                if matches!(
                    StdItem::parse(&std_key(tcx, *callee)),
                    Some(StdItem::Fmt(
                        FmtFunction::DebugStructFinish(_) | FmtFunction::DebugTupleFinish(_)
                    ))
                ))
        })
    }

    /// Proofs for `Argument::new_*`, of the traits it is bound by that are no markers.
    pub(super) fn argument_new_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        self.resolver
            .clauses(def_id, generic_args)
            .into_iter()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .filter(|trait_ref| {
                self.resolver.is_user(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id)).is_some()
            })
            .filter_map(|trait_ref| {
                let resolved = self.resolver.resolve_trait_ref(trait_ref, span)?;
                if matches!(resolved.trait_id, TraitId::Std(trait_id) if trait_id.is_marker()) {
                    return None;
                }
                Some(self.selected_proof(trait_ref, span))
            })
            .collect()
    }

    pub(crate) fn binding_initializer(&self, var: LocalVarId) -> Option<ExprId> {
        self.thir.stmts.iter().find_map(|statement| {
            let StmtKind::Let {
                pattern,
                initializer,
                ..
            } = &statement.kind
            else {
                return None;
            };
            pattern_binds(pattern, var)
                .then_some(*initializer)
                .flatten()
        })
    }
}

fn pattern_binds(pattern: &Pat<'_>, var: LocalVarId) -> bool {
    match &pattern.kind {
        PatKind::Binding {
            var: bound,
            subpattern,
            ..
        } => {
            *bound == var
                || subpattern
                    .as_deref()
                    .is_some_and(|nested| pattern_binds(nested, var))
        }
        PatKind::Deref { subpattern, .. } | PatKind::DerefPattern { subpattern, .. } => {
            pattern_binds(subpattern, var)
        }
        PatKind::Guard { subpattern, .. } => pattern_binds(subpattern, var),
        PatKind::Variant { subpatterns, .. } | PatKind::Leaf { subpatterns } => subpatterns
            .iter()
            .any(|field| pattern_binds(&field.pattern, var)),
        PatKind::Or { pats } => pats.iter().any(|nested| pattern_binds(nested, var)),
        PatKind::Slice {
            prefix,
            slice,
            suffix,
        }
        | PatKind::Array {
            prefix,
            slice,
            suffix,
        } => {
            prefix.iter().any(|nested| pattern_binds(nested, var))
                || slice
                    .as_deref()
                    .is_some_and(|nested| pattern_binds(nested, var))
                || suffix.iter().any(|nested| pattern_binds(nested, var))
        }
        PatKind::Missing
        | PatKind::Wild
        | PatKind::Constant { .. }
        | PatKind::Range(_)
        | PatKind::Never
        | PatKind::Error(_) => false,
    }
}
