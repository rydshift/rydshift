//! Source and compiler-generated scalar literals.

use rustc_ast::LitKind;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::mir::UnevaluatedConst;
use rustc_middle::ty::{self, FloatTy, GenericArgsRef, ScalarInt, Ty, TyKind, TypingEnv};
use rustc_span::Span;
use rydshift_ir::expression::{Expression, Literal};

use super::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(super) fn literal(
        &self,
        literal: &LitKind,
        negative: bool,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Literal> {
        Some(match literal {
            LitKind::Str(symbol, _) => Literal::Str(symbol.as_str().to_string()),
            LitKind::ByteStr(bytes, _) => Literal::Bytes(bytes.as_byte_str().to_vec()),
            // rustc ends a C string's bytes with their nul already.
            LitKind::CStr(bytes, _) => {
                let mut bytes = bytes.as_byte_str().to_vec();
                if bytes.last() != Some(&0) {
                    bytes.push(0);
                }
                Literal::CStr(bytes)
            }
            LitKind::Char(character) => Literal::Char(*character),
            LitKind::Bool(value) => Literal::Bool(*value),
            LitKind::Byte(byte) => Literal::Int {
                magnitude: u128::from(*byte),
                negative: false,
            },
            LitKind::Int(value, _) => Literal::Int {
                magnitude: value.get(),
                negative,
            },
            LitKind::Float(symbol, _) => {
                let digits: String = symbol
                    .as_str()
                    .chars()
                    .filter(|character| *character != '_')
                    .collect();
                let digits = digits.trim_end_matches("f32").trim_end_matches("f64");
                // An `f32` literal is the nearest `f32`, which is not always the nearest `f64`
                // rounded.
                let parsed = match ty.kind() {
                    TyKind::Float(FloatTy::F32) => digits.parse::<f32>().map(f64::from),
                    _ => digits.parse::<f64>(),
                };
                match parsed {
                    Ok(value) => Literal::Float(if negative { -value } else { value }),
                    Err(_) => {
                        self.resolver
                            .error(span, "rydshift: unparsable float literal");
                        return None;
                    }
                }
            }
            LitKind::Err(_) => return None,
        })
    }

    /// The value of the constant `def_id`, evaluated, when it is a number, a `bool` or a `char`.
    pub(super) fn evaluated_scalar(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Literal> {
        self.resolver
            .tcx
            .const_eval_resolve(
                TypingEnv::fully_monomorphized(),
                UnevaluatedConst::new(def_id, args),
                span,
            )
            .ok()?
            .try_to_scalar_int()
            .and_then(|scalar| scalar_literal(scalar, ty))
    }

    /// The value of the constant `def_id`, evaluated, when it is made of numbers, `bool`s and
    /// `char`s in tuples and arrays, as `char::UNICODE_VERSION` is.
    pub(super) fn evaluated_value(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Expression> {
        if !matches!(ty.kind(), TyKind::Tuple(_) | TyKind::Array(..)) {
            return None;
        }
        let tcx = self.resolver.tcx;
        let kind = match tcx.def_kind(def_id) {
            DefKind::Const => ty::AliasConstKind::Free { def_id },
            DefKind::AssocConst
                if tcx.def_kind(tcx.parent(def_id)) == (DefKind::Impl { of_trait: false }) =>
            {
                ty::AliasConstKind::InherentImpl { def_id }
            }
            DefKind::AssocConst => ty::AliasConstKind::Projection { def_id },
            _ => return None,
        };
        let valtree = tcx
            .const_eval_resolve_for_typeck(
                TypingEnv::fully_monomorphized(),
                ty::AliasConst::new(tcx, kind, args),
                span,
            )
            .ok()?
            .ok()?;
        self.resolver.const_value(ty::Value { ty, valtree }, span)
    }

    /// The text of a standard `&'static str` constant, as the target the crate is compiled for
    /// has it: `std::env::consts::OS` is the analysis's own.
    pub(super) fn evaluated_text(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Literal> {
        let TyKind::Ref(_, pointee, _) = ty.kind() else {
            return None;
        };
        if !pointee.is_str() {
            return None;
        }
        let tcx = self.resolver.tcx;
        let value = tcx
            .const_eval_resolve(
                TypingEnv::fully_monomorphized(),
                UnevaluatedConst::new(def_id, args),
                span,
            )
            .ok()?;
        let bytes = value.try_get_slice_bytes_for_diagnostics(tcx)?;
        String::from_utf8(bytes.to_vec()).ok().map(Literal::Str)
    }
}

/// The literal a scalar of type `ty` is, when `ty` is a number, a `bool` or a `char`.
pub(super) fn scalar_literal(scalar: ScalarInt, ty: Ty<'_>) -> Option<Literal> {
    let bits = scalar.to_bits_unchecked();
    let size = scalar.size().bits();
    Some(match ty.kind() {
        TyKind::Bool => Literal::Bool(bits != 0),
        TyKind::Char => Literal::Char(u32::try_from(bits).ok().and_then(char::from_u32)?),
        TyKind::Int(_) => {
            let shift = 128_u64.saturating_sub(size);
            // The value's bits moved to the top, read as signed and moved back: its sign extended.
            let signed = (bits << shift).cast_signed() >> shift;
            Literal::Int {
                magnitude: signed.unsigned_abs(),
                negative: signed < 0,
            }
        }
        TyKind::Uint(_) => Literal::Int {
            magnitude: bits,
            negative: false,
        },
        TyKind::Float(FloatTy::F32) => {
            Literal::Float(f64::from(f32::from_bits(u32::try_from(bits).ok()?)))
        }
        TyKind::Float(FloatTy::F64) => Literal::Float(f64::from_bits(u64::try_from(bits).ok()?)),
        _ => return None,
    })
}
