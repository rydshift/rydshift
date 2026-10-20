//! Proofs required by selected standard trait implementations.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprId, ExprKind, LocalVarId, Pat, PatKind, StmtKind, Thir};
use rustc_middle::ty::{GenericArgsRef, TraitRef as RustTraitRef, Ty, TyCtxt, TyKind};
use rustc_span::Span;

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::site::CallSite;
use crate::ir::call::{Proof, TraitId};
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::fmt::{FmtFunction, FmtTrait};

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

    /// Proofs for `Argument::new_*`. A coercion to a trait object is not part of
    /// the value, so a bound on that object is proved for the type before it.
    pub(super) fn argument_new_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let clauses = self.argument_trait_clauses(def_id, generic_args);
        let object_bound = clauses.iter().any(|trait_ref| {
            formatting_trait(self.resolver.tcx, *trait_ref)
                && type_contains_trait_object(trait_ref.self_ty())
        });
        let concrete = object_bound
            .then(|| site.thir.and_then(|id| self.concrete_format_operand(id)))
            .flatten()
            .filter(|ty| !type_contains_trait_object(*ty));
        clauses
            .into_iter()
            .filter_map(|trait_ref| {
                let trait_ref = self.operand_trait_ref(trait_ref, concrete)?;
                let resolved = self.resolver.resolve_trait_ref(trait_ref, span)?;
                if matches!(
                    resolved.trait_id,
                    TraitId::Std(
                        StdTrait::Sized
                            | StdTrait::MetaSized
                            | StdTrait::Eq
                            | StdTrait::StructuralPartialEq
                            | StdTrait::TrivialClone
                            | StdTrait::Destruct
                    )
                ) {
                    return None;
                }
                Some(self.selected_proof(trait_ref, span))
            })
            .collect()
    }

    fn argument_trait_clauses(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Vec<RustTraitRef<'tcx>> {
        let tcx = self.resolver.tcx;
        tcx.clauses_of(def_id)
            .instantiate(tcx, generic_args)
            .clauses
            .into_iter()
            .filter_map(|clause| clause.skip_normalization().as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .filter(|trait_ref| {
                self.resolver.is_user(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id)).is_some()
            })
            .collect()
    }

    /// Uses the concrete operand before a compiler-internal trait-object coercion when present.
    fn operand_trait_ref(
        &self,
        trait_ref: RustTraitRef<'tcx>,
        concrete: Option<Ty<'tcx>>,
    ) -> Option<RustTraitRef<'tcx>> {
        if !formatting_trait(self.resolver.tcx, trait_ref)
            || !type_contains_trait_object(trait_ref.self_ty())
        {
            return Some(trait_ref);
        }
        Some(concrete.map_or(trait_ref, |concrete| {
            RustTraitRef::new(self.resolver.tcx, trait_ref.def_id, [concrete])
        }))
    }

    /// The call operand's type with coercions to a trait object removed.
    fn concrete_format_operand(&self, id: ExprId) -> Option<Ty<'tcx>> {
        let ExprKind::Call { args, .. } = &self.thir[id].kind else {
            return None;
        };
        let mut current = *args.first()?;
        let mut seen = Vec::new();
        loop {
            if seen.contains(&current) {
                return None;
            }
            seen.push(current);
            let step = {
                let expr = &self.thir[current];
                let dynamic = type_contains_trait_object(expr.ty);
                match &expr.kind {
                    ExprKind::Scope { value, .. }
                    | ExprKind::ValueExpr { source: value }
                    | ExprKind::NeverToAny { source: value }
                    | ExprKind::ValueTypeAscription { source: value, .. }
                    | ExprKind::PlaceTypeAscription { source: value, .. }
                    | ExprKind::ByUse { expr: value, .. } => OperandStep::Continue(*value),
                    ExprKind::Borrow { arg, .. }
                    | ExprKind::Deref { arg }
                    | ExprKind::Cast { source: arg }
                    | ExprKind::PointerCoercion { source: arg, .. }
                    | ExprKind::Reborrow { source: arg, .. }
                        if dynamic =>
                    {
                        OperandStep::Continue(*arg)
                    }
                    ExprKind::Field { lhs, name, .. } if dynamic => OperandStep::Field {
                        base: *lhs,
                        index: name.as_usize(),
                    },
                    _ if dynamic => return None,
                    _ => OperandStep::Done(expr.ty),
                }
            };
            match step {
                OperandStep::Continue(next) => current = next,
                OperandStep::Field { base, index } => {
                    current = self.tuple_field_operand(base, index, &mut seen)?;
                }
                OperandStep::Done(ty) => return Some(ty),
            }
        }
    }

    fn tuple_field_operand(
        &self,
        base: ExprId,
        index: usize,
        seen: &mut Vec<ExprId>,
    ) -> Option<ExprId> {
        let base = unwrap_operand(self.thir, base, seen)?;
        let var = match &self.thir[base].kind {
            ExprKind::Tuple { fields } => return fields.get(index).copied(),
            ExprKind::VarRef { id } => *id,
            _ => return None,
        };
        let initializer = self.binding_initializer(var)?;
        let tuple = unwrap_operand(self.thir, initializer, seen)?;
        match &self.thir[tuple].kind {
            ExprKind::Tuple { fields } => fields.get(index).copied(),
            _ => None,
        }
    }

    fn binding_initializer(&self, var: LocalVarId) -> Option<ExprId> {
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

enum OperandStep<'tcx> {
    Continue(ExprId),
    Field { base: ExprId, index: usize },
    Done(Ty<'tcx>),
}

fn formatting_trait(tcx: TyCtxt<'_>, trait_ref: RustTraitRef<'_>) -> bool {
    matches!(
        StdTrait::parse(&std_path(tcx, trait_ref.def_id)),
        Some(StdTrait::Fmt(_))
    )
}

/// A trait object, or a reference to one. Other type constructors are not a
/// formatting bound's self type.
fn type_contains_trait_object(ty: Ty<'_>) -> bool {
    match ty.kind() {
        TyKind::Dynamic(..) => true,
        TyKind::Ref(_, pointee, _) => type_contains_trait_object(*pointee),
        _ => false,
    }
}

fn unwrap_operand<'tcx>(
    thir: &Thir<'tcx>,
    mut id: ExprId,
    seen: &mut Vec<ExprId>,
) -> Option<ExprId> {
    loop {
        if seen.contains(&id) {
            return None;
        }
        seen.push(id);
        match &thir[id].kind {
            ExprKind::Scope { value, .. }
            | ExprKind::ValueExpr { source: value }
            | ExprKind::NeverToAny { source: value }
            | ExprKind::ValueTypeAscription { source: value, .. }
            | ExprKind::PlaceTypeAscription { source: value, .. }
            | ExprKind::ByUse { expr: value, .. } => id = *value,
            _ => return Some(id),
        }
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
