//! Calls into `proc_macro` handed a value of a type of which no value exists in a translated
//! program: a span or a token, which only the compiler's bridge makes, and a program that is no
//! procedural macro has no bridge. Such a call is never reached, so it is its operands evaluated
//! up to the first of those, which cannot give a value, matched with no arms.

use rustc_middle::ty::{Ty, TyKind};
use rustc_span::def_id::DefId;
use rustc_span::sym;
use rydshift_ir::body::{Block, Statement};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;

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
        let mut values = self.resolved_operands(operands).into_iter();
        let statements = values
            .by_ref()
            .take(first)
            .map(Statement::Expression)
            .collect();
        let span = self.resolver.span(site.span);
        let Some(unmade) = values.next() else {
            self.resolver.error(
                site.span,
                "rydshift: a call into `proc_macro` lost the operand no value of exists",
            );
            return Ok(self.unsupported_value(site));
        };
        let ty = self.ty(site.output, site.span);
        Ok(Expression {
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

    /// Whether `ty`, under any references, is a type of `proc_macro` of which no value exists.
    fn is_unmade(&self, ty: Ty<'tcx>) -> bool {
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
