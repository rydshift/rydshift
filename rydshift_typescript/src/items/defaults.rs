//! Built-in `Default` behavior.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::records::RefRecordMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::super::types::is_bigint;

impl<'a> TsCodegen<'_, 'a> {
    /// The default value of `ty`. One the language gives is written out; any other is the
    /// `default` of the impl that `proof` selects.
    pub(crate) fn proved_default(
        &self,
        ty: &Type,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(value) = self.written_default(ty) {
            // The library's own empty text lies at no place the program made.
            return if self.addressed_reference(ty) {
                self.js
                    .call(self.runtime_member(RuntimeValue::Ptr, "fixed"), [value])
            } else {
                value
            };
        }
        let Some(record) = proof.and_then(|proof| self.trait_record(proof, span)) else {
            return self.rejected(span, "rydshift: `Default` for this type has no proof");
        };
        self.js
            .call(self.js.member(record, TraitMethod::Default.as_str()), [])
    }

    pub(crate) fn default_value(&self, ty: &Type, span: SpanId) -> JsExpression<'a> {
        self.written_default(ty).unwrap_or_else(|| {
            self.rejected(span, "rydshift: `Default` for this type is not generated")
        })
    }

    /// The default value of a type whose default is a literal.
    fn written_default(&self, ty: &Type) -> Option<JsExpression<'a>> {
        Some(match ty {
            Type::Bool => self.js.bool(false),
            Type::Std(StdType::String, _) if self.holds_string_objects() => self.js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::New.as_str()),
                [],
            ),
            Type::Char | Type::Str | Type::Std(StdType::String, _) => self.js.string(""),
            Type::Int(int) if !is_bigint(*int, self.program.integers) => self.js.number(0.0),
            Type::Float(_) => self.js.number(0.0),
            Type::Std(StdType::Option, _) => self.js.null(),
            Type::Std(StdType::Vec, _) => self.js.array([]),
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(pointee.peel_references(), Type::Str) => self.js.call(
                self.runtime_member(
                    RuntimeValue::RefRecord,
                    RefRecordMethod::DefaultStr.as_str(),
                ),
                [],
            ),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(pointee.peel_references(), Type::Str) => self.js.string(""),
            Type::Reference { pointee, .. }
                if matches!(pointee.peel_references(), Type::Slice(_)) =>
            {
                self.js.array([])
            }
            Type::Unit
            | Type::Never
            | Type::Int(_)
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
            | Type::Std(_, _) => return None,
        })
    }
}
