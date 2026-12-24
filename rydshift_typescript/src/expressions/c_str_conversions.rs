//! The conversions of `std::ffi`'s C strings: a `CString` of a borrow, a box, a `Cow` or bytes
//! that hold no nul, the vector of a `CString`'s bytes, the boxes and shared pointers made of a
//! C string, and a `String` of one.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::{CStrFunction, CStrType};
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::collection::CollectionMethod;

/// Whether `ty` is exactly `kind`, not behind a reference.
fn is(ty: &Type, kind: CStrType) -> bool {
    matches!(ty, Type::Std(StdType::CStr(held), _) if *held == kind)
}

/// Whether `ty` is a borrow of a `CStr`, shared or mutable.
fn borrowed(ty: &Type) -> bool {
    matches!(ty, Type::Reference { pointee, .. } if is(pointee, CStrType::CStr))
}

/// Whether `ty` is `holder` of a `CStr`: a box, an `Rc` or an `Arc`, or a `Cow`.
fn holds(ty: &Type, holder: StdType) -> bool {
    matches!(ty, Type::Std(standard, held)
        if *standard == holder && held.first().is_some_and(|inner| is(inner, CStrType::CStr)))
}

/// Whether `ty` is a vector of `NonZero<u8>`.
fn non_zero_bytes(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Vec, held)
        if matches!(held.first(), Some(Type::Std(StdType::NonZero, integer))
            if integer.first() == Some(&Type::Int(IntType::U8))))
}

/// The runtime function of the `CStr` namespace that makes a `to` of a `from`, where a standard
/// impl of `From` makes one and either is a C string; the value itself where it is the same
/// bytes.
enum Made {
    Same,
    Runtime(&'static str),
    Shared,
}

fn made(from: &Type, to: &Type) -> Option<Made> {
    let owned = is(from, CStrType::CString);
    if is(to, CStrType::CString) {
        return if borrowed(from) {
            Some(Made::Runtime("toOwned"))
        } else if holds(from, StdType::Cow) {
            Some(Made::Runtime("fromCow"))
        } else if holds(from, StdType::Box) {
            Some(Made::Same)
        } else if non_zero_bytes(from) {
            Some(Made::Runtime("fromNonZero"))
        } else {
            None
        };
    }
    if matches!(to, Type::Std(StdType::Vec, _)) && owned {
        return Some(Made::Runtime("intoBytes"));
    }
    if holds(to, StdType::Box) {
        return if borrowed(from) {
            Some(Made::Runtime("toOwned"))
        } else if holds(from, StdType::Cow) {
            Some(Made::Runtime("fromCow"))
        } else if owned {
            Some(Made::Same)
        } else {
            None
        };
    }
    if holds(to, StdType::Rc) && (owned || borrowed(from)) {
        return Some(Made::Shared);
    }
    None
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `from`, as the `to` a standard impl of `From` makes of it, where either is a C
    /// string or what holds one; `value` back otherwise.
    pub(super) fn c_str_converted(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let call = |name: &str, value: JsExpression<'a>| {
            self.js
                .call(self.runtime_member(RuntimeValue::CStr, name), [value])
        };
        match made(from, to) {
            Some(Made::Same) => Ok(value),
            // The vector of a C string's buffer lies where it did, where the crate reads where.
            Some(Made::Runtime("intoBytes")) => Ok(call(
                self.kept_c_str_member(CStrFunction::CStringIntoBytes)
                    .unwrap_or("intoBytes"),
                value,
            )),
            Some(Made::Runtime(name)) => Ok(call(name, value)),
            // A shared pointer holds a copy of the bytes, which nothing changes after.
            Some(Made::Shared) => Ok(self.js.call(
                self.runtime_member(RuntimeValue::Rc, CollectionMethod::New.as_str()),
                [call("toOwned", value)],
            )),
            None => Err(value),
        }
    }

    /// `TryFrom<CString> for String`: `into_string`, as the program holds its strings; `value`
    /// back for any other conversion.
    pub(super) fn c_str_try_cast(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        if !(is(from, CStrType::CString) && matches!(to, Type::Std(StdType::String, _))) {
            return Err(value);
        }
        let name = if self.holds_string_objects() {
            self.kept_c_str_member(CStrFunction::CStringIntoString)
                .unwrap_or("intoRustString")
        } else {
            "intoString"
        };
        Ok(self
            .js
            .call(self.runtime_member(RuntimeValue::CStr, name), [value]))
    }
}
