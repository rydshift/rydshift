//! Enum discriminant queries.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::adt::{AdtKind, Variant};
use rydshift_ir::expression::{Expression, Literal};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::super::TsCodegen;
use crate::runtime::javascript::AdtField;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn discriminant_value(
        &self,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Some(argument), Some(value)) = (arguments.first(), values.next()) else {
            return self.rejected(span, "rydshift: discriminant query without a value");
        };
        self.discriminant(value, &argument.ty, span)
            .map_or_else(|| self.js.undefined(), |(discriminant, _)| discriminant)
    }

    /// The type of the discriminants of `ty`, an enum of the crate or a reference to one.
    pub(crate) fn discriminant_type(&self, ty: &Type) -> Option<IntType> {
        let Type::Adt(symbol, _, _) = ty.peel_references() else {
            return None;
        };
        let fields = self.built_fields(self.index.adt(*symbol)?)?;
        (fields.kind == AdtKind::Enum).then_some(fields.discriminant)
    }

    /// The discriminant of `value`, a value of the enum `ty` or of the enum a reference `ty` refers
    /// to, and the type it is of.
    pub(crate) fn discriminant(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        span: SpanId,
    ) -> Option<(JsExpression<'a>, IntType)> {
        let js = &self.js;
        let Type::Adt(symbol, _, _) = ty.peel_references() else {
            self.error(span, "rydshift: discriminant query on a non-enum");
            return None;
        };
        let Some(adt) = self
            .index
            .adt(*symbol)
            .and_then(|adt| self.built_fields(adt))
        else {
            self.error(span, "rydshift: discriminant query on an unknown enum");
            return None;
        };
        let discriminant_type = Type::Int(adt.discriminant);
        // `value` is the enum itself: an argument is compiled as the value a reference refers to.
        let name = self.spill("enum", value, ty.peel_references());
        let fieldless = adt.is_fieldless_enum();
        let mut variants = adt.variants.iter().rev();
        // The last variant is what is left when no other matched.
        let Some(last) = variants.next() else {
            self.error(
                span,
                "rydshift: discriminant query on an enum with no variants",
            );
            return None;
        };
        let literal = |variant: &Variant| {
            self.literal(
                &Literal::Int {
                    magnitude: variant.discriminant.magnitude,
                    negative: variant.discriminant.negative,
                },
                &discriminant_type,
                span,
            )
        };
        let mut result = literal(last);
        for variant in variants {
            let tag = if fieldless {
                js.ident(&name)
            } else {
                js.member(js.ident(&name), AdtField::Tag.as_str())
            };
            let condition = js.binary(
                tag,
                BinaryOperator::StrictEquality,
                js.string(&variant.name),
            );
            result = js.conditional(condition, literal(variant), result);
        }
        Some((result, adt.discriminant))
    }
}
