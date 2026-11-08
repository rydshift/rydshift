//! Const generic arguments.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::ConstArgument;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::generics::GenericParamId;

use crate::resolve::Resolver;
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
            .filter_map(|constant| match constant.kind() {
                ty::ConstKind::Param(parameter) => Some(ConstArgument::Parameter(GenericParamId {
                    index: parameter.index,
                    name: parameter.name.to_string(),
                    is_self: false,
                })),
                _ => constant
                    .try_to_value()
                    .and_then(|value| self.const_value(value, span))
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
            })
            .collect()
    }

    /// A const value as the expression that makes it: a scalar or a string as its literal, a
    /// reference as the borrow of what it points to (a slice's elements as an array it is unsized
    /// from), and a struct or an enum of the crate with no destructor, a tuple or an array as the
    /// expression that builds it of its parts.
    fn const_value(&self, value: ty::Value<'tcx>, span: Span) -> Option<Expression> {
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
            TyKind::Adt(adt, _)
                if (self.is_user(adt.did())
                    || rydshift_ir::std_item::StdType::parse(&crate::resolve::paths::std_path(
                        self.tcx,
                        adt.did(),
                    )) == Some(rydshift_ir::std_item::StdType::Assume))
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
