//! Const generic arguments.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::ConstArgument;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::generics::GenericArgument;

use crate::resolve::Resolver;
use crate::resolve::body::BodyResolver;
use crate::resolve::expr::helpers::binary_op;
use crate::resolve::literals::scalar_literal;

impl<'tcx> Resolver<'tcx> {
    /// The const arguments `def_id` declares itself, of `arguments`: what a method called
    /// through a record is handed, the record holding those of its trait.
    pub(in crate::resolve) fn own_const_arguments(
        &self,
        def_id: DefId,
        arguments: ty::GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<ConstArgument> {
        let parents = self.tcx.generics_of(def_id).parent_count;
        self.const_arguments(
            self.tcx.mk_args_from_iter(arguments.iter().skip(parents)),
            span,
        )
    }

    pub(in crate::resolve) fn const_arguments(
        &self,
        arguments: ty::GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<ConstArgument> {
        arguments
            .iter()
            .filter_map(|argument| argument.as_const())
            .filter_map(|constant| self.const_argument(constant, span))
            .collect()
    }

    /// `arguments`, a trait's after `Self` or an associated type's, each type and constant in
    /// order: lifetimes are rustc's to check.
    pub(in crate::resolve) fn generic_arguments(
        &self,
        arguments: impl Iterator<Item = ty::GenericArg<'tcx>>,
        span: Span,
    ) -> Vec<GenericArgument> {
        arguments
            .filter_map(|argument| match argument.kind() {
                ty::GenericArgKind::Type(ty) => {
                    Some(GenericArgument::Type(self.resolve_type(ty, span)))
                }
                ty::GenericArgKind::Const(constant) => self
                    .const_argument(constant, span)
                    .map(GenericArgument::Const),
                ty::GenericArgKind::Lifetime(_) => None,
            })
            .collect()
    }

    fn const_argument(&self, constant: ty::Const<'tcx>, span: Span) -> Option<ConstArgument> {
        match constant.kind() {
            ty::ConstKind::Param(parameter) => self
                .param_id(parameter.index, parameter.name, span)
                .map(ConstArgument::Parameter),
            _ => constant
                .try_to_value()
                .and_then(|value| self.const_value(value, span))
                .or_else(|| self.const_expression(constant, span))
                .map(|built| match built {
                    Expression {
                        kind: ExpressionKind::Literal(value),
                        ty,
                        ..
                    } => ConstArgument::Value { value, ty },
                    built => ConstArgument::Built {
                        expression: Box::new(built),
                        key: constant.to_string(),
                    },
                })
                .or_else(|| {
                    self.error(
                        span,
                        format!(
                            "rydshift: the const argument `{constant}` is not a scalar, nor a struct, an enum, a tuple or an array of the crate's made of them"
                        ),
                    );
                    None
                }),
        }
    }

    /// An abstract const argument as the operation over its const parameters rustc retained.
    pub(in crate::resolve) fn const_expression(
        &self,
        constant: ty::Const<'tcx>,
        span: Span,
    ) -> Option<Expression> {
        if let ty::ConstKind::Alias(_, alias) = constant.kind() {
            let ty::AliasConstKind::Anon { def_id } = alias.kind else {
                return None;
            };
            let local = def_id.as_local()?;
            let (thir, root) = self.tcx.thir_body(local).ok()?;
            let thir = thir.borrow();
            // The constant is computed in the function it is written in, which is handed what it
            // reads of layouts and bounds: it has no generics of its own. One a type names is
            // its own body. rustc checks an anonymous constant apart, as a body of its own, so
            // the function is the item it is nested in, through any closure or constant.
            let mut enclosing = self.tcx.typeck_root_def_id(def_id);
            while matches!(self.tcx.def_kind(enclosing), DefKind::AnonConst) {
                enclosing = self.tcx.typeck_root_def_id(self.tcx.parent(enclosing));
            }
            let item = if self.tcx.def_kind(enclosing).is_fn_like() {
                enclosing
            } else {
                def_id
            };
            let _owner = self.enter(item);
            let mut body = BodyResolver::new(self, &thir, item);
            let value = body.expr(root);
            let key = constant.to_string();
            let known = self
                .computed
                .borrow()
                .iter()
                .any(|computed| computed.key == key);
            if !known && let Some(symbol) = self.symbol_of(item) {
                self.computed.borrow_mut().push(rydshift_ir::ComputedConst {
                    key,
                    item: symbol,
                    body: body.finish(&[], value.clone()),
                });
            }
            return Some(value);
        }
        let ty::ConstKind::Expr(expression) = constant.kind() else {
            return match constant.kind() {
                ty::ConstKind::Param(parameter) => Some(Expression {
                    kind: ExpressionKind::Literal(Literal::ConstParameter(self.param_id(
                        parameter.index,
                        parameter.name,
                        span,
                    )?)),
                    ty: self.const_parameter_type(parameter, span)?,
                    span: self.span(span),
                }),
                _ => constant
                    .try_to_value()
                    .and_then(|value| self.const_value(value, span)),
            };
        };
        let ty::Expr { kind, .. } = expression;
        let operands: Vec<Expression> = expression
            .args()
            .iter()
            .filter_map(|argument| argument.as_const())
            .map(|operand| self.const_expression(operand, span))
            .collect::<Option<_>>()?;
        let result_ty = expression
            .args()
            .iter()
            .filter_map(|argument| argument.as_type())
            .next_back()
            .map(|ty| self.resolve_type(ty, span))
            .or_else(|| operands.first().map(|operand| operand.ty.clone()))?;
        let kind = match (kind, operands.as_slice()) {
            (ty::ExprKind::Binop(operator), [lhs, rhs]) => ExpressionKind::Binary {
                op: binary_op(operator)?,
                lhs: Box::new(lhs.clone()),
                rhs: Box::new(rhs.clone()),
                proof: None,
                caller: None,
            },
            (ty::ExprKind::UnOp(operator), [operand]) => ExpressionKind::Unary {
                op: match operator {
                    rustc_middle::mir::UnOp::Not => rydshift_ir::operator::UnaryOp::Not,
                    rustc_middle::mir::UnOp::Neg => rydshift_ir::operator::UnaryOp::Neg,
                    rustc_middle::mir::UnOp::PtrMetadata => return None,
                },
                operand: Box::new(operand.clone()),
                caller: None,
            },
            (ty::ExprKind::Cast(_), [operand]) => ExpressionKind::Cast(Box::new(operand.clone())),
            (ty::ExprKind::FunctionCall, _) => return None,
            (ty::ExprKind::Binop(_) | ty::ExprKind::UnOp(_) | ty::ExprKind::Cast(_), _) => {
                return None;
            }
        };
        Some(Expression {
            kind,
            ty: result_ty,
            span: self.span(span),
        })
    }

    fn const_parameter_type(
        &self,
        parameter: ty::ParamConst,
        span: Span,
    ) -> Option<rydshift_ir::types::Type> {
        let (_, definition) = self.param_def(parameter.index, parameter.name)?;
        let ty = self
            .tcx
            .type_of(definition.def_id)
            .instantiate_identity()
            .skip_normalization();
        Some(self.resolve_type(ty, span))
    }

    /// A const value as the expression that makes it: a scalar or a string as its literal, a
    /// reference as the borrow of what it points to (a slice's elements as an array it is unsized
    /// from), and a struct or an enum of the crate with no destructor, a tuple or an array as the
    /// expression that builds it of its parts.
    pub(in crate::resolve) fn const_value(
        &self,
        value: ty::Value<'tcx>,
        span: Span,
    ) -> Option<Expression> {
        let made = |kind, ty| Expression {
            kind,
            ty: self.resolve_type(ty, span),
            span: self.span(span),
        };
        let kind = match value.ty.kind() {
            TyKind::Ref(_, pointee, _) if pointee.is_str() => {
                let bytes = value.try_to_raw_bytes(self.tcx)?;
                ExpressionKind::Literal(Literal::Str(String::from_utf8(bytes.to_vec()).ok()?))
            }
            TyKind::Ref(_, pointee, _) => {
                if let TyKind::Slice(element) = pointee.kind() {
                    let length = u64::try_from(value.try_to_branch()?.len()).ok()?;
                    let array = Ty::new_array(self.tcx, *element, length);
                    let elements = self.const_value(
                        ty::Value {
                            ty: array,
                            valtree: value.valtree,
                        },
                        span,
                    )?;
                    let borrowed = made(
                        ExpressionKind::Borrow {
                            mutable: false,
                            place: Box::new(elements),
                        },
                        Ty::new_imm_ref(self.tcx, self.tcx.lifetimes.re_erased, array),
                    );
                    ExpressionKind::Coerce {
                        kind: CoercionKind::Unsize,
                        operand: Box::new(borrowed),
                    }
                } else {
                    ExpressionKind::Borrow {
                        mutable: false,
                        place: Box::new(self.const_value(
                            ty::Value {
                                ty: *pointee,
                                valtree: value.valtree,
                            },
                            span,
                        )?),
                    }
                }
            }
            _ if let Some(leaf) = value.try_to_leaf() => {
                ExpressionKind::Literal(scalar_literal(leaf, value.ty)?)
            }
            TyKind::Adt(adt, arguments)
                if (self.is_user(adt.did())
                    || rydshift_ir::std_item::StdType::parse(
                        &crate::resolve::paths::std_path(self.tcx, adt.did()),
                    ) == Some(rydshift_ir::std_item::StdType::Assume))
                    && !adt.has_dtor(self.tcx) =>
            {
                let destructured = value.destructure_adt_const();
                let fields: Vec<Expression> = destructured
                    .fields
                    .iter()
                    .map(|constant| self.const_value(constant.try_to_value()?, span))
                    .collect::<Option<Vec<_>>>()?;
                if self.is_user(adt.did()) {
                    ExpressionKind::Adt {
                        symbol: self.symbol_of(adt.did())?,
                        variant: destructured.variant.as_usize(),
                        destructor: None,
                        fields: fields.into_iter().enumerate().collect(),
                        base: None,
                        copied_base_fields: Vec::new(),
                        bound_parts: Vec::new(),
                        // A constant's value is of types that name no parameter.
                        proofs: self.bound_proofs_in(
                            ty::TypingEnv::fully_monomorphized(),
                            adt.did(),
                            adt.did(),
                            arguments,
                            span,
                        ),
                    }
                } else {
                    ExpressionKind::Tuple(fields)
                }
            }
            TyKind::Tuple(_) | TyKind::Array(..) => {
                let parts = value
                    .try_to_branch()?
                    .iter()
                    .map(|constant| self.const_value(constant.try_to_value()?, span))
                    .collect::<Option<_>>()?;
                if matches!(value.ty.kind(), TyKind::Tuple(_)) {
                    ExpressionKind::Tuple(parts)
                } else {
                    ExpressionKind::Array(parts)
                }
            }
            _ => return None,
        };
        Some(made(kind, value.ty))
    }
}
