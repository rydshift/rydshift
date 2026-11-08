//! Operation argument structs, each field handed as one positional argument.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::host::web::Conversion;
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// Each operand as the platform takes it. Every operand is held first, in Rust order, then
    /// the last operand's argument fields are flattened recursively.
    pub(super) fn handed_values(
        &self,
        compiled: Vec<JsExpression<'a>>,
        handed: &[(&Expression, &Conversion)],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let Some(((_, Conversion::Arguments { adt, fields }), leading)) = handed.split_last()
        else {
            return compiled
                .into_iter()
                .zip(handed)
                .map(|(value, (argument, conversion))| {
                    self.to_platform(value, conversion, &argument.ty, span)
                })
                .collect();
        };
        let held: Vec<String> = compiled
            .into_iter()
            .zip(handed)
            .map(|(value, (argument, _))| self.spill("operand", value, &argument.ty))
            .collect();
        let mut values: Vec<JsExpression<'a>> = held
            .iter()
            .zip(leading)
            .map(|(name, (argument, conversion))| {
                self.to_platform(self.js.ident(name), conversion, &argument.ty, span)
            })
            .collect();
        if let Some(arguments) = held.last() {
            values.extend(self.flatten_arguments(arguments, *adt, fields, span));
        }
        values
    }

    /// The fields of an arguments struct, recursively flattened in their Rust order.
    fn flatten_arguments(
        &self,
        value: &str,
        adt: SymbolId,
        fields: &[Conversion],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let mut values = Vec::new();
        for (index, conversion) in fields.iter().enumerate() {
            let field_ty = self.field_type(adt, index);
            let field = self
                .js
                .member(self.js.ident(value), &self.field_key(adt, 0, index, span));
            match conversion {
                Conversion::Arguments {
                    adt: nested,
                    fields: nested_fields,
                } => {
                    let held = self.spill("arguments", field, &field_ty);
                    values.extend(self.flatten_arguments(&held, *nested, nested_fields, span));
                }
                other => values.push(self.to_platform(field, other, &field_ty, span)),
            }
        }
        values
    }
}
