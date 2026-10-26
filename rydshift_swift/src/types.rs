//! Rust's types as Swift writes them.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{FloatType, IntType, Type};

use crate::ModuleCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// The Swift type of an integer type.
pub(crate) fn integer(ty: IntType) -> SwiftType {
    let name = match ty {
        IntType::I8 => "Int8",
        IntType::I16 => "Int16",
        IntType::I32 => "Int32",
        IntType::I64 => "Int64",
        IntType::I128 => "Int128",
        IntType::Isize => "Int",
        IntType::U8 => "UInt8",
        IntType::U16 => "UInt16",
        IntType::U32 => "UInt32",
        IntType::U64 => "UInt64",
        IntType::U128 => "UInt128",
        IntType::Usize => "UInt",
    };
    SwiftType::named("Swift", &[name])
}

pub(crate) fn float(ty: FloatType) -> SwiftType {
    match ty {
        FloatType::F32 => SwiftType::named("Swift", &["Float"]),
        FloatType::F64 => SwiftType::named("Swift", &["Double"]),
    }
}

impl ModuleCodegen<'_> {
    /// The Swift type of `ty`, or `None` once what it cannot write is reported at `span`.
    pub(crate) fn swift_type(&self, ty: &Type, span: Option<SpanId>) -> Option<SwiftType> {
        Some(match ty {
            Type::Unit => SwiftType::unit(),
            Type::Never => SwiftType::named("Swift", &["Never"]),
            Type::Bool => SwiftType::named("Swift", &["Bool"]),
            Type::Char => SwiftType::named("Swift", &["Unicode", "Scalar"]),
            Type::Str => Runtime::Str.ty(Vec::new()),
            Type::Int(int) => integer(*int),
            Type::Float(float_type) => float(*float_type),
            // A shared reference is the value it refers to: Rust keeps that from changing while
            // it is borrowed.
            Type::Reference {
                mutable: false,
                pointee,
            } => self.swift_type(pointee, span)?,
            Type::Tuple(parts) => match parts.as_slice() {
                [] => SwiftType::unit(),
                [part] => Runtime::Tuple1.ty(vec![self.swift_type(part, span)?]),
                parts => SwiftType::Tuple(
                    parts
                        .iter()
                        .map(|part| self.swift_type(part, span))
                        .collect::<Option<_>>()?,
                ),
            },
            Type::Array { element, .. } => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![self.swift_type(element, span)?],
            },
            Type::Std(StdType::FmtArguments, _) => Runtime::Arguments.ty(Vec::new()),
            Type::Std(StdType::FmtArgument, _) => Runtime::Argument.ty(Vec::new()),
            Type::Reference { mutable: true, .. } => {
                return self.unsupported(span, "a mutable reference");
            }
            Type::Parameter(_) | Type::Projection { .. } => {
                return self.unsupported(span, "a generic type");
            }
            Type::Slice(_) => return self.unsupported(span, "a slice"),
            Type::Function { .. } => return self.unsupported(span, "a closure or function value"),
            Type::TraitObject(_) => return self.unsupported(span, "a trait object"),
            Type::Adt(..) => return self.unsupported(span, "a struct or an enum"),
            Type::Std(..) => return self.unsupported(span, "this type of the standard library"),
            Type::Host(_) => return self.unsupported(span, "a type of the platform"),
        })
    }
}
