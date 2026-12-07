//! Temporaries: values used as places, and the scope rustc drops each of them in.

use rustc_ast::ByRef;
use rustc_middle::middle::region::{Scope, ScopeData};
use rustc_middle::thir::{ExprId, ExprKind, Pat, PatKind};
use rustc_middle::ty::{Ty, TyKind};
use rydshift_ir::expression::{Expression, ExpressionKind, TemporaryScope};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::symbol::ScopeId;

use super::BodyResolver;
use super::moves::matched::takes_whole;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Resolves an operand that is used as a place.
    pub(in crate::resolve) fn place_operand(&mut self, id: ExprId) -> Expression {
        let value = self.expr(id);
        self.held(id, value)
    }

    /// `value`, the resolved expression `id`, where it is read in place and not moved. A place
    /// is itself; a value whose drop has an effect lives in a temporary.
    pub(in crate::resolve) fn held(&mut self, id: ExprId, value: Expression) -> Expression {
        let id = self.unwrapped(id);
        let expr = &self.thir[id];
        if matches!(
            expr.kind,
            ExprKind::VarRef { .. }
                | ExprKind::UpvarRef { .. }
                | ExprKind::Field { .. }
                | ExprKind::Index { .. }
                | ExprKind::Deref { .. }
                | ExprKind::StaticRef { .. }
        ) || !self.dropped(expr.ty)
        {
            return value;
        }
        let Some(scope) = self.temporary_scope(id) else {
            return value;
        };
        self.held_at(id, value, scope)
    }

    /// `value` kept as a temporary dropped by `scope`, where a lifetime-extending `let`
    /// gives rustc no temporary scope on the initializer itself.
    pub(in crate::resolve) fn held_at(
        &mut self,
        id: ExprId,
        value: Expression,
        scope: TemporaryScope,
    ) -> Expression {
        if value.place_step().is_some()
            || scoped_temporary(&value)
            || !self.dropped(self.thir[id].ty)
        {
            return value;
        }
        let span = self.thir[id].span;
        let local = self.declare(None, "temporary", value.ty.clone(), true, span);
        Expression {
            ty: value.ty.clone(),
            span: value.span,
            kind: ExpressionKind::Temporary {
                value: Box::new(value),
                scope,
                local,
            },
        }
    }

    /// Whether letting go of a value of `ty` does anything: rustc's drop glue, or a value the
    /// island keeps that it holds by value, whose box the island frees though its type has no
    /// destructor.
    fn dropped(&self, ty: Ty<'tcx>) -> bool {
        ty.needs_drop(self.resolver.tcx, self.typing_env) || self.holds_kept(ty, &mut Vec::new())
    }

    /// Whether `ty` holds, by value, a value of a type the island keeps that is not `Copy`, whose
    /// handle is let go of as the value is. `seen` is what is looked into.
    fn holds_kept(&self, ty: Ty<'tcx>, seen: &mut Vec<Ty<'tcx>>) -> bool {
        if seen.contains(&ty) {
            return false;
        }
        seen.push(ty);
        let tcx = self.resolver.tcx;
        match ty.kind() {
            TyKind::Adt(adt, _) if self.resolver.stays_in_island(adt.did()) => {
                !tcx.type_is_copy_modulo_regions(self.typing_env, ty)
            }
            TyKind::Adt(adt, arguments) => adt
                .all_fields()
                .any(|field| self.holds_kept(field.ty(tcx, arguments).skip_normalization(), seen)),
            TyKind::Tuple(parts) => parts.iter().any(|part| self.holds_kept(part, seen)),
            TyKind::Array(element, _) => self.holds_kept(*element, seen),
            _ => false,
        }
    }

    /// The scrutinee `value` of patterns that are alternatives. Unless they take all of it, it
    /// is read in place.
    /// `consumed` says that every pattern moves each part of it that has a destructor.
    pub(in crate::resolve) fn matched<'pattern>(
        &mut self,
        id: ExprId,
        value: Expression,
        patterns: impl IntoIterator<Item = &'pattern Pattern>,
        consumed: bool,
    ) -> Expression {
        if consumed || takes_whole(patterns) {
            value
        } else {
            self.held(id, value)
        }
    }

    /// Whether matching a value against `pattern` moves every part of it that has a destructor,
    /// so that nothing of it is left to drop.
    pub(in crate::resolve) fn pattern_consumes(&self, pattern: &Pat<'tcx>) -> bool {
        let tcx = self.resolver.tcx;
        let kept = |ty: Ty<'tcx>| !ty.needs_drop(tcx, self.typing_env);
        match &pattern.kind {
            PatKind::Binding { mode, .. } => mode.0 == ByRef::No || kept(pattern.ty),
            PatKind::Or { pats } => pats.iter().all(|pattern| self.pattern_consumes(pattern)),
            PatKind::Leaf { subpatterns } | PatKind::Variant { subpatterns, .. } => {
                if matches!(pattern.ty.kind(), TyKind::Adt(adt, _) if adt.has_dtor(tcx)) {
                    return false;
                }
                let fields: Vec<Ty<'tcx>> = match (&pattern.kind, pattern.ty.kind()) {
                    (_, TyKind::Tuple(fields)) => fields.iter().collect(),
                    (
                        PatKind::Variant {
                            adt_def,
                            args,
                            variant_index,
                            ..
                        },
                        _,
                    ) => adt_def
                        .variant(*variant_index)
                        .fields
                        .iter()
                        .map(|field| field.ty(tcx, args).skip_normalization())
                        .collect(),
                    (_, TyKind::Adt(adt, args)) if adt.is_struct() => adt
                        .non_enum_variant()
                        .fields
                        .iter()
                        .map(|field| field.ty(tcx, args).skip_normalization())
                        .collect(),
                    _ => return kept(pattern.ty),
                };
                fields.into_iter().enumerate().all(|(index, field)| {
                    match subpatterns
                        .iter()
                        .find(|subpattern| subpattern.field.as_usize() == index)
                    {
                        Some(subpattern) => self.pattern_consumes(&subpattern.pattern),
                        None => kept(field),
                    }
                })
            }
            _ => kept(pattern.ty),
        }
    }

    /// `value` as the scope `scope`, when a temporary is dropped at its end.
    pub(in crate::resolve) fn close_scope(&self, scope: Scope, value: Expression) -> Expression {
        match self.temporary_scopes.get(&scope) {
            Some(scope) => Expression {
                ty: value.ty.clone(),
                span: value.span,
                kind: ExpressionKind::Scope {
                    scope: *scope,
                    value: Box::new(value),
                },
            },
            None => value,
        }
    }

    /// The id of `scope`, when a temporary is dropped at its end.
    pub(in crate::resolve) fn temporary_scope_id(&self, scope: Scope) -> Option<ScopeId> {
        self.temporary_scopes.get(&scope).copied()
    }

    /// The expression behind the wrappers that say where a value is used.
    pub(in crate::resolve) fn unwrapped(&self, mut id: ExprId) -> ExprId {
        loop {
            match &self.thir[id].kind {
                ExprKind::Scope { value, .. }
                | ExprKind::ValueExpr { source: value }
                | ExprKind::ValueTypeAscription { source: value, .. }
                | ExprKind::PlaceTypeAscription { source: value, .. } => id = *value,
                _ => return id,
            }
        }
    }

    /// Records where the local that a `super let` declares is dropped. rustc drops every other
    /// local with the rest of the block its `let` is in, `remainder`.
    pub(in crate::resolve) fn extend_local(&mut self, pattern: &Pat<'tcx>, remainder: Scope) {
        let PatKind::Binding { var, .. } = &pattern.kind else {
            return;
        };
        let Some(owner) = self.owner.as_local() else {
            return;
        };
        let tree = self.resolver.tcx.region_scope_tree(owner);
        let Some(scope) = tree.var_scope(var.0.local_id) else {
            return;
        };
        if scope == remainder {
            return;
        }
        let extended = self.drop_scope(scope);
        if let Some(local) = self
            .local(*var)
            .and_then(|local| self.locals.get_mut(local.0))
        {
            local.extended = Some(extended);
        }
    }

    /// Where rustc drops the temporary of expression `id`. `None` for one that is never
    /// dropped: a constant holds it.
    fn temporary_scope(&mut self, id: ExprId) -> Option<TemporaryScope> {
        let tree = self.resolver.tcx.region_scope_tree(self.owner.as_local()?);
        let scope = tree
            .temporary_scope(self.thir[id].temp_scope_id)
            .temp_lifetime?;
        Some(self.drop_scope(scope))
    }

    /// The scope `scope` as the IR names it.
    pub(super) fn drop_scope(&mut self, scope: Scope) -> TemporaryScope {
        match scope.data {
            // The rest of the block after a `let`: the temporary is extended to it.
            ScopeData::Remainder(_) => TemporaryScope::Block,
            ScopeData::Node
            | ScopeData::CallSite
            | ScopeData::Arguments
            | ScopeData::Destruction
            | ScopeData::IfThen
            | ScopeData::IfThenRescope
            | ScopeData::MatchGuard => {
                let next = ScopeId(self.temporary_scopes.len());
                TemporaryScope::Scope(*self.temporary_scopes.entry(scope).or_insert(next))
            }
        }
    }
}

fn scoped_temporary(mut expression: &Expression) -> bool {
    while let ExpressionKind::Scope { value, .. } = &expression.kind {
        expression = value;
    }
    matches!(expression.kind, ExpressionKind::Temporary { .. })
}
