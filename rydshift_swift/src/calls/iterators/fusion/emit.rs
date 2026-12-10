//! Loop emission helpers for Swift iterator chain fusion.

use rydshift_ir::item::Param;
use rydshift_ir::symbol::SpanId;

use super::recognize::{Chain, ChainSource, ChainStep, SequenceKind};
use crate::body::Lowering;
use crate::swift::names::{Access, Locals, statement_names};
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::integer;

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn bind_fusion_param(
        &mut self,
        param: &'ir Param,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let ignored = self
            .body
            .local(param.local)
            .is_some_and(|declared| declared.name == "_");
        let name = if ignored {
            "_".to_owned()
        } else {
            self.declare(param.local, param.span)
        };
        let ty = self.ty(&param.ty, param.span)?;
        if !ignored && self.variable(param.local) {
            out.push(Statement::Var {
                name,
                ty: Some(ty),
                value: Some(value),
            });
        } else {
            out.push(Statement::Let {
                name,
                ty: Some(ty),
                value: Some(value),
            });
        }
        Some(())
    }

    fn apply_chain_steps(
        &mut self,
        steps: &[ChainStep<'ir>],
        mut current: SwiftExpression,
        label: &str,
        out: &mut Vec<Statement>,
    ) -> Result<Option<SwiftExpression>, ()> {
        for step in steps {
            match step {
                ChainStep::Copied => {}
                ChainStep::Filter { param, body } => {
                    let saved = match &current {
                        SwiftExpression::Name(name) => SwiftExpression::Name(name.clone()),
                        _ => self.spill(current, out),
                    };
                    if self.bind_fusion_param(param, saved.clone(), out).is_none() {
                        return Err(());
                    }
                    let Some(pred) = self.value(body, out) else {
                        return if self.module.failed() {
                            Err(())
                        } else {
                            Ok(None)
                        };
                    };
                    out.push(Statement::If {
                        condition: SwiftExpression::Prefix {
                            operator: "!",
                            operand: Box::new(pred),
                        },
                        then: vec![Statement::Continue(Some(label.to_owned()))],
                        otherwise: None,
                    });
                    current = saved;
                }
                ChainStep::Map { param, body } => {
                    if self.bind_fusion_param(param, current, out).is_none() {
                        return Err(());
                    }
                    let Some(mapped) = self.value(body, out) else {
                        return if self.module.failed() {
                            Err(())
                        } else {
                            Ok(None)
                        };
                    };
                    current = mapped;
                }
            }
        }
        Ok(Some(current))
    }

    pub(super) fn emit_fused_loop(
        &mut self,
        chain: &Chain<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
        setup_after_source: impl FnOnce(&mut Self, &mut Vec<Statement>) -> Option<()>,
        per_item: impl FnOnce(&mut Self, SwiftExpression, &str, &mut Vec<Statement>) -> Option<()>,
    ) -> Option<()> {
        let label = self.label();
        match &chain.source {
            ChainSource::Range {
                start,
                end,
                inclusive,
                int,
            } => {
                let mut bounds = self.operands([*start, *end].into_iter(), out)?.into_iter();
                let (Some(start_val), Some(end_val)) = (bounds.next(), bounds.next()) else {
                    return None;
                };
                let start_name = self.spill(start_val, out);
                let end_name = self.spill(end_val, out);
                setup_after_source(self, out)?;
                let cursor = self.fresh("i");
                let mut body = Vec::new();
                match self.apply_chain_steps(
                    &chain.steps,
                    SwiftExpression::Name(cursor.clone()),
                    &label,
                    &mut body,
                ) {
                    Ok(Some(item)) => {
                        if per_item(self, item, &label, &mut body).is_none() && self.module.failed()
                        {
                            return None;
                        }
                    }
                    Ok(None) => {}
                    Err(()) => return None,
                }
                let (guard_op, range_op) = if *inclusive {
                    ("<=", "...")
                } else {
                    ("<", "..<")
                };
                let condition = SwiftExpression::Binary {
                    operator: guard_op,
                    lhs: Box::new(start_name.clone()),
                    rhs: Box::new(end_name.clone()),
                };
                let sequence = SwiftExpression::Binary {
                    operator: range_op,
                    lhs: Box::new(start_name),
                    rhs: Box::new(end_name),
                };
                let mut cursor_used = false;
                statement_names(&body, Locals::Walked, &mut |found, access| {
                    if access == Access::Read && found == cursor {
                        cursor_used = true;
                    }
                });
                let loop_name = if cursor_used { cursor } else { "_".to_owned() };
                out.push(Statement::If {
                    condition,
                    then: vec![Statement::ForIn {
                        label: Some(label),
                        name: loop_name,
                        ty: integer(*int),
                        sequence,
                        body,
                    }],
                    otherwise: None,
                });
                Some(())
            }
            ChainSource::Sequence {
                expr,
                kind,
                element,
            } => {
                let value = self.value(expr, out)?;
                let sequence = match kind {
                    SequenceKind::Vec => value.member("elements"),
                    SequenceKind::Direct => value,
                };
                let seq_held = self.spill(sequence, out);
                setup_after_source(self, out)?;
                let elem_name = self.fresh("item");
                let elem_ty = self.ty(element, span)?;
                let mut body = Vec::new();
                match self.apply_chain_steps(
                    &chain.steps,
                    SwiftExpression::Name(elem_name.clone()),
                    &label,
                    &mut body,
                ) {
                    Ok(Some(item)) => {
                        if per_item(self, item, &label, &mut body).is_none() && self.module.failed()
                        {
                            return None;
                        }
                    }
                    Ok(None) => {}
                    Err(()) => return None,
                }
                let mut elem_used = false;
                statement_names(&body, Locals::Walked, &mut |found, access| {
                    if access == Access::Read && found == elem_name {
                        elem_used = true;
                    }
                });
                let loop_name = if elem_used { elem_name } else { "_".to_owned() };
                out.push(Statement::ForIn {
                    label: Some(label),
                    name: loop_name,
                    ty: elem_ty,
                    sequence: seq_held,
                    body,
                });
                Some(())
            }
        }
    }
}
