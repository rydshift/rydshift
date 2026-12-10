//! Chain recognition for TypeScript iterator fusion.

use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{ClosureKind, Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::types::{IntType, Type};
use rydshift_ir::walk_ref::visit_expression_shallow;

use crate::decisions::IntegerHolding;

#[derive(Clone, Copy)]
pub(super) enum StepKind {
    Number,
    Bigint,
}

pub(super) enum ChainSource<'ir> {
    Range {
        start: &'ir Expression,
        end: &'ir Expression,
        inclusive: bool,
        int: IntType,
        step: StepKind,
    },
    Array {
        array: &'ir Expression,
    },
}

pub(super) enum ChainStep<'ir> {
    Copied,
    Filter {
        param: &'ir Param,
        body: &'ir Expression,
    },
    Map {
        param: &'ir Param,
        body: &'ir Expression,
    },
}

pub(super) struct Chain<'ir> {
    pub(super) source: ChainSource<'ir>,
    pub(super) steps: Vec<ChainStep<'ir>>,
    pub(super) item_ty: Type,
}

pub(super) fn direct_step(int: IntType, holding: IntegerHolding) -> Option<StepKind> {
    match int {
        IntType::I8 | IntType::I16 | IntType::I32 | IntType::U8 | IntType::U16 | IntType::U32 => {
            Some(StepKind::Number)
        }
        IntType::Isize | IntType::Usize => match holding {
            IntegerHolding::Number => Some(StepKind::Number),
            IntegerHolding::Bigint => Some(StepKind::Bigint),
            IntegerHolding::Exact => None,
        },
        IntType::I64 | IntType::U64 | IntType::I128 | IntType::U128 => match holding {
            IntegerHolding::Number => None,
            IntegerHolding::Exact | IntegerHolding::Bigint => Some(StepKind::Bigint),
        },
    }
}

pub(super) fn is_plain_scalar(ty: &Type) -> bool {
    matches!(ty, Type::Int(_) | Type::Float(_) | Type::Bool | Type::Char)
}

pub(super) fn is_shared_scalar(ty: &Type) -> bool {
    match ty {
        Type::Reference {
            mutable: false,
            pointee,
        } => is_shared_scalar(pointee),
        _ => is_plain_scalar(ty),
    }
}

fn unwrap_scope(expression: &Expression) -> &Expression {
    match &expression.kind {
        ExpressionKind::Scope { value, .. } => unwrap_scope(value),
        _ => expression,
    }
}

fn has_own_return(expression: &Expression) -> bool {
    let mut found = false;
    visit_expression_shallow(expression, &mut |node| {
        if matches!(node.kind, ExpressionKind::Return(_)) {
            found = true;
        }
    });
    found
}

pub(super) fn pure_closure(
    expression: &Expression,
    arity: usize,
) -> Option<(&[Param], &Expression)> {
    let ExpressionKind::Closure {
        kind: ClosureKind::Function,
        params,
        body,
        captures,
        lent,
        clone,
        ..
    } = &unwrap_scope(expression).kind
    else {
        return None;
    };
    if params.len() != arity
        || !captures.is_empty()
        || !lent.is_empty()
        || clone.is_some()
        || params.iter().any(|param| param.pattern.is_some())
        || has_own_return(body)
    {
        return None;
    }
    Some((params.as_slice(), body.as_ref()))
}

fn direct_array_operand(expression: &Expression) -> Option<(&Expression, Type)> {
    let expr = unwrap_scope(expression);
    match &expr.ty {
        Type::Reference {
            mutable: false,
            pointee,
        } => match pointee.as_ref() {
            Type::Std(StdType::Vec, args) => {
                let elem = args.first()?;
                is_plain_scalar(elem).then(|| (expr, elem.clone()))
            }
            Type::Array { element, .. } => {
                is_plain_scalar(element).then(|| (expr, element.as_ref().clone()))
            }
            _ => None,
        },
        _ => None,
    }
}

fn unwrap_vec_or_array_slice(expression: &Expression) -> Option<(&Expression, Type)> {
    let expr = unwrap_scope(expression);
    if let Some(found) = direct_array_operand(expr) {
        return Some(found);
    }
    match &expr.kind {
        ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand,
        } => unwrap_vec_or_array_slice(operand),
        ExpressionKind::Call { call, arguments }
            if matches!(call.item, CallItem::Std(StdItem::Vec(VecFunction::AsSlice)))
                && arguments.len() == 1 =>
        {
            unwrap_vec_or_array_slice(arguments.first()?)
        }
        _ => None,
    }
}

