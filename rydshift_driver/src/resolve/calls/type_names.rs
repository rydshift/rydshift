//! `type_name` and `type_name_of_val`. The name is the one rustc's intrinsic writes, a constant
//! of each type a call names in full; generic code reads it of the layout it is handed.

use rustc_middle::ty::{GenericArgsRef, TypeVisitableExt};
use rustc_span::def_id::DefId;
use rydshift_ir::body::{Block, Statement};
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::layout::LayoutFunction;

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of `type_name` or `type_name_of_val` of a type that names no parameter:
    /// the name, after the reference `type_name_of_val` is handed is evaluated.
    pub(super) fn named_type<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        callee_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let tcx = self.resolver.tcx;
        let Some(StdItem::Layout(
            function @ (LayoutFunction::TypeName | LayoutFunction::TypeNameOfVal),
        )) = StdItem::parse(&std_path(tcx, callee))
        else {
            return Err(operands);
        };
        let Some(named) = callee_args.types().next() else {
            return Err(operands);
        };
        if named.has_param() {
            return Err(operands);
        }
        let name = rustc_const_eval::util::type_name(tcx, tcx.erase_and_anonymize_regions(named));
        let ty = self.ty(site.output, site.span);
        let span = self.resolver.span(site.span);
        let literal = Expression {
            kind: ExpressionKind::Literal(Literal::Str(name)),
            ty: ty.clone(),
            span,
        };
        if function == LayoutFunction::TypeName {
            return Ok(literal);
        }
        let statements = self
            .resolved_operands(operands)
            .into_iter()
            .map(Statement::Expression)
            .collect();
        Ok(Expression {
            kind: ExpressionKind::Block(Block {
                statements,
                tail: Some(Box::new(literal)),
            }),
            ty,
            span,
        })
    }
}
