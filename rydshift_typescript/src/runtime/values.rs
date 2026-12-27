//! The runtime namespace of each numeric type.

use rydshift_ir::types::{FloatType, IntType};

use super::RuntimeValue;
use crate::decisions::IntegerHolding;

impl RuntimeValue {
    /// The namespace of an integer type's operations, which takes and gives its values as a
    /// program holding them as `holding` holds them.
    pub const fn of_int(int: IntType, holding: IntegerHolding) -> Self {
        let number = matches!(holding, IntegerHolding::Number);
        let bigint = matches!(holding, IntegerHolding::Bigint);
        match int {
            IntType::I8 => Self::I8,
            IntType::I16 => Self::I16,
            IntType::I32 => Self::I32,
            IntType::I64 if number => Self::I64Number,
            IntType::I64 => Self::I64,
            IntType::I128 if number => Self::I128Number,
            IntType::I128 => Self::I128,
            IntType::Isize if bigint => Self::IsizeWide,
            IntType::Isize if number => Self::IsizeNumber,
            IntType::Isize => Self::Isize,
            IntType::U8 => Self::U8,
            IntType::U16 => Self::U16,
            IntType::U32 => Self::U32,
            IntType::U64 if number => Self::U64Number,
            IntType::U64 => Self::U64,
            IntType::U128 if number => Self::U128Number,
            IntType::U128 => Self::U128,
            IntType::Usize if bigint => Self::UsizeWide,
            IntType::Usize if number => Self::UsizeNumber,
            IntType::Usize => Self::Usize,
        }
    }

    pub const fn of_float(float: FloatType) -> Self {
        match float {
            FloatType::F32 => Self::F32,
            FloatType::F64 => Self::F64,
        }
    }
}
