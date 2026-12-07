//! The codecs of the runtime's `Island` namespace: what each does, and which a scalar crosses by.

use rydshift_ir::island::home::Scalar;
use rydshift_ir::types::{FloatType, IntType};

use crate::decisions::IntegerHolding;

/// What a codec does: hand a value to an island as itself and read its answer, or write a
/// value as bytes and read one from them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CodecMethod {
    Lower,
    Lift,
    Encode,
    Decode,
}

impl CodecMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lower => "lower",
            Self::Lift => "lift",
            Self::Encode => "encode",
            Self::Decode => "decode",
        }
    }
}

/// The codec of a scalar in the namespace, for a program holding its integers as `holding`. A
/// value as wide as a pointer is 64 bits in an island, as where its crate was analysed, and
/// crosses as one held the program's way. One of 128 bits has a codec that writes and reads it
/// as bytes only.
pub const fn codec(scalar: Scalar, holding: IntegerHolding) -> &'static str {
    let number = matches!(holding, IntegerHolding::Number);
    match scalar {
        Scalar::Bool => "bool",
        Scalar::Char => "char",
        Scalar::Int(IntType::I8) => "i8",
        Scalar::Int(IntType::I16) => "i16",
        Scalar::Int(IntType::I32) => "i32",
        Scalar::Int(IntType::I64) if number => "i64Number",
        Scalar::Int(IntType::I64) => "i64",
        Scalar::Int(IntType::U8) => "u8",
        Scalar::Int(IntType::U16) => "u16",
        Scalar::Int(IntType::U32) => "u32",
        Scalar::Int(IntType::U64) if number => "u64Number",
        Scalar::Int(IntType::U64) => "u64",
        Scalar::Float(FloatType::F32) => "f32",
        Scalar::Float(FloatType::F64) => "f64",
        Scalar::Int(IntType::I128) if number => "i128Number",
        Scalar::Int(IntType::I128) => "i128",
        Scalar::Int(IntType::U128) if number => "u128Number",
        Scalar::Int(IntType::U128) => "u128",
        Scalar::Int(IntType::Usize) => match holding {
            IntegerHolding::Exact => "usize",
            IntegerHolding::Bigint => "u64",
            IntegerHolding::Number => "u64Number",
        },
        Scalar::Int(IntType::Isize) => match holding {
            IntegerHolding::Exact => "isize",
            IntegerHolding::Bigint => "i64",
            IntegerHolding::Number => "i64Number",
        },
    }
}
