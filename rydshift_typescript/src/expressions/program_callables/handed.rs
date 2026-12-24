//! What is handed to generic code that takes a value of the program's as a function: the value
//! made that function, or what holds it with each one inside made one in place.

use oxc_ast::ast::Expression as JsExpression;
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
    /// `value`, moved to a parameter the callee declares as `declared`, of the caller's type
    /// `actual`: each value of a type of the program's that implements a function trait, where the
    /// callee takes one of its type parameters as a function, made that function.
    pub(in crate::expressions) fn program_callables_in(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        actual: &Type,
        turning: Turning<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        // A reference is handed to generic code as the caller holds it.
        let Turning::Callables(Called {
            call,
            generics: (parent, own),
        }) = turning
        else {
            return value;
        };
        if !self.holds_turned(declared, actual, turning) {
            return value;
        }
        if self
            .callable_parameter_type(declared, parent, own)
            .is_some()
        {
            return self.program_callable(value, actual, call.callable_proofs(), span);
        }
        // A borrow of one is the function that calls it through the borrow, and a borrow of what
        // holds one lends it turned in place for the call.
        if let (
            Type::Reference { pointee, .. },
            Type::Reference {
                pointee: made,
                mutable,
            },
        ) = (declared, actual)
        {
            if self.callable_parameter_type(pointee, parent, own).is_some() {
                if *mutable {
                    return self.lent_program_callable(value, actual, made, call, span);
                }
                return self.program_callable(value, actual, call.callable_proofs(), span);
            }
            return self.lent_callables(value, pointee, made, *mutable, turning, span);
        }
        // A struct or an enum moved to it has each field that holds one turned in place.
        if let (Type::Adt(..), Type::Adt(..)) = (declared, actual) {
            let moved = self.spill("moved", value, actual);
            let converted = self.adt_fields_converted(
                &moved,
                (declared, actual),
                turning,
                Direction::Handed,
                span,
            );
            for statement in converted {
                self.push(statement);
            }
            return self.js.ident(&moved);
        }
        if let Some((held, made)) = transparent(declared, actual) {
            return self.program_callables_in(value, held, made, turning, span);
        }
        if let Some((held, made)) = held_by(declared, actual, StdType::Option) {
            let mapping = self.callables_mapping(held, made, turning, span);
            return self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                [value, mapping],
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
            let mapping = self.callables_mapping(held, made, turning, span);
            return self.js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::CallablesOf.as_str()),
                [value, mapping],
            );
        }
        if let (Type::Tuple(held), Type::Tuple(made)) = (declared, actual)
            && held.len() == made.len()
        {
            let tuple = self.spill("tuple", value, actual);
            let parts: Vec<_> = held
                .iter()
                .zip(made)
                .enumerate()
                .map(|(position, (held, made))| {
                    let part = self.js.index(
                        self.js.ident(&tuple),
                        self.js.number(index_number(position)),
                    );
                    self.program_callables_in(part, held, made, turning, span)
                })
                .collect();
            return self.js.array(parts);
        }
        if let Some(container) = shared::in_place(declared, actual) {
            return self.in_place_callables(
                value,
                container,
                actual,
                turning,
                Direction::Handed,
                span,
            );
        }
        if let Some(items) = shared::iterated_items(declared, actual) {
            return self.iterated_callables(value, items, actual, turning, Direction::Handed, span);
        }
        if let Some(parts) = shared::result_parts(declared, actual) {
            return self.result_callables(value, parts, turning, Direction::Handed, span);
        }
        if let Some(parts) = shared::variant_parts(declared, actual) {
            return self.variant_callables(value, parts, actual, turning, Direction::Handed, span);
        }
        self.rejected(
            span,
            "rydshift: a value of the program's that implements a function trait, handed to generic code that takes it as a function inside what no conversion of it is written of",
        )
    }

    /// The function that makes each value `made`, which the callee declares `held`, the function
    /// it takes.
    fn callables_mapping(
        &self,
        held: &Type,
        made: &Type,
        turning: Turning<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.direction_mapping(held, made, turning, Direction::Handed, span)
    }
}
