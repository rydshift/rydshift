//! A `Box<str>` of a crate that reads where text lies, held as the cell of its text
//! (`str/boxed-text.ts`): made of a string's buffer it lies where the buffer did, a string made of
//! it lies where it did, and one made of borrowed text is a buffer of its own of exactly its bytes.
//! A crate that reads no text addresses holds a `Box<str>` as its text.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::javascript::ReferenceField;
use super::placed_made::listed;

/// The library's functions that hand a buffer between a string and boxed text, with the member
/// of the runtime's `Str` that keeps where it lies.
const BOXED_LIBRARY: &[(LibraryFunction, &str)] = &[
    (LibraryFunction::StringIntoBoxedStr, "placedIntoBoxedStr"),
    (LibraryFunction::StrIntoString, "placedIntoString"),
];

impl<'a> TsCodegen<'_, 'a> {
    /// The member of the runtime's `Str` that `function` is where boxed text is a cell, which
    /// takes the string or the box whole.
    pub(crate) fn boxed_text_member(&self, function: LibraryFunction) -> Option<&'static str> {
        if !self.places_pieces() {
            return None;
        }
        listed(BOXED_LIBRARY, function)
    }

    /// `From::from` to or from boxed text held as a cell: `Ok` with what it makes, or `Err` with
    /// `value` as the text it holds, for a conversion that reads it as text.
    pub(crate) fn boxed_text_converted(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        if self.boxed_text_cell(to) {
            if self.boxed_text_cell(from) {
                return Ok(value);
            }
            let member = match from {
                Type::Std(StdType::String, _) => "placedIntoBoxedStr",
                Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str) => "boxedOfCow",
                Type::Reference { pointee, .. } if **pointee == Type::Str => "boxedText",
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. } => return Err(value),
            };
            return Ok(self.boxed_text_call(member, value));
        }
        if !self.boxed_text_cell(from) {
            return Err(value);
        }
        if matches!(to, Type::Std(StdType::String, _)) {
            return Ok(self.boxed_text_call("placedIntoString", value));
        }
        Err(self.js.member(value, ReferenceField::Value.as_str()))
    }

    fn boxed_text_call(&self, member: &str, value: JsExpression<'a>) -> JsExpression<'a> {
        self.js
            .call(self.runtime_member(RuntimeValue::Str, member), [value])
    }
}
