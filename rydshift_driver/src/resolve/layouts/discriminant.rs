//! The discriminant metadata a whole type layout carries.

use rustc_middle::ty::layout::IntegerExt;
use rustc_middle::ty::util::IntTypeExt;
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::layout::{DiscriminantLayout, DiscriminantVariant};
use rydshift_ir::types::{IntType, Type};

use super::super::Resolver;

pub(super) fn layout<'tcx>(
    resolver: &Resolver<'tcx>,
    ty: Ty<'tcx>,
    span: Span,
) -> DiscriminantLayout {
    let TyKind::Adt(definition, _) = ty.kind() else {
        return empty();
    };
    if !definition.is_enum() {
        return empty();
    }
    let tcx = resolver.tcx;
    let int = match resolver.resolve_type(definition.repr().discr_type().to_ty(tcx), span) {
        Type::Int(int) => int,
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => IntType::Isize,
    };
    let variants = definition
        .variants()
        .iter()
        .zip(definition.discriminants(tcx))
        .map(|(variant, (_, value))| {
            let (magnitude, negative) = match value.ty.kind() {
                TyKind::Int(int) => {
                    let signed = rustc_abi::Integer::from_int_ty(&tcx, *int)
                        .size()
                        .sign_extend(value.val);
                    (signed.unsigned_abs(), signed < 0)
                }
                TyKind::Bool
                | TyKind::Char
                | TyKind::Uint(_)
                | TyKind::Float(_)
                | TyKind::Adt(_, _)
                | TyKind::Foreign(_)
                | TyKind::Str
                | TyKind::Array(_, _)
                | TyKind::Pat(_, _)
                | TyKind::Slice(_)
                | TyKind::RawPtr(_, _)
                | TyKind::Ref(_, _, _)
                | TyKind::FnDef(_, _)
                | TyKind::FnPtr(_, _)
                | TyKind::UnsafeBinder(_)
                | TyKind::Dynamic(_, _)
                | TyKind::Closure(_, _)
                | TyKind::CoroutineClosure(_, _)
                | TyKind::Coroutine(_, _)
                | TyKind::CoroutineWitness(_, _)
                | TyKind::Never
                | TyKind::Tuple(_)
                | TyKind::Alias(_, _)
                | TyKind::Param(_)
                | TyKind::Bound(_, _)
                | TyKind::Placeholder(_)
                | TyKind::Infer(_)
                | TyKind::Error(_) => (value.val, false),
            };
            DiscriminantVariant {
                name: variant.name.to_string(),
                magnitude,
                negative,
            }
        })
        .collect();
    DiscriminantLayout { int, variants }
}

fn empty() -> DiscriminantLayout {
    DiscriminantLayout {
        int: IntType::U8,
        variants: Vec::new(),
    }
}
