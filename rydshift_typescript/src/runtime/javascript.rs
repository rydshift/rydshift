//! Runtime schema strings used by casts and JavaScript globals.

use rydshift_ir::expression::StdField;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastSource {
    Bool,
    Char,
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    F32,
    F64,
}

impl CastSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Char => "char",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::I128 => "i128",
            Self::Isize => "isize",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::U128 => "u128",
            Self::Usize => "usize",
            Self::F32 => "f32",
            Self::F64 => "f64",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JavaScriptGlobal {
    Array,
    Math,
    Number,
    Promise,
}

impl JavaScriptGlobal {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Array => "Array",
            Self::Math => "Math",
            Self::Number => "Number",
            Self::Promise => "Promise",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MathMethod {
    Fround,
    Imul,
    Trunc,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReferenceField {
    Value,
}

/// The member a function type is written as when its parameters are checked both ways.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallableMember {
    Call,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RcField {
    Value,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResultField {
    Ok,
    Value,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdtField {
    Tag,
}

/// The member of the runtime's object a field of a standard type is: none for a `Wrapping`, a
/// `Saturating` and a `MaybeUninit`, each held as what it holds.
pub const fn std_field_member(field: StdField) -> Option<&'static str> {
    match field {
        StdField::RangeStart => Some("start"),
        StdField::RangeEnd => Some("end"),
        StdField::ReverseValue | StdField::AssertUnwindSafeValue | StdField::SendErrorValue => {
            Some("0")
        }
        StdField::WrappingValue
        | StdField::SaturatingValue
        | StdField::MaybeUninitValue
        | StdField::TransparentValue => None,
        StdField::CellValue => Some("value"),
        StdField::StreamInner => Some("inner"),
        StdField::OutputStatus => Some("status"),
        StdField::ChildStdin => Some("stdin"),
        StdField::OutputStdout | StdField::ChildStdout => Some("stdout"),
        StdField::OutputStderr | StdField::ChildStderr => Some("stderr"),
    }
}

impl AdtField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tag => "tag",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArrayMember {
    Fill,
    From,
    Length,
    Map,
    Slice,
}

impl ArrayMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fill => "fill",
            Self::From => "from",
            Self::Length => "length",
            Self::Map => "map",
            Self::Slice => "slice",
        }
    }
}

impl ResultField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Value => "value",
            Self::Error => "error",
        }
    }
}

impl ReferenceField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Value => "v",
        }
    }
}

impl CallableMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Call => "call",
        }
    }
}

impl RcField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Value => "value",
        }
    }
}

impl MathMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fround => "fround",
            Self::Imul => "imul",
            Self::Trunc => "trunc",
        }
    }
}
