//! A function that is not translated, as the IR carries it: rustc compiles it for a target of
//! the back end's choosing, and generated code reaches it through an export.

use super::types::{FloatType, IntType, Type};

/// A value that crosses an island's boundary as one value of the machine.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scalar {
    Bool,
    Char,
    Int(IntType),
    Float(FloatType),
}

impl Scalar {
    pub fn ty(self) -> Type {
        match self {
            Scalar::Bool => Type::Bool,
            Scalar::Char => Type::Char,
            Scalar::Int(int) => Type::Int(int),
            Scalar::Float(float) => Type::Float(float),
        }
    }

    /// The type as Rust spells it.
    pub fn rust_name(self) -> &'static str {
        match self {
            Scalar::Bool => "bool",
            Scalar::Char => "char",
            Scalar::Int(IntType::I8) => "i8",
            Scalar::Int(IntType::I16) => "i16",
            Scalar::Int(IntType::I32) => "i32",
            Scalar::Int(IntType::I64) => "i64",
            Scalar::Int(IntType::I128) => "i128",
            Scalar::Int(IntType::Isize) => "isize",
            Scalar::Int(IntType::U8) => "u8",
            Scalar::Int(IntType::U16) => "u16",
            Scalar::Int(IntType::U32) => "u32",
            Scalar::Int(IntType::U64) => "u64",
            Scalar::Int(IntType::U128) => "u128",
            Scalar::Int(IntType::Usize) => "usize",
            Scalar::Float(FloatType::F32) => "f32",
            Scalar::Float(FloatType::F64) => "f64",
        }
    }

    /// Whether the value is as wide as a pointer of whatever it is compiled for, so that it
    /// is not the same value on two targets whose pointers differ.
    pub fn is_pointer_sized(self) -> bool {
        matches!(self, Scalar::Int(IntType::Isize | IntType::Usize))
    }
}

/// A parameter of an island function: the name it was given and how its value crosses.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IslandParam {
    pub name: String,
    pub scalar: Scalar,
}

/// What an island function takes and gives across the boundary.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IslandSignature {
    pub params: Vec<IslandParam>,
    /// What it returns, or `None` for a function that returns nothing.
    pub output: Option<Scalar>,
}

impl IslandSignature {
    pub fn output_type(&self) -> Type {
        self.output.map_or(Type::Unit, Scalar::ty)
    }
}

/// A function set aside for an island, and the export it is reached through.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Island {
    pub export: String,
    pub signature: IslandSignature,
}
