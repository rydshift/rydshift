//! The kinds a call or a witness is handed for the constants it is generic at.

use rydshift_ir::call::ConstArgument;
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;

use super::computed::Scoped;
use super::{HandedConst, HeldConst};
use crate::SwiftCodegen;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The type that gives each constant of the witness of `implementation`, of `arguments`,
    /// the impl's const arguments first.
    pub(crate) fn witness_const_kinds(
        &self,
        implementation: &Impl,
        arguments: &[ConstArgument],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let params = self.witness_const_params(implementation);
        if params.is_empty() {
            return Some(Vec::new());
        }
        let Some(given) = arguments.get(..params.len()) else {
            self.error(
                span,
                "rydshift: the witness of an impl named without the constants it is generic at",
            );
            return None;
        };
        self.const_argument_kinds(given, span)
    }

    /// The `ConstValue` kind that gives each const argument.
    pub(crate) fn const_argument_kinds(
        &self,
        arguments: &[ConstArgument],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        arguments
            .iter()
            .map(|argument| self.const_argument_kind(argument, span))
            .collect()
    }

    /// The `ConstValue` kind that gives `argument`: the caller's own, a scalar's, one built of
    /// parts, or one computed of the const parameters in scope.
    pub(crate) fn const_argument_kind(
        &self,
        argument: &ConstArgument,
        span: SpanId,
    ) -> Option<SwiftType> {
        match argument {
            ConstArgument::Parameter(id) => {
                let held = self
                    .consts
                    .borrow()
                    .iter()
                    .find(|(param, _)| param == id)
                    .map(|(_, held)| held.clone());
                match held {
                    Some(HeldConst::Kind { kind, .. }) => Some(kind),
                    None => {
                        self.error(span, "rydshift: const argument outside its generic scope");
                        None
                    }
                }
            }
            ConstArgument::Value { value, ty } => self.const_value_type(value, ty, span),
            ConstArgument::Built { expression, key } if expression.is_structural() => {
                let value = self.structural_const_expression(expression, span)?;
                self.const_expression_type(
                    HandedConst::Keyed(key.clone()),
                    Scoped::default(),
                    vec![Statement::Return(Some(value))],
                    &expression.ty,
                    span,
                )
            }
            ConstArgument::Built { expression, key } => {
                self.computed_const_type(expression, key, span)
            }
        }
    }

    /// The metatypes a call hands for its callee's const parameters, each the kind that gives
    /// the constant.
    pub(crate) fn const_argument_values(
        &self,
        arguments: &[ConstArgument],
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        arguments
            .iter()
            .map(|argument| {
                Some(SwiftExpression::Metatype(
                    self.const_argument_kind(argument, span)?,
                ))
            })
            .collect()
    }
}
