//! Literals, compared and hashed by the bits of a float.

use crate::generics::GenericParamId;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Literal {
    Unit,
    Bool(bool),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    /// A `c"..."` literal: the bytes of the C string, its nul last.
    CStr(Vec<u8>),
    /// An integer by magnitude and sign; its type says how wide it is.
    Int {
        magnitude: u128,
        negative: bool,
    },
    /// Kept as its bits, which every float has, NaN and the infinities among them.
    Float(#[serde(with = "float_bits")] f64),
    /// A constant of the standard library that is a value of one of its types.
    Std(crate::std_item::constant::StdConstant),
    /// A const parameter of the item, read as the value it stands for.
    ConstParameter(GenericParamId),
}

impl PartialEq for Literal {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Unit, Self::Unit) => true,
            (Self::Bool(left), Self::Bool(right)) => left == right,
            (Self::Char(left), Self::Char(right)) => left == right,
            (Self::Str(left), Self::Str(right)) => left == right,
            (Self::Bytes(left), Self::Bytes(right)) | (Self::CStr(left), Self::CStr(right)) => {
                left == right
            }
            (
                Self::Int {
                    magnitude: left_magnitude,
                    negative: left_negative,
                },
                Self::Int {
                    magnitude: right_magnitude,
                    negative: right_negative,
                },
            ) => left_magnitude == right_magnitude && left_negative == right_negative,
            (Self::Float(left), Self::Float(right)) => left.to_bits() == right.to_bits(),
            (Self::Std(left), Self::Std(right)) => left == right,
            (Self::ConstParameter(left), Self::ConstParameter(right)) => left == right,
            (
                Self::Unit
                | Self::Bool(_)
                | Self::Char(_)
                | Self::Str(_)
                | Self::Bytes(_)
                | Self::CStr(_)
                | Self::Int { .. }
                | Self::Float(_)
                | Self::Std(_)
                | Self::ConstParameter(_),
                _,
            ) => false,
        }
    }
}

impl Eq for Literal {}

impl std::hash::Hash for Literal {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Unit => {}
            Self::Bool(value) => value.hash(state),
            Self::Char(value) => value.hash(state),
            Self::Str(value) => value.hash(state),
            Self::Bytes(value) | Self::CStr(value) => value.hash(state),
            Self::Int {
                magnitude,
                negative,
            } => {
                magnitude.hash(state);
                negative.hash(state);
            }
            Self::Float(value) => value.to_bits().hash(state),
            Self::Std(value) => value.hash(state),
            Self::ConstParameter(value) => value.hash(state),
        }
    }
}

/// A float as the bits of its value.
mod float_bits {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(value.to_bits())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        u64::deserialize(deserializer).map(f64::from_bits)
    }
}
