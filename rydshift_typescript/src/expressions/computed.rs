//! A constant generic code computes of its const parameters, compiled where it is read.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{ComputedKey, ConstArgument};
use rydshift_ir::expression::GivenConstant;
use rydshift_ir::symbol::SpanId;

use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// The value of the constant `key`, each const parameter of the item it is written in what
    /// `constants` gives it. Its body binds nothing: rustc takes no block that does.
    pub(super) fn computed_constant(
        &self,
        key: &ComputedKey,
        constants: &[GivenConstant],
        span: SpanId,
    ) -> JsExpression<'a> {
        let computed = match self.krate.computed_constant(key) {
            Ok(Some(computed)) => computed,
            Ok(None) => {
                return self.rejected(
                    span,
                    "rydshift: a computed constant of which no module keeps the body",
                );
            }
            Err(message) => return self.rejected(span, &message),
        };
        // Each is named by the code around before any stands for another's parameter.
        let given: Vec<_> = constants
            .iter()
            .map(|given| {
                let name = match &given.argument {
                    ConstArgument::Parameter(parameter) => self.const_parameter(parameter),
                    ConstArgument::Value { .. } | ConstArgument::Built { .. } => {
                        let value = self.const_argument(&given.argument, span);
                        self.spill("constant", value, &given.ty)
                    }
                };
                (given.param.clone(), name)
            })
            .collect();
        let outer_given = self.given_constants.borrow().clone();
        self.given_constants.borrow_mut().extend(given);
        let outer_body = self.body.replace(Some(&computed.body));
        let value = self.within_item(computed.item, || {
            // It is a value of the program's, whatever what reads it is written for.
            self.as_program(|| self.compile_expr(&computed.body.value))
        });
        self.body.set(outer_body);
        self.given_constants.replace(outer_given);
        value
    }
}