pub(super) fn recognize_chain(
    expression: &Expression,
    holding: IntegerHolding,
) -> Option<Chain<'_>> {
    let expr = unwrap_scope(expression);
    match &expr.kind {
        ExpressionKind::Range { start, end } => {
            let Type::Int(int) = start.ty else {
                return None;
            };
            if end.ty != Type::Int(int) {
                return None;
            }
            let step = direct_step(int, holding)?;
            Some(Chain {
                source: ChainSource::Range {
                    start,
                    end,
                    inclusive: false,
                    int,
                    step,
                },
                steps: Vec::new(),
                item_ty: Type::Int(int),
            })
        }
        ExpressionKind::Call { call, arguments } => {
            if call.caller.is_some() {
                return None;
            }
            match call.item {
                CallItem::Std(StdItem::Range(RangeFunction::Inclusive)) if arguments.len() == 2 => {
                    let (start, end) = (arguments.first()?, arguments.get(1)?);
                    let Type::Int(int) = start.ty else {
                        return None;
                    };
                    if end.ty != Type::Int(int) {
                        return None;
                    }
                    let step = direct_step(int, holding)?;
                    Some(Chain {
                        source: ChainSource::Range {
                            start,
                            end,
                            inclusive: true,
                            int,
                            step,
                        },
                        steps: Vec::new(),
                        item_ty: Type::Int(int),
                    })
                }
                CallItem::Std(StdItem::Iter(IterFunction::IntoIter))
                | CallItem::Std(StdItem::Vec(VecFunction::IntoIter))
                    if arguments.len() == 1 =>
                {
                    let inner = arguments.first()?;
                    if let Some((array, elem)) = direct_array_operand(inner) {
                        return Some(Chain {
                            source: ChainSource::Array { array },
                            steps: Vec::new(),
                            item_ty: Type::Reference {
                                mutable: false,
                                pointee: elem.into(),
                            },
                        });
                    }
                    recognize_chain(inner, holding)
                }
                CallItem::Std(StdItem::Vec(VecFunction::Iter)) if arguments.len() == 1 => {
                    let (array, elem) = unwrap_vec_or_array_slice(arguments.first()?)?;
                    Some(Chain {
                        source: ChainSource::Array { array },
                        steps: Vec::new(),
                        item_ty: Type::Reference {
                            mutable: false,
                            pointee: elem.into(),
                        },
                    })
                }
                CallItem::Std(StdItem::Iter(IterFunction::Copied)) if arguments.len() == 1 => {
                    let mut chain = recognize_chain(arguments.first()?, holding)?;
                    let Type::Reference {
                        mutable: false,
                        pointee,
                    } = &chain.item_ty
                    else {
                        return None;
                    };
                    if !is_plain_scalar(pointee) {
                        return None;
                    }
                    chain.item_ty = pointee.as_ref().clone();
                    chain.steps.push(ChainStep::Copied);
                    Some(chain)
                }
                CallItem::Std(StdItem::Iter(IterFunction::Filter)) if arguments.len() == 2 => {
                    let mut chain = recognize_chain(arguments.first()?, holding)?;
                    if !is_shared_scalar(&chain.item_ty) {
                        return None;
                    }
                    let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                    let param = params.first()?;
                    if !is_shared_scalar(&param.ty) {
                        return None;
                    }
                    chain.steps.push(ChainStep::Filter { param, body });
                    Some(chain)
                }
                CallItem::Std(StdItem::Iter(IterFunction::Map)) if arguments.len() == 2 => {
                    let mut chain = recognize_chain(arguments.first()?, holding)?;
                    let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                    let param = params.first()?;
                    if !is_shared_scalar(&param.ty) || !is_shared_scalar(&body.ty) {
                        return None;
                    }
                    chain.item_ty = body.ty.clone();
                    chain.steps.push(ChainStep::Map { param, body });
                    Some(chain)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn count_is_usize_safe(source: &ChainSource<'_>) -> bool {
    match source {
        ChainSource::Array { .. } => true,
        ChainSource::Range { int, .. } => matches!(
            int,
            IntType::I8 | IntType::I16 | IntType::I32 | IntType::U8 | IntType::U16 | IntType::U32
        ),
    }
}
