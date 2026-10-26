//! Rust's types as Swift writes them.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{FloatType, IntType, Type};

use crate::ModuleCodegen;
use crate::runtime::{Runtime, panic_type};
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

/// The Swift name of a type parameter: the one Rust gives it where Swift reads it as a name, and
/// one by its position otherwise. A trait's `Self` is the `Value` of its protocol.
pub(crate) fn parameter(id: &GenericParamId) -> String {
    if id.is_self {
        return "Value".to_owned();
    }
    let mut characters = id.name.chars();
    let identifier = characters
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == '_')
        && characters.all(|character| character.is_alphanumeric() || character == '_');
    if identifier {
        id.name.clone()
    } else {
        format!("T{}", id.index)
    }
}

/// `ty`, a type written with the parameters `params`, at `arguments`.
pub(crate) fn substituted(ty: &Type, params: &[GenericParam], arguments: &[Type]) -> Type {
    let each = |types: &[Type]| -> Vec<Type> {
        types
            .iter()
            .map(|part| substituted(part, params, arguments))
            .collect()
    };
    match ty {
        Type::Parameter(id) => params
            .iter()
            .position(|param| param.id == *id)
            .and_then(|position| arguments.get(position))
            .cloned()
            .unwrap_or_else(|| ty.clone()),
        Type::Reference { mutable, pointee } => Type::Reference {
            mutable: *mutable,
            pointee: Box::new(substituted(pointee, params, arguments)),
        },
        Type::Tuple(parts) => Type::Tuple(each(parts)),
        Type::Array { element, length } => Type::Array {
            element: Box::new(substituted(element, params, arguments)),
            length: length.clone(),
        },
        Type::Slice(element) => Type::Slice(Box::new(substituted(element, params, arguments))),
        Type::Adt(symbol, parts) => Type::Adt(*symbol, each(parts)),
        Type::Std(std_type, parts) => Type::Std(*std_type, each(parts)),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Projection { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_) => ty.clone(),
    }
}

/// Whether a value of `ty` is an object of the runtime's that the program changes in place, so
/// that a mutable reference to one is the object itself.
pub(crate) fn changed_in_place(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(StdType::Formatter | StdType::String | StdType::Vec, _)
    )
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
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(**pointee, Type::Slice(_)) => {
                return self.unsupported(span, "a mutable slice");
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if changed_in_place(pointee) => self.swift_type(pointee, span)?,
            Type::Reference {
                mutable: true,
                pointee,
            } => Runtime::MutRef.ty(vec![self.swift_type(pointee, span)?]),
            Type::Adt(_, arguments) => {
                let Some(path) = self.context.index.type_path(self.context.krate, ty) else {
                    self.error_at(
                        span,
                        "rydshift: a type of the crate's the Swift back end cannot name",
                    );
                    return None;
                };
                SwiftType::Named {
                    path,
                    arguments: arguments
                        .iter()
                        .map(|argument| self.swift_type(argument, span))
                        .collect::<Option<_>>()?,
                }
            }
            Type::Parameter(id) => {
                // A parameter bound by a trait a closure meets is the function type it spells.
                let erased = self
                    .erased
                    .borrow()
                    .iter()
                    .find(|erased| erased.param == *id)
                    .cloned();
                match erased {
                    Some(erased) => self.function_type(&erased.params, &erased.output, span)?,
                    None => SwiftType::Named {
                        path: vec![parameter(id)],
                        arguments: Vec::new(),
                    },
                }
            }
            Type::Std(StdType::Option, arguments) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: arguments
                    .iter()
                    .map(|argument| self.swift_type(argument, span))
                    .collect::<Option<_>>()?,
            },
            Type::Std(StdType::Result, arguments) => Runtime::RustResult.ty(arguments
                .iter()
                .map(|argument| self.swift_type(argument, span))
                .collect::<Option<_>>()?),
            Type::Std(StdType::Formatter, _) => Runtime::Formatter.ty(Vec::new()),
            Type::Std(StdType::String, _) => Runtime::RustString.ty(Vec::new()),
            Type::Std(StdType::Vec, arguments) => Runtime::Vec.ty(arguments
                .iter()
                .take(1)
                .map(|argument| self.swift_type(argument, span))
                .collect::<Option<_>>()?),
            Type::Std(StdType::FmtError, _) => Runtime::FmtError.ty(Vec::new()),
            Type::Std(StdType::Ordering, _) => Runtime::Ordering.ty(Vec::new()),
            Type::TraitObject(object)
                if object.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) =>
            {
                Runtime::DynDebug.ty(Vec::new())
            }
            Type::Array { element, .. } => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![self.swift_type(element, span)?],
            },
            Type::Std(StdType::FmtArguments, _) => Runtime::Arguments.ty(Vec::new()),
            Type::Std(StdType::FmtArgument, _) => Runtime::Argument.ty(Vec::new()),
            Type::Projection { .. } => {
                return self.unsupported(span, "an associated type");
            }
            // A shared borrow of a slice is a view of what it borrows.
            Type::Slice(element) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "ArraySlice".to_owned()],
                arguments: vec![self.swift_type(element, span)?],
            },
            Type::Function { params, output, .. } => self.function_type(params, output, span)?,
            Type::TraitObject(_) => return self.unsupported(span, "a trait object"),
            Type::Std(std_type, _) => {
                return self.unsupported(span, &format!("the standard library's `{std_type:?}`"));
            }
            Type::Host(_) => return self.unsupported(span, "a type of the platform"),
        })
    }

    /// The Swift type of a function of `params` giving `output`, which may panic.
    pub(crate) fn function_type(
        &self,
        params: &[Type],
        output: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let mut swift_params = Vec::new();
        for param in params {
            swift_params.push(self.swift_type(param, span)?);
        }
        Some(SwiftType::Function {
            params: swift_params,
            throws: Some(Box::new(panic_type())),
            output: Box::new(self.swift_type(output, span)?),
        })
    }
}
