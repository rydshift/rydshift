//! Tuples, arrays, algebraic data types and their fields.

use rustc_middle::thir::{AdtExprBase, ExprId, ExprKind};
use rustc_middle::ty::{ConstKind, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::body::Block;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal, RepeatedValue, StdField};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::types::{ArrayLength, ComputedLength};

use super::super::body::BodyResolver;
use super::super::calls::unmade::unreached;
use super::super::constructors::Constructed;
use super::super::paths::{is_transparent_wrapper, std_path};
use super::super::types::computed::const_key;
use super::helpers::{UpdateBase, adt_base};
use super::std_aggregate::Ordered;

/// The standard structs a back end holds as something else, each with the call that makes one:
/// a range open at an end, or a wrapper held as what it wraps.
const MADE_BY_CALL: [(StdType, StdItem); 7] = [
    (StdType::RangeFrom, StdItem::Range(RangeFunction::From)),
    (StdType::RangeTo, StdItem::Range(RangeFunction::To)),
    (
        StdType::RangeToInclusive,
        StdItem::Range(RangeFunction::ToInclusive),
    ),
    (
        StdType::Reverse,
        StdItem::Collection(CollectionFunction::ReverseNew),
    ),
    (
        StdType::Wrapping,
        StdItem::Collection(CollectionFunction::WrappingNew),
    ),
    (
        StdType::Saturating,
        StdItem::Collection(CollectionFunction::SaturatingNew),
    ),
    (
        StdType::AssertUnwindSafe,
        StdItem::Collection(CollectionFunction::AssertUnwindSafeNew),
    ),
];

/// The call that makes `std_type`, where a back end holds it as something else.
pub(in crate::resolve) fn made_by_call(std_type: StdType) -> Option<StdItem> {
    MADE_BY_CALL
        .iter()
        .find(|(made, _)| *made == std_type)
        .map(|(_, item)| *item)
}

