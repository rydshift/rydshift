//! The values a function takes and gives as values of the machine, which its export takes and
//! gives as themselves.

use rustc_middle::ty::{FloatTy, IntTy, Ty, TyKind, UintTy};
use rydshift_ir::backend::{IslandCrossing, IslandMemory};
use rydshift_ir::island::home::{DirectParam, Scalar};
use rydshift_ir::types::{FloatType, IntType};

/// The type as one value of the machine, when it is one. A 128-bit integer is two.
pub(super) fn scalar(ty: Ty<'_>) -> Option<Scalar> {
    Some(match ty.kind() {
        TyKind::Bool => Scalar::Bool,
        TyKind::Char => Scalar::Char,
        TyKind::Int(IntTy::I8) => Scalar::Int(IntType::I8),
        TyKind::Int(IntTy::I16) => Scalar::Int(IntType::I16),
        TyKind::Int(IntTy::I32) => Scalar::Int(IntType::I32),
        TyKind::Int(IntTy::I64) => Scalar::Int(IntType::I64),
        TyKind::Int(IntTy::Isize) => Scalar::Int(IntType::Isize),
        TyKind::Uint(UintTy::U8) => Scalar::Int(IntType::U8),
        TyKind::Uint(UintTy::U16) => Scalar::Int(IntType::U16),
        TyKind::Uint(UintTy::U32) => Scalar::Int(IntType::U32),
        TyKind::Uint(UintTy::U64) => Scalar::Int(IntType::U64),
        TyKind::Uint(UintTy::Usize) => Scalar::Int(IntType::Usize),
        TyKind::Float(FloatTy::F32) => Scalar::Float(FloatType::F32),
        TyKind::Float(FloatTy::F64) => Scalar::Float(FloatType::F64),
        _ => return None,
    })
}

/// How the export takes a parameter of type `ty` as itself, when it can: a slice of values of
/// the machine, or text, only where the island shares the program's memory.
pub(super) fn direct_param(ty: Ty<'_>, crossing: Option<IslandCrossing>) -> Option<DirectParam> {
    if let Some(scalar) = scalar(ty) {
        return Some(DirectParam::Scalar(scalar));
    }
    match crossing.map(|crossing| crossing.memory) {
        Some(IslandMemory::Shared) => {}
        Some(IslandMemory::Apart) | None => return None,
    }
    let TyKind::Ref(_, borrowed, mutability) = ty.kind() else {
        return None;
    };
    match borrowed.kind() {
        TyKind::Str if !mutability.is_mut() => Some(DirectParam::Text),
        TyKind::Slice(element) => {
            let element = scalar(*element)?;
            Some(if mutability.is_mut() {
                DirectParam::SliceMut(element)
            } else {
                DirectParam::Slice(element)
            })
        }
        _ => None,
    }
}
