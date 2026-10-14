//! What an item would take and give as an island, read off its declaration.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{FloatTy, GenericParamDefKind, IntTy, Ty, TyCtxt, TyKind, UintTy};

use super::home::home;
use crate::ir::island::{IslandParam, IslandSignature, Scalar};
use crate::ir::types::{FloatType, IntType};
use crate::island::classification::{Candidate, CannotCross};

/// The type as one value of the machine, when it is one. A 128-bit integer is two.
fn scalar(ty: Ty<'_>) -> Option<Scalar> {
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

/// Whether `def`, or anything it is declared in, takes a type or a constant as a parameter.
fn is_generic(tcx: TyCtxt<'_>, def: LocalDefId) -> bool {
    let mut generics = Some(tcx.generics_of(def));
    while let Some(current) = generics {
        if current
            .own_params
            .iter()
            .any(|param| !matches!(param.kind, GenericParamDefKind::Lifetime))
        {
            return true;
        }
        generics = current.parent.map(|parent| tcx.generics_of(parent));
    }
    false
}

/// What `def` is when it is reached through an export, or why it cannot be. `shared` is
/// the files that are the source of more than one module.
pub(super) fn candidate(
    tcx: TyCtxt<'_>,
    def: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<Candidate, CannotCross> {
    match tcx.def_kind(def) {
        DefKind::Fn => {}
        DefKind::AssocFn => return Err(CannotCross::Method),
        _ => return Err(CannotCross::NotAFunction),
    }
    if is_generic(tcx, def) {
        return Err(CannotCross::Generic);
    }
    if tcx.asyncness(def).is_async() {
        return Err(CannotCross::Async);
    }
    let signature = tcx.instantiate_bound_regions_with_erased(
        tcx.fn_sig(def).instantiate_identity().skip_normalization(),
    );
    let names = tcx.fn_arg_idents(def);
    let params = signature
        .inputs()
        .iter()
        .enumerate()
        .map(|(index, input)| {
            // A parameter that is taken apart, or not named at all, has no name of its own.
            let name = names.get(index).copied().flatten().map_or_else(
                || format!("argument{index}"),
                |ident| ident.name.to_string(),
            );
            match scalar(*input) {
                Some(scalar) => Ok(IslandParam { name, scalar }),
                None => Err(CannotCross::Parameter {
                    name,
                    ty: input.to_string(),
                }),
            }
        })
        .collect::<Result<Vec<IslandParam>, CannotCross>>()?;
    let output = signature.output();
    let output = if output.is_unit() {
        None
    } else {
        Some(scalar(output).ok_or_else(|| CannotCross::Output {
            ty: output.to_string(),
        })?)
    };
    Ok(Candidate {
        signature: IslandSignature { params, output },
        home: home(tcx, def, shared)?,
    })
}
