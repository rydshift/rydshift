//! A call of a function of `std::ffi`'s C strings: a static of the runtime's `CStrs`, handed the
//! bytes of each C string, or the value itself where the result is the same bytes.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::c_str::{CStrFunction, CStrLowering, CStrText};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::body::Lowering;
use crate::runtime::CText;
use crate::swift::{Expression as SwiftExpression, Statement};

/// How `CString::new` reads what it is handed: Rust copies a borrow of bytes or of text into a
/// vector with room for the nul, and makes a vector of anything else by its `Into<Vec<u8>>`.
enum Made {
    Slice,
    MutSlice,
    Text,
    Converted,
}

impl Made {
    fn of(ty: &Type) -> Made {
        let Type::Reference { mutable, pointee } = ty else {
            return Made::Converted;
        };
        match pointee.as_ref() {
            Type::Str if !*mutable => Made::Text,
            Type::Slice(element) if **element == Type::Int(IntType::U8) => {
                if *mutable {
                    Made::MutSlice
                } else {
                    Made::Slice
                }
            }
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
            | Type::Host(_) => Made::Converted,
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn c_str_call(
        &mut self,
        function: CStrFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(placed) = self.placed_bytes_view(StdItem::CStr(function), arguments, span, out)
        {
            return placed;
        }
        let values = self.operands(arguments.iter(), out)?;
        // The text of a C string the crate reads where it lies lies where the bytes it views do.
        let placed = self.placed_c_str_member(function);
        let runtime = |name: &str, values: Vec<SwiftExpression>| {
            CText::CStrs
                .value()
                .member(placed.unwrap_or(name))
                .call(values)
        };
        match function.lowering() {
            CStrLowering::Same => {
                let Some(value) = values.into_iter().next() else {
                    self.module
                        .error(span, "rydshift: a C string function without its C string");
                    return None;
                };
                Some(value)
            }
            CStrLowering::Runtime(name) => Some(runtime(name, values)),
            CStrLowering::Text(CStrText::IntoString) => Some(runtime("intoString", values)),
            CStrLowering::Text(CStrText::ToStringLossy) => {
                Some(runtime("toStringLossy", values).tried())
            }
            CStrLowering::New => {
                let (Some(argument), Some(value)) = (arguments.first(), values.into_iter().next())
                else {
                    self.module
                        .error(span, "rydshift: `CString::new` without what it is made of");
                    return None;
                };
                Some(match Made::of(&argument.ty) {
                    Made::Slice => runtime("newOfSlice", vec![value]),
                    Made::MutSlice => runtime("newOfSlice", vec![value.member("shared")]),
                    Made::Text => runtime("newOfText", vec![value]),
                    Made::Converted => {
                        let Some(proof) = call
                            .proofs
                            .iter()
                            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Into))
                        else {
                            self.module.error(
                                span,
                                "rydshift: `CString::new` without the `Into<Vec<u8>>` it is bound by",
                            );
                            return None;
                        };
                        let bytes =
                            SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                                .member("into")
                                .call(vec![value])
                                .tried();
                        runtime("new", vec![bytes])
                    }
                })
            }
        }
    }
}
