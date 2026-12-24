//! Rust's fallible conversions between numbers, characters and the standard types that hold
//! them: `TryFrom` and `TryInto`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::integer::IntMethod;
use super::super::runtime::javascript::CastSource;
use super::super::runtime::scalars::CharMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn try_cast(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let value = match self.non_zero_try_cast(value, from, to, span) {
            Ok(made) => return made,
            Err(value) => value,
        };
        let value = match self.array_try_cast(value, from, to, span) {
            Ok(made) => return made,
            Err(value) => value,
        };
        let value = match self.c_str_try_cast(value, from, to) {
            Ok(made) => return made,
            Err(value) => value,
        };
        // `TryFrom<&OsStr> for &str`: the text, or where its bytes stop being UTF-8. The text lies
        // where the bytes do in a crate that reads where text lies.
        if matches!(
            from.peel_references(),
            Type::Std(StdType::Path(PathType::OsStr), _)
        ) && *to.peel_references() == Type::Str
        {
            let member = if self.places_pieces() {
                "placedTryIntoStr"
            } else {
                "tryIntoStr"
            };
            return self
                .js
                .call(self.runtime_member(RuntimeValue::OsStr, member), [value]);
        }
        let Some(source) = self.cast_source(from, span) else {
            return self.js.undefined();
        };
        if source == CastSource::Char
            && let Type::Int(int) = to
        {
            let converted = self.js.call(
                self.int_method(*int, IntMethod::TryCast),
                [value, self.js.string(source.as_str())],
            );
            return self.js.call(
                self.runtime_member(RuntimeValue::Char, CharMethod::TryIntoInteger.as_str()),
                [converted],
            );
        }
        match to {
            Type::Int(int) => self.js.call(
                self.int_method(*int, IntMethod::TryCast),
                [value, self.js.string(source.as_str())],
            ),
            Type::Char if source == CastSource::U32 => self.js.call(
                self.runtime_member(RuntimeValue::Char, CharMethod::TryFromU32.as_str()),
                [value],
            ),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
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
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => self.rejected(
                span,
                "rydshift: fallible cast to this type is not generated",
            ),
        }
    }
}
