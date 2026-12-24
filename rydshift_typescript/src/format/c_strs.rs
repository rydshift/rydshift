//! A call of a function of `std::ffi`'s C strings: the runtime's function of the `CStr`
//! namespace, handed the bytes of each C string, or the value itself where the result is the same
//! bytes, and how the program holds its strings where it makes one.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::c_str::{CStrFunction, CStrLowering, CStrText};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitMethod;

/// How `CString::new` reads what it is handed: Rust copies a borrow of bytes or of text into a
/// vector with room for the nul, and makes a vector of anything else by its `Into<Vec<u8>>`.
enum Made {
    Slice,
    Text,
    Converted,
}

impl Made {
    fn of(ty: &Type) -> Self {
        let Type::Reference { mutable, pointee } = ty else {
            return Self::Converted;
        };
        match pointee.as_ref() {
            Type::Str if !*mutable => Self::Text,
            Type::Slice(element) if **element == Type::Int(IntType::U8) => Self::Slice,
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
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => Self::Converted,
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn c_str_call(
        &self,
        function: CStrFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // A view, or the text of one, keeps where its bytes lie where the crate reads where text does.
        let placed = self.placed_c_str_member(function);
        let mut values = values;
        if placed.is_some() {
            values.extend(self.view_bytes_operands(StdItem::CStr(function), arguments, span));
        }
        let call = |name: &str, values: Vec<JsExpression<'a>>| {
            js.call(
                self.runtime_member(RuntimeValue::CStr, placed.unwrap_or(name)),
                values,
            )
        };
        match function.lowering() {
            CStrLowering::Same => match values.into_iter().next() {
                Some(value) => value,
                None => self.rejected(span, "rydshift: a C string function without its C string"),
            },
            CStrLowering::Runtime(name) => call(name, values),
            CStrLowering::Text(result) => {
                let name = match (result, self.holds_string_objects()) {
                    (CStrText::IntoString, true) => "intoRustString",
                    (CStrText::IntoString, false) => "intoString",
                    (CStrText::ToStringLossy, true) => "toStringLossyHeld",
                    (CStrText::ToStringLossy, false) => "toStringLossy",
                };
                call(name, values)
            }
            CStrLowering::New => {
                let (Some(argument), Some(value)) = (arguments.first(), values.into_iter().next())
                else {
                    return self
                        .rejected(span, "rydshift: `CString::new` without what it is made of");
                };
                match Made::of(&argument.ty) {
                    Made::Slice => call("newOfSlice", vec![value]),
                    Made::Text => call("newOfText", vec![self.text_of(value, &Type::Str)]),
                    Made::Converted => {
                        let Some(record) = impls
                            .iter()
                            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Into))
                            .and_then(|proof| self.trait_record(proof, span))
                        else {
                            return self.rejected(
                                span,
                                "rydshift: `CString::new` without the `Into<Vec<u8>>` it is bound by",
                            );
                        };
                        let bytes = js.call(js.member(record, TraitMethod::Into.as_str()), [value]);
                        call("newOfVec", vec![bytes])
                    }
                }
            }
        }
    }
}
