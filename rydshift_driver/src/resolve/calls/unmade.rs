//! Calls into `proc_macro`, values built and patterns matched, of a type of which no value exists
//! in a translated program: a span or a token, which only the compiler's bridge makes, and a
//! program that is no procedural macro has no bridge. Such an expression is never reached, so it
//! is its operands evaluated up to the first of those, which cannot give a value, matched with no
//! arms; such a pattern never matches, so its arm is never taken.

use rustc_middle::thir::{Pat, PatKind};
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::def_id::DefId;
use rustc_span::sym;
use rydshift_ir::body::{Block, Statement};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of `callee`, where `callee` is a function of `proc_macro` and one of
    /// the operands is of a type of which no value exists: never reached.
    pub(super) fn unmade_call<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let tcx = self.resolver.tcx;
        let first = (tcx.crate_name(callee.krate) == sym::proc_macro)
            .then(|| site.operands.iter().position(|ty| self.is_unmade(*ty)))
            .flatten();
        let Some(first) = first else {
            return Err(operands);
        };
        let values = self.resolved_operands(operands);
        let ty = self.ty(site.output, site.span);
        let span = self.resolver.span(site.span);
        match unreached(values, first, ty, span) {
            Some(expression) => Ok(expression),
            None => {
                self.resolver.error(
                    site.span,
                    "rydshift: a call into `proc_macro` lost the operand no value of exists",
                );
                Ok(self.unsupported_value(site))
            }
        }
    }

    /// Whether `pattern` never matches: some part of it that every value it matches has is of a
    /// type of which no value exists.
    pub(in crate::resolve) fn never_matches(&self, pattern: &Pat<'tcx>) -> bool {
        if self.is_unmade(pattern.ty) {
            return true;
        }
        match &pattern.kind {
            PatKind::Or { pats } => pats
                .iter()
                .all(|alternative| self.never_matches(alternative)),
            PatKind::Leaf { subpatterns } | PatKind::Variant { subpatterns, .. } => subpatterns
                .iter()
                .any(|field| self.never_matches(&field.pattern)),
            PatKind::Binding {
                subpattern: Some(subpattern),
                ..
            }
            | PatKind::Deref { subpattern, .. }
            | PatKind::DerefPattern { subpattern, .. } => self.never_matches(subpattern),
            PatKind::Slice { prefix, suffix, .. } | PatKind::Array { prefix, suffix, .. } => prefix
                .iter()
                .chain(suffix.iter())
                .any(|element| self.never_matches(element)),
            // The pinned rustc lowers a guard pattern as irrefutable, without its subpattern.
            PatKind::Binding {
                subpattern: None, ..
            }
            | PatKind::Wild
            | PatKind::Missing
            | PatKind::Constant { .. }
            | PatKind::Range(_)
            | PatKind::Never
            | PatKind::Guard { .. }
            | PatKind::Error(_) => false,
        }
    }

    /// Whether `ty`, under any references, is a type of `proc_macro` of which no value exists.
    pub(in crate::resolve) fn is_unmade(&self, ty: Ty<'tcx>) -> bool {
        let mut current = ty;
        while let TyKind::Ref(_, pointee, _) = current.kind() {
            current = *pointee;
        }
        let TyKind::Adt(adt, _) = current.kind() else {
            return false;
        };
        matches!(
            StdType::parse(&std_path(self.resolver.tcx, adt.did())),
            Some(StdType::ProcMacro(held)) if held.is_unmade()
        )
    }
}

/// `values` evaluated in order up to the one at `first`, of which no value exists, then that one
/// matched with no arms: an expression of `ty` that is never reached. `None` where `values` has
/// no value at `first`.
pub(in crate::resolve) fn unreached(
    values: Vec<Expression>,
    first: usize,
    ty: Type,
    span: SpanId,
) -> Option<Expression> {
    let mut values = values.into_iter();
    let statements = values
        .by_ref()
        .take(first)
        .map(Statement::Expression)
        .collect();
    let unmade = values.next()?;
    Some(Expression {
        kind: ExpressionKind::Block(Block {
            statements,
            tail: Some(Box::new(Expression {
                kind: ExpressionKind::Match {
                    scrutinee: Box::new(unmade),
                    arms: Vec::new(),
                },
                ty: ty.clone(),
                span,
            })),
        }),
        ty,
        span,
    })
}
