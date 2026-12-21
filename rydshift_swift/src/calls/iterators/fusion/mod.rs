//! Conservative iterator chain fusion for Swift: lowers pure chains over integer ranges
//! (`a..b`, `a..=b`) and plain arrays/slices/vectors (`&Vec<T>`, `&[T; N]`, `&[T]`) with inline
//! `map` / `filter` / `copied` adapters directly into native Swift `for ... in` loops.

mod emit;
mod recognize;

use rydshift_ir::expression::Expression;
use rydshift_ir::item::Param;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use self::recognize::{
    Chain, count_is_usize_safe, is_plain_scalar, is_shared_scalar, pure_closure, recognize_chain,
};
use crate::body::{Dest, Lowering};
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::integer;

impl<'ir> Lowering<'ir, '_> {
    /// Fuses a pure iterator consumer call over an inline integer range or plain array/slice/vec
    /// chain into a direct Swift `for ... in` loop. Returns `None` to fall back to `Iter`, or
    /// `Some(result)` when the chain was lowered (where `result` is `None` only on error/diverge).
    pub(super) fn try_fused_iter_call(
        &mut self,
        function: IterFunction,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        if self.suspending || self.module.has_glue(output, span) != Some(false) {
            return None;
        }
        let receiver = arguments.first()?;
        // References to elements the crate reads the addresses of are the runtime's placed ones.
        let mut placed = false;
        rydshift_ir::walk_ref::visit_expression(receiver, &mut |part| {
            let item = crate::types::iterators::yielded(&part.ty);
            placed |= self.module.held_reference(&part.ty)
                || item.is_some_and(|item| self.module.held_reference(&item))
                || matches!(&part.ty, Type::Reference { pointee, .. }
                if self.module.addressed_pointee(pointee.peel_references())
                    || match pointee.as_ref() {
                        Type::Slice(element) | Type::Array { element, .. } => {
                            self.module.addressed_pointee(element)
                        }
                        Type::Std(rydshift_ir::std_item::StdType::Vec, elements) => elements
                            .first()
                            .is_some_and(|element| self.module.addressed_pointee(element)),
                        _ => false,
                    });
        });
        if placed {
            return None;
        }
        let chain = recognize_chain(receiver)?;
        match function {
            IterFunction::Fold if arguments.len() == 3 => {
                let init = arguments.get(1)?;
                if self.module.has_glue(&init.ty, init.span) != Some(false) {
                    return None;
                }
                let (params, body) = pure_closure(arguments.get(2)?, 2)?;
                let (acc_param, item_param) = (params.first()?, params.get(1)?);
                if self.module.has_glue(&acc_param.ty, acc_param.span) != Some(false)
                    || !is_shared_scalar(&item_param.ty)
                {
                    return None;
                }
                Some(
                    self.emit_fused_fold(
                        &chain, init, acc_param, item_param, body, output, span, out,
                    ),
                )
            }
            IterFunction::ForEach if arguments.len() == 2 => {
                let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                let item_param = params.first()?;
                if !is_shared_scalar(&item_param.ty) {
                    return None;
                }
                Some(self.emit_fused_for_each(&chain, item_param, body, span, out))
            }
            IterFunction::Any | IterFunction::All if arguments.len() == 2 => {
                let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                let item_param = params.first()?;
                if !is_shared_scalar(&item_param.ty) {
                    return None;
                }
                Some(self.emit_fused_predicate(
                    &chain,
                    item_param,
                    body,
                    function == IterFunction::Any,
                    span,
                    out,
                ))
            }
            IterFunction::Find if arguments.len() == 2 => {
                if !is_plain_scalar(&chain.item_ty) {
                    return None;
                }
                let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                let item_param = params.first()?;
                if !is_shared_scalar(&item_param.ty) {
                    return None;
                }
                Some(self.emit_fused_find(&chain, item_param, body, output, span, out))
            }
            IterFunction::Count if arguments.len() == 1 => {
                if !count_is_usize_safe(&chain.source) {
                    return None;
                }
                Some(self.emit_fused_count(&chain, span, out))
            }
            _ => None,
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "fused fold lowering takes the recognized chain, init, closure parts, output, and statement sink"
    )]
    fn emit_fused_fold(
        &mut self,
        chain: &Chain<'ir>,
        init: &'ir Expression,
        acc_param: &'ir Param,
        item_param: &'ir Param,
        body: &'ir Expression,
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let acc = self.fresh("acc");
        let acc_ty = self.ty(output, span)?;
        let acc_for_setup = acc.clone();
        let acc_for_item = acc.clone();
        self.emit_fused_loop(
            chain,
            span,
            out,
            |lowering, out| {
                let init_val = lowering.value(init, out)?;
                out.push(Statement::Var {
                    name: acc_for_setup,
                    ty: Some(acc_ty),
                    value: Some(init_val),
                });
                Some(())
            },
            |lowering, item, _, body_out| {
                lowering.bind_fusion_param(
                    acc_param,
                    SwiftExpression::Name(acc_for_item.clone()),
                    body_out,
                )?;
                lowering.bind_fusion_param(item_param, item, body_out)?;
                let next = lowering.value(body, body_out)?;
                body_out.push(Statement::Assign {
                    target: SwiftExpression::Name(acc_for_item),
                    value: next,
                });
                Some(())
            },
        )?;
        Some(SwiftExpression::Name(acc))
    }

    fn emit_fused_for_each(
        &mut self,
        chain: &Chain<'ir>,
        item_param: &'ir Param,
        body: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.emit_fused_loop(
            chain,
            span,
            out,
            |_, _| Some(()),
            |lowering, item, _, body_out| {
                lowering.bind_fusion_param(item_param, item, body_out)?;
                let _ = lowering.lower_into(body, &Dest::Discard, body_out);
                Some(())
            },
        )?;
        Some(SwiftExpression::Tuple(Vec::new()))
    }

    fn emit_fused_predicate(
        &mut self,
        chain: &Chain<'ir>,
        item_param: &'ir Param,
        body: &'ir Expression,
        is_any: bool,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let result = self.fresh("found");
        let result_setup = result.clone();
        let result_item = result.clone();
        self.emit_fused_loop(
            chain,
            span,
            out,
            |_, out| {
                out.push(Statement::Var {
                    name: result_setup,
                    ty: Some(SwiftType::named("Swift", &["Bool"])),
                    value: Some(SwiftExpression::Literal(Literal::Bool(!is_any))),
                });
                Some(())
            },
            |lowering, item, label, body_out| {
                lowering.bind_fusion_param(item_param, item, body_out)?;
                let pred = lowering.value(body, body_out)?;
                let condition = if is_any {
                    pred
                } else {
                    SwiftExpression::Prefix {
                        operator: "!",
                        operand: Box::new(pred),
                    }
                };
                body_out.push(Statement::If {
                    condition,
                    then: vec![
                        Statement::Assign {
                            target: SwiftExpression::Name(result_item),
                            value: SwiftExpression::Literal(Literal::Bool(is_any)),
                        },
                        Statement::Break(Some(label.to_owned())),
                    ],
                    otherwise: None,
                });
                Some(())
            },
        )?;
        Some(SwiftExpression::Name(result))
    }

    fn emit_fused_find(
        &mut self,
        chain: &Chain<'ir>,
        item_param: &'ir Param,
        body: &'ir Expression,
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let found = self.fresh("found");
        let found_ty = self.ty(output, span)?;
        let found_setup = found.clone();
        let found_item = found.clone();
        self.emit_fused_loop(
            chain,
            span,
            out,
            |_, out| {
                out.push(Statement::Var {
                    name: found_setup,
                    ty: Some(found_ty),
                    value: Some(SwiftExpression::Implicit("none".to_owned())),
                });
                Some(())
            },
            |lowering, item, label, body_out| {
                let saved = match &item {
                    SwiftExpression::Name(name) => SwiftExpression::Name(name.clone()),
                    _ => lowering.spill(item, body_out),
                };
                lowering.bind_fusion_param(item_param, saved.clone(), body_out)?;
                let pred = lowering.value(body, body_out)?;
                body_out.push(Statement::If {
                    condition: pred,
                    then: vec![
                        Statement::Assign {
                            target: SwiftExpression::Name(found_item),
                            value: SwiftExpression::Implicit("some".to_owned()).call(vec![saved]),
                        },
                        Statement::Break(Some(label.to_owned())),
                    ],
                    otherwise: None,
                });
                Some(())
            },
        )?;
        Some(SwiftExpression::Name(found))
    }

    fn emit_fused_count(
        &mut self,
        chain: &Chain<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let count = self.fresh("count");
        let uint_ty = integer(IntType::Usize);
        let count_setup = count.clone();
        let count_item = count.clone();
        let zero = SwiftExpression::Typed {
            literal: Literal::Integer {
                magnitude: 0,
                negative: false,
            },
            ty: uint_ty.clone(),
        };
        let one = SwiftExpression::Typed {
            literal: Literal::Integer {
                magnitude: 1,
                negative: false,
            },
            ty: uint_ty.clone(),
        };
        self.emit_fused_loop(
            chain,
            span,
            out,
            |_, out| {
                out.push(Statement::Var {
                    name: count_setup,
                    ty: Some(uint_ty),
                    value: Some(zero),
                });
                Some(())
            },
            |_, _, _, body_out| {
                body_out.push(Statement::Assign {
                    target: SwiftExpression::Name(count_item.clone()),
                    value: SwiftExpression::Binary {
                        operator: "&+",
                        lhs: Box::new(SwiftExpression::Name(count_item)),
                        rhs: Box::new(one),
                    },
                });
                Some(())
            },
        )?;
        Some(SwiftExpression::Name(count))
    }
}
