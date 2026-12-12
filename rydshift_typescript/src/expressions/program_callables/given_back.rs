//! What generic code that takes a value of the program's as a function gives back of it: each
//! function it was handed for one, inside what holds it, that value again.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::ClosureMethod;
use super::super::super::runtime::option_result::OptionResultMethod;
use super::fields::Direction;
use super::{Called, Turning, held_by, shared, transparent};
use crate::index_number;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, which a call gives back as the callee declares `declared`, of the caller's type
    /// `actual`: each function generic code was handed for a value of the program's that
    /// implements a function trait, that value again; or each mutable reference generic code made,
    /// what code that names its type holds.
    pub(crate) fn program_values_in(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        actual: &Type,
        turning: Turning<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !self.holds_turned(declared, actual, turning) {
            return value;
        }
        let (declared, turning) = Self::opened_for(declared, actual, turning);
        let (direct, value) = match turning {
            Turning::Callables(Called {
                generics: (parent, own),
                ..
            }) => (
                self.callable_parameter_type(declared, parent, own)
                    .is_some()
                    || matches!(declared, Type::Reference { pointee, .. }
                        if self.callable_parameter_type(pointee, parent, own).is_some()),
                value,
            ),
            Turning::References(origin) => {
                match self.turned_reference_holder(value, declared, actual, origin, span) {
                    Ok(turned) => return turned,
                    Err(value) => (false, value),
                }
            }
        };
        if direct {
            let held = self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::HeldBy.as_str()),
                [value],
            );
            return JsExpression::new_ts_as_expression(
                SPAN,
                held,
                self.compile_type(actual),
                &self.js,
            );
        }
        let mapping = |held: &Type, made: &Type| {
            self.direction_mapping(held, made, turning, Direction::GivenBack, span)
        };
        if let Some((held, made)) = transparent(declared, actual) {
            return self.program_values_in(value, held, made, turning, span);
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Option) {
            return self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                [value, mapping(held, made)],
            );
        }
        // A borrow of what holds one is a borrow of what the caller lent, which is turned back
        // as the call ends.
        if let (Type::Reference { .. }, Type::Reference { .. }) = (declared, actual) {
            return value;
        }
        // A struct or an enum has each field that holds one turned back in place.
        if let (Type::Adt(..), Type::Adt(..)) = (declared, actual) {
            let given = self.spill("given", value, actual);
            let converted = self.adt_fields_converted(
                &given,
                (declared, actual),
                turning,
                Direction::GivenBack,
                span,
            );
            for statement in converted {
                self.push(statement);
            }
            return JsExpression::new_ts_as_expression(
                SPAN,
                self.js.ident(&given),
                self.compile_type(actual),
                &self.js,
            );
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Vec).or_else(|| {
            if let (Type::Array { element: held, .. }, Type::Array { element: made, .. }) =
                (declared, actual)
            {
                Some((held.as_ref(), made.as_ref()))
            } else {
                None
            }
        }) {
            return self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::CallablesOf.as_str()),
                [value, mapping(held, made)],
            );
        }
        if let (Type::Tuple(held), Type::Tuple(made)) = (declared, actual)
            && held.len() == made.len()
        {
            let tuple = self.spill("given", value, actual);
            let parts: Vec<_> = held
                .iter()
                .zip(made)
                .enumerate()
                .map(|(position, (held, made))| {
                    let part = self.js.index(
                        self.js.ident(&tuple),
                        self.js.number(index_number(position)),
                    );
                    self.program_values_in(part, held, made, turning, span)
                })
                .collect();
            return JsExpression::new_ts_as_expression(
                SPAN,
                self.js.array(parts),
                self.compile_type(actual),
                &self.js,
            );
        }
        if let Some(container) = shared::in_place(declared, actual) {
            return self.in_place_callables(
                value,
                container,
                actual,
                turning,
                Direction::GivenBack,
                span,
            );
        }
        if let Some(items) = shared::iterated_items(declared, actual) {
            return self.iterated_callables(
                value,
                items,
                actual,
                turning,
                Direction::GivenBack,
                span,
            );
        }
        if let Some(parts) = shared::result_parts(declared, actual) {
            return self.result_callables(value, parts, turning, Direction::GivenBack, span);
        }
        if let Some(parts) = shared::variant_parts(declared, actual) {
            return self.variant_callables(
                value,
                parts,
                actual,
                turning,
                Direction::GivenBack,
                span,
            );
        }
        self.rejected(
            span,
            "rydshift: a value of the program's that implements a function trait, given back by generic code that takes it as a function inside what no conversion of it is written of",
        )
    }
}
