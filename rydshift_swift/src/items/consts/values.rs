//! The enums of a module that give a constant to generic Swift code, declared the first time a
//! constant is named, and the structural constants they give.

use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::computed::Scoped;
use super::scalar_literal;
use crate::SwiftCodegen;
use crate::body::adts::built;
use crate::paths;
use crate::runtime::Runtime;
use crate::swift::{
    Declaration, Expression as SwiftExpression, Function as SwiftFunction, Statement,
    Type as SwiftType,
};
use crate::types::passed::WrittenFor;

/// The enum of a module that gives the `index`th constant the module hands a witness.
fn const_value_enum(index: usize) -> String {
    format!("const_value_{index}")
}

impl SwiftCodegen<'_> {
    /// The enum of the module that gives `value`, of `ty`, declared the first time it is named.
    pub(crate) fn const_value_type(
        &self,
        value: &Literal,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let literal = scalar_literal(value, ty).or_else(|| {
            self.error(
                span,
                "rydshift: a witness's scalar const argument has a type rustc forbids for const parameters",
            );
            None
        })?;
        self.const_expression_type(
            &format!("{value:?}"),
            Scoped::default(),
            vec![Statement::Return(Some(literal))],
            ty,
            span,
        )
    }

    /// The enum that gives a const expression to generic Swift code, whose `value` runs `body`.
    pub(super) fn const_expression_type(
        &self,
        key: &str,
        scope: Scoped,
        body: Vec<Statement>,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Scoped {
            generics,
            requirements,
            arguments,
        } = scope;
        // A constant computed of the parameters in scope is its own wherever those differ.
        let key = arguments.iter().fold(key.to_owned(), |key, argument| {
            format!("{key}|{argument:?}")
        });
        let known = self
            .const_values
            .borrow()
            .iter()
            .position(|(held, held_ty, _)| *held == key && held_ty == ty);
        let index = match known {
            Some(index) => index,
            None => {
                let index = self.const_values.borrow().len();
                let given =
                    self.written_for(WrittenFor::Values, || self.swift_type(ty, Some(span)))?;
                let declaration = Declaration::Witness {
                    name: const_value_enum(index),
                    generics,
                    conforms: vec![Runtime::ConstValue.ty(Vec::new())],
                    requirements,
                    members: vec![
                        Declaration::TypeAlias {
                            name: "Value".to_owned(),
                            ty: given.clone(),
                        },
                        Declaration::Function(SwiftFunction {
                            name: "value".to_owned(),
                            is_static: true,
                            generics: Vec::new(),
                            params: Vec::new(),
                            throws: None,
                            output: given,
                            requirements: Vec::new(),
                            body: Some(body),
                        }),
                    ],
                };
                self.const_values
                    .borrow_mut()
                    .push((key, ty.clone(), declaration));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(const_value_enum(index));
        Some(SwiftType::Named { path, arguments })
    }

    /// A structural const expression, which rustc restricts to literals and products of them.
    pub(super) fn structural_const_expression(
        &self,
        expression: &Expression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let ExpressionKind::Literal(literal) = &expression.kind {
            let Some(value) = scalar_literal(literal, &expression.ty) else {
                self.error(
                    span,
                    "rydshift: structural const contains a non-scalar leaf",
                );
                return None;
            };
            return Some(value);
        }
        if let ExpressionKind::Tuple(parts) = &expression.kind {
            let values: Vec<SwiftExpression> = parts
                .iter()
                .map(|part| self.structural_const_expression(part, span))
                .collect::<Option<Vec<_>>>()?;
            return match values.as_slice() {
                [] => Some(SwiftExpression::Tuple(Vec::new())),
                [_] => Some(Runtime::Tuple1.value().call(values)),
                [_, _, ..] => Some(SwiftExpression::Tuple(values)),
            };
        }
        if let ExpressionKind::Array(parts) = &expression.kind {
            return Some(SwiftExpression::Array(
                parts
                    .iter()
                    .map(|part| self.structural_const_expression(part, span))
                    .collect::<Option<Vec<_>>>()?,
            ));
        }
        if let ExpressionKind::Borrow { place, .. }
        | ExpressionKind::Coerce { operand: place, .. } = &expression.kind
        {
            return self.structural_const_expression(place, span);
        }
        if let ExpressionKind::Adt {
            symbol,
            variant,
            fields,
            ..
        } = &expression.kind
        {
            let declared = self
                .context
                .index
                .adt(*symbol)
                .and_then(|adt| adt.fields())
                .and_then(|fields| {
                    fields
                        .variants
                        .get(*variant)
                        .map(|variant| (fields.kind, variant))
                });
            let Some((kind, declared)) = declared else {
                self.error(
                    span,
                    "rydshift: structural const has an undeclared ADT variant",
                );
                return None;
            };
            let values = fields
                .iter()
                .map(|(index, field)| {
                    Some((*index, self.structural_const_expression(field, span)?))
                })
                .collect::<Option<Vec<_>>>()?;
            return Some(built(
                kind,
                declared,
                self.swift_type(&expression.ty, Some(span))?,
                values,
                None,
            ));
        }
        self.error(
            span,
            "rydshift: structural const contains a non-structural expression",
        );
        None
    }

    /// The enums of the constants this module hands its witnesses.
    pub(crate) fn const_value_declarations(&self) -> Vec<Declaration> {
        self.const_values
            .take()
            .into_iter()
            .map(|(_, _, declaration)| declaration)
            .collect()
    }
}
