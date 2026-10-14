//! Enum discriminant queries.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};

use super::super::super::TsCodegen;
use super::super::super::index_number;
use super::super::super::runtime::javascript::AdtField;
use crate::ir::expression::Expression;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn discriminant_value(
        &self,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(argument), Some(value)) = (arguments.first(), values.next()) else {
            return self.rejected(span, "rydshift: discriminant query without a value");
        };
        let Type::Adt(symbol, _) = argument.ty.peel_references() else {
            return self.rejected(span, "rydshift: discriminant query on a non-enum");
        };
        let Some(adt) = self
            .index
            .adt(*symbol)
            .and_then(|adt| self.built_fields(adt))
        else {
            return self.rejected(span, "rydshift: discriminant query on an unknown enum");
        };
        let name = self.spill("enum", value, &argument.ty);
        let unit = adt.variants.iter().all(|variant| variant.fields.is_empty());
        let mut result = js.number(0.0);
        for (index, variant) in adt.variants.iter().enumerate().rev() {
            let tag = if unit {
                js.ident(&name)
            } else {
                js.member(js.ident(&name), AdtField::Tag.as_str())
            };
            let condition = js.binary(
                tag,
                BinaryOperator::StrictEquality,
                js.string(&variant.name),
            );
            result = js.conditional(condition, js.number(index_number(index)), result);
        }
        result
    }
}