/// Why a field of a value cannot be read.
pub(in crate::resolve) enum FieldFailure {
    /// What is not supported, to report.
    Unsupported(&'static str),
    /// Already reported.
    Reported,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Field `field` of variant `variant` of `base`, a value of type `base_ty`.
    pub(in crate::resolve) fn field_access(
        &self,
        base_ty: Ty<'tcx>,
        base: Expression,
        variant: usize,
        field: usize,
        span: Span,
    ) -> Result<ExpressionKind, FieldFailure> {
        let adt = match base_ty.kind() {
            TyKind::Tuple(_) => {
                return Ok(ExpressionKind::TupleField {
                    base: Box::new(base),
                    index: field,
                });
            }
            TyKind::Adt(adt, _) => adt,
            _ => return Err(FieldFailure::Unsupported("this field access")),
        };
        let std_type = StdType::parse(&std_path(self.resolver.tcx, adt.did()));
        if std_type == Some(StdType::Assume) {
            return Ok(ExpressionKind::TupleField {
                base: Box::new(base),
                index: field,
            });
        }
        let std_field =
            if field == 0 && matches!(std_type, Some(StdType::Range | StdType::RangeFrom)) {
                Some(StdField::RangeStart)
            } else if (field == 1 && std_type == Some(StdType::Range))
                || (field == 0
                    && matches!(std_type, Some(StdType::RangeTo | StdType::RangeToInclusive)))
            {
                Some(StdField::RangeEnd)
            } else if field == 0 && std_type == Some(StdType::Reverse) {
                Some(StdField::ReverseValue)
            } else if field == 0 && std_type == Some(StdType::Wrapping) {
                Some(StdField::WrappingValue)
            } else if field == 0 && std_type == Some(StdType::Saturating) {
                Some(StdField::SaturatingValue)
            } else if field == 0 && std_type == Some(StdType::AssertUnwindSafe) {
                Some(StdField::AssertUnwindSafeValue)
            } else if field == 0 && std_type == Some(StdType::SendError) {
                Some(StdField::SendErrorValue)
            } else if std_type == Some(StdType::Process(ProcessType::Output)) {
                StdField::of_output(field)
            } else {
                None
            };
        if let Some(std_field) = std_field {
            return Ok(ExpressionKind::StdField {
                base: Box::new(base),
                field: std_field,
            });
        }
        if self.resolver.is_host_type(adt.did()) {
            // The platform's values have no fields of Rust's. A type that stands for one that has
            // no value natively is never read, as a `match` of it with no arms says.
            return if base_ty.is_privately_uninhabited(self.resolver.tcx, self.typing_env) {
                Ok(ExpressionKind::Match {
                    scrutinee: Box::new(base),
                    arms: Vec::new(),
                })
            } else {
                Err(FieldFailure::Unsupported(
                    "a field of a type of the platform's",
                ))
            };
        }
        if self.resolver.reject_linked_fields(adt.did(), span) {
            return Err(FieldFailure::Reported);
        }
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            // A type no symbol stands for is refused where its type is resolved, which reports
            // it; one of the standard library's resolves, and its field is what is refused.
            return Err(
                if let rydshift_ir::types::Type::Std(..) = self.ty(base_ty, span) {
                    FieldFailure::Unsupported("a field of this type of the standard library")
                } else {
                    FieldFailure::Reported
                },
            );
        };
        Ok(ExpressionKind::Field {
            base: Box::new(base),
            symbol,
            variant,
            field,
        })
    }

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
                    ConstKind::Param(param) => self
                        .resolver
                        .param_id(param.index, param.name, span)
                        .map(ArrayLength::Parameter),
                    _ => count
                        .try_to_target_usize(self.resolver.tcx)
                        .map(ArrayLength::Constant)
                        .or_else(|| {
                            // A count generic code computes, under `generic_const_exprs`.
                            self.resolver
                                .const_expression(*count, span)
                                .map(|expression| {
                                    ArrayLength::Computed(ComputedLength {
                                        key: const_key(*count, &expression),
                                        expression: Box::new(expression),
                                    })
                                })
                        }),
                };
                match length {
                    Some(length) => {
                        let element = self.thir[*value].ty;
                        let bound_parts = self.copy_bound_parts(element, span);
                        let each = if self.is_constant(*value) {
                            RepeatedValue::Evaluated
                        } else {
                            RepeatedValue::Copied
                        };
                        ExpressionKind::Repeat {
                            value: Box::new(self.expr(*value)),
                            length,
                            bound_parts,
                            each,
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
                // A value of a type that keeps its values in the island is built there.
                if matches!(adt.base, AdtExprBase::None)
                    && let Some(constructor) = self.resolver.exported_constructor(&Constructed {
                        adt: adt.adt_def.did(),
                        variant: adt.variant_index,
                        order: adt.fields.iter().map(|field| field.name).collect(),
                    })
                {
                    return Expression {
                        kind: ExpressionKind::Call {
                            call: Call {
                                item: CallItem::Function(constructor),
                                type_arguments: Vec::new(),
                                selected_self_ty: None,
                                const_arguments: Vec::new(),
                                proofs: Vec::new(),
                                layouts: None,
                                caller: None,
                                site: None,
                                provided: None,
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
                    destructor: self.destructor(adt.adt_def.did(), adt.args, span),
                    fields: adt
                        .fields
                        .iter()
                        .map(|field| (field.name.as_usize(), self.expr(field.expr)))
                        .collect(),
                    base,
                    copied_base_fields,
                    bound_parts,
                    proofs: self.call_proofs(adt.adt_def.did(), adt.args, span),
                }
            }
            ExprKind::Adt(adt)
                if is_transparent_wrapper(self.resolver.tcx, adt.adt_def.did())
                    && let [wrapped] = &*adt.fields =>
            {
                return self.expr(wrapped.expr);
            }
            ExprKind::Adt(adt) => {
                let std_type = StdType::parse(&std_path(self.resolver.tcx, adt.adt_def.did()));
                if let Some(first) = adt
                    .fields
                    .iter()
                    .position(|field| self.is_unmade(thir[field.expr].ty))
                {
                    // A field of which no value exists: never built.
                    let values = adt
                        .fields
                        .iter()
                        .map(|field| self.expr(field.expr))
                        .collect();
                    let ty = self.ty(expr.ty, span);
                    if let Some(unreached) = unreached(values, first, ty, self.resolver.span(span))
                    {
                        return unreached;
                    }
                }
                let variant = adt.adt_def.variant(adt.variant_index).name.as_str();
                let made = std_type.and_then(made_by_call);
                let constructor = std_type.and_then(|ty| StdConstructor::parse(ty, variant));
                if std_type != Some(StdType::Range) && made.is_none() && constructor.is_none() {
                    let named = self
                        .resolver
                        .tcx
                        .def_path_str(adt.adt_def.variant(adt.variant_index).def_id);
                    return self.unresolved(id, &format!("the constructor `{named}`"));
                }
                let Ordered { statements, fields } = match self.declared_order(adt, expr.ty, span) {
                    Ok(ordered) => ordered,
                    Err(FieldFailure::Unsupported(what)) => return self.unresolved(id, what),
                    Err(FieldFailure::Reported) => return self.unresolved_expression(id),
                };
                let built = match (std_type, made, constructor) {
                    (Some(StdType::Range), _, _) => {
                        let mut fields = fields.into_iter();
                        let (Some(start), Some(end)) = (fields.next(), fields.next()) else {
                            return self.unresolved(id, "a malformed range");
                        };
                        ExpressionKind::Range {
                            start: Box::new(start),
                            end: Box::new(end),
                        }
                    }
                    (_, Some(item), _) => ExpressionKind::Call {
                        call: Call::std(item),
                        arguments: fields,
                    },
                    (_, None, Some(constructor)) => ExpressionKind::StdAdt {
                        constructor,
                        fields,
                    },
                    (_, None, None) => return self.unresolved(id, "a standard struct literal"),
                };
                if statements.is_empty() {
                    built
                } else {
                    ExpressionKind::Block(Block {
                        statements,
                        tail: Some(Box::new(Expression {
                            kind: built,
                            ty: self.ty(expr.ty, span),
                            span: self.resolver.span(span),
                        })),
                    })
                }
            }
            ExprKind::Field {
                lhs,
                variant_index,
                name,
            } => {
                let base = self.place_operand(*lhs);
                match self.field_access(
                    thir[*lhs].ty,
                    base,
                    variant_index.as_usize(),
                    name.as_usize(),
                    span,
                ) {
                    Ok(kind) => kind,
                    Err(FieldFailure::Unsupported(what)) => return self.unresolved(id, what),
                    Err(FieldFailure::Reported) => return self.unresolved_expression(id),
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

impl BodyResolver<'_, '_> {
    /// Whether `id`, under the scopes around it, is a constant: a named one or an inline block.
    fn is_constant(&self, id: ExprId) -> bool {
        match &self.thir[id].kind {
            ExprKind::Scope { value, .. } => self.is_constant(*value),
            ExprKind::NamedConst { .. } | ExprKind::ConstBlock { .. } => true,
            _ => false,
        }
    }
}
