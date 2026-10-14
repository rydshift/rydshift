//! Tuples, arrays, algebraic data types and their fields.

use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{ConstKind, TyKind};

use super::super::body::BodyResolver;
use super::super::paths::{is_cow, is_transparent_wrapper, std_path};
use super::helpers::{UpdateBase, adt_base};
use crate::ir::call::{Call, CallItem};
use crate::ir::constructor::StdConstructor;
use crate::ir::expression::{Expression, ExpressionKind, Literal, StdField};
use crate::ir::generics::GenericParamId;
use crate::ir::std_item::collection::CollectionFunction;
use crate::ir::std_item::range::RangeFunction;
use crate::ir::std_item::{StdItem, StdType};
use crate::ir::types::ArrayLength;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(super) fn aggregate_expression(&mut self, id: ExprId, copied_place: bool) -> Expression {
        let thir = self.thir;
        let expr = &thir[id];
        let span = expr.span;
        let kind = match &expr.kind {
            ExprKind::Tuple { fields } if fields.is_empty() => {
                ExpressionKind::Literal(Literal::Unit)
            }
            ExprKind::Tuple { fields } => {
                ExpressionKind::Tuple(fields.iter().map(|field| self.expr(*field)).collect())
            }
            ExprKind::Array { fields } => {
                ExpressionKind::Array(fields.iter().map(|field| self.expr(*field)).collect())
            }
            ExprKind::Repeat { value, count } => {
                let length = match count.kind() {
                    ConstKind::Param(param) => Some(ArrayLength::Parameter(GenericParamId {
                        index: param.index,
                        name: param.name.to_string(),
                        is_self: false,
                    })),
                    _ => count
                        .try_to_target_usize(self.resolver.tcx)
                        .map(ArrayLength::Constant),
                };
                match length {
                    Some(length) => {
                        let element = self.thir[*value].ty;
                        let bound_parts = self.copy_bound_parts(element, span);
                        ExpressionKind::Repeat {
                            value: Box::new(self.expr(*value)),
                            length,
                            bound_parts,
                        }
                    }
                    None => return self.unresolved(id, "an array repeat length"),
                }
            }
            ExprKind::Adt(adt) if self.resolver.is_user(adt.adt_def.did()) => {
                if self.resolver.reject_linked_fields(adt.adt_def.did(), span) {
                    return self.unresolved_expression(id);
                }
                let Some(symbol) = self.resolver.symbol_of(adt.adt_def.did()) else {
                    return self.unresolved(id, "an unresolved algebraic data type");
                };
                let UpdateBase {
                    base,
                    copied_fields: copied_base_fields,
                    bound_parts,
                } = match adt_base(self, &adt.base) {
                    Ok(base) => base,
                    Err(()) => {
                        return self.unresolved(id, "a struct literal with default fields");
                    }
                };
                ExpressionKind::Adt {
                    symbol,
                    variant: adt.variant_index.as_usize(),
                    fields: adt
                        .fields
                        .iter()
                        .map(|field| (field.name.as_usize(), self.expr(field.expr)))
                        .collect(),
                    base,
                    copied_base_fields,
                    bound_parts,
                }
            }
            ExprKind::Adt(adt)
                if is_transparent_wrapper(self.resolver.tcx, adt.adt_def.did())
                    && let [wrapped] = &*adt.fields =>
            {
                return self.expr(wrapped.expr);
            }
            // A `Cow` of `str` is its text, borrowed or owned alike.
            ExprKind::Adt(adt)
                if is_cow(self.resolver.tcx, adt.adt_def.did())
                    && let [text] = &*adt.fields =>
            {
                let text = self.expr(text.expr);
                return Expression {
                    ty: self.ty(expr.ty, span),
                    ..text
                };
            }
            ExprKind::Adt(adt) => {
                let std_type = StdType::parse(&std_path(self.resolver.tcx, adt.adt_def.did()));
                if std_type == Some(StdType::Range) {
                    let mut fields = adt.fields.iter();
                    let (Some(start), Some(end)) = (fields.next(), fields.next()) else {
                        return self.unresolved(id, "a malformed range");
                    };
                    ExpressionKind::Range {
                        start: Box::new(self.expr(start.expr)),
                        end: Box::new(self.expr(end.expr)),
                    }
                } else {
                    if matches!(
                        std_type,
                        Some(
                            StdType::RangeFrom
                                | StdType::RangeTo
                                | StdType::RangeToInclusive
                                | StdType::Reverse
                        )
                    ) {
                        let item = if std_type == Some(StdType::RangeFrom) {
                            StdItem::Range(RangeFunction::From)
                        } else if std_type == Some(StdType::RangeTo) {
                            StdItem::Range(RangeFunction::To)
                        } else if std_type == Some(StdType::RangeToInclusive) {
                            StdItem::Range(RangeFunction::ToInclusive)
                        } else {
                            StdItem::Collection(CollectionFunction::ReverseNew)
                        };
                        return Expression {
                            kind: ExpressionKind::Call {
                                call: Call {
                                    item: CallItem::Std(item),
                                    type_arguments: Vec::new(),
                                    const_arguments: Vec::new(),
                                    proofs: Vec::new(),
                                },
                                arguments: adt
                                    .fields
                                    .iter()
                                    .map(|field| self.expr(field.expr))
                                    .collect(),
                            },
                            ty: self.ty(expr.ty, span),
                            span: self.resolver.span(span),
                        };
                    }
                    let variant = adt.adt_def.variant(adt.variant_index).name.as_str();
                    let Some(constructor) =
                        std_type.and_then(|ty| StdConstructor::parse(ty, variant))
                    else {
                        let named = self
                            .resolver
                            .tcx
                            .def_path_str(adt.adt_def.variant(adt.variant_index).def_id);
                        return self.unresolved(id, &format!("the constructor `{named}`"));
                    };
                    ExpressionKind::StdAdt {
                        constructor,
                        fields: adt
                            .fields
                            .iter()
                            .map(|field| self.expr(field.expr))
                            .collect(),
                    }
                }
            }
            ExprKind::Field { lhs, name, .. }
                if matches!(thir[*lhs].ty.kind(), TyKind::Tuple(_)) =>
            {
                ExpressionKind::TupleField {
                    base: Box::new(self.place_operand(*lhs)),
                    index: name.as_usize(),
                }
            }
            ExprKind::Field {
                lhs,
                variant_index,
                name,
            } => {
                let TyKind::Adt(adt, _) = thir[*lhs].ty.kind() else {
                    return self.unresolved(id, "this field access");
                };
                let std_type = StdType::parse(&std_path(self.resolver.tcx, adt.did()));
                let index = name.as_usize();
                let std_field = if index == 0
                    && matches!(std_type, Some(StdType::Range | StdType::RangeFrom))
                {
                    Some(StdField::RangeStart)
                } else if (index == 1 && std_type == Some(StdType::Range))
                    || (index == 0
                        && matches!(std_type, Some(StdType::RangeTo | StdType::RangeToInclusive)))
                {
                    Some(StdField::RangeEnd)
                } else if index == 0 && std_type == Some(StdType::Reverse) {
                    Some(StdField::ReverseValue)
                } else {
                    None
                };
                if let Some(field) = std_field {
                    ExpressionKind::StdField {
                        base: Box::new(self.place_operand(*lhs)),
                        field,
                    }
                } else {
                    if self.resolver.reject_linked_fields(adt.did(), span) {
                        return self.unresolved_expression(id);
                    }
                    let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
                        return self.unresolved(id, "a field of an unresolved type");
                    };
                    ExpressionKind::Field {
                        base: Box::new(self.place_operand(*lhs)),
                        symbol,
                        variant: variant_index.as_usize(),
                        field: name.as_usize(),
                    }
                }
            }
            _ => return self.unresolved(id, "this expression"),
        };
        let expression = Expression {
            kind,
            ty: self.ty(expr.ty, span),
            span: self.resolver.span(span),
        };
        if copied_place {
            Expression {
                ty: expression.ty.clone(),
                span: expression.span,
                kind: ExpressionKind::Copy {
                    operand: Box::new(expression),
                    bound_parts: self.copy_bound_parts(expr.ty, span),
                },
            }
        } else {
            expression
        }
    }
}
