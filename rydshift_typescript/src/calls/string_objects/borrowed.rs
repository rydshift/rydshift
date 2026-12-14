//! Borrowed keys converted to the representation of stored `String` keys.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::crossing::CrossingMethod;
use super::super::super::runtime::methods::StrMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The operands of a map or set call with `String` keys represented as objects: the key or
    /// the range of keys it borrows follows the collection, and a value after it is its own.
    pub(crate) fn borrowed_keys(
        &self,
        values: Vec<JsExpression<'a>>,
        arguments: &[&Expression],
    ) -> Vec<JsExpression<'a>> {
        let string_keys = self.holds_string_objects()
            && arguments.first().is_some_and(|table| {
                matches!(
                    table.ty.peel_references(),
                    Type::Std(
                        StdType::HashMap | StdType::HashSet | StdType::BTreeMap | StdType::BTreeSet,
                        parts,
                    ) if matches!(parts.first(), Some(Type::Std(StdType::String, _)))
                )
            });
        if !string_keys {
            return values;
        }
        values
            .into_iter()
            .enumerate()
            .map(|(position, value)| self.borrowed_key(value, position, arguments))
            .collect()
    }

    fn borrowed_key(
        &self,
        value: JsExpression<'a>,
        position: usize,
        arguments: &[&Expression],
    ) -> JsExpression<'a> {
        if position != 1 {
            return value;
        }
        let Some(argument) = arguments.get(position) else {
            return value;
        };
        if *argument.ty.peel_references() == Type::Str {
            return self.js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::From.as_str()),
                [value],
            );
        }
        let text_range = matches!(
            argument.ty.peel_references(),
            Type::Std(
                StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::RangeTo
                    | StdType::RangeToInclusive
                    | StdType::RangeView,
                parts,
            ) if parts.first() == Some(&Type::Str)
        );
        if !text_range {
            return value;
        }
        self.js.call(
            self.runtime_member(
                RuntimeValue::IntegerCrossing,
                CrossingMethod::Range.as_str(),
            ),
            [
                value,
                self.runtime_member(RuntimeValue::RustString, StrMethod::From.as_str()),
            ],
        )
    }
}
