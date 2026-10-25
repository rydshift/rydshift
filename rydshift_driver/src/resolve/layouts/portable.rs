//! The types an item needs the layouts of, written so that the session of a crate that calls it
//! rebuilds them: an item by its key, a parameter by its position.

use rustc_data_structures::fingerprint::Fingerprint;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, FloatTy, GenericArg, GenericArgKind, GenericArgsRef, IntTy, IsRigid, ParamConst, Ty,
    TyCtxt, TyKind, TypingEnv, UintTy,
};
use rustc_span::Symbol;
use rustc_span::def_id::DefPathHash;
use rydshift_ir::link::{ItemKey, PortableArgument, PortableConst, PortableType};
use rydshift_ir::types::{FloatType, IntType};

use super::super::item_key;

/// `ty` as another session rebuilds it.
pub(super) fn portable(tcx: TyCtxt<'_>, ty: Ty<'_>) -> PortableType {
    let boxed = |inner: Ty<'_>| Box::new(portable(tcx, inner));
    match *ty.kind() {
        TyKind::Param(parameter) => PortableType::Parameter {
            index: parameter.index,
            name: parameter.name.to_string(),
        },
        TyKind::Bool => PortableType::Bool,
        TyKind::Char => PortableType::Char,
        TyKind::Str => PortableType::Str,
        TyKind::Never => PortableType::Never,
        TyKind::Int(int) => PortableType::Int(match int {
            IntTy::I8 => IntType::I8,
            IntTy::I16 => IntType::I16,
            IntTy::I32 => IntType::I32,
            IntTy::I64 => IntType::I64,
            IntTy::I128 => IntType::I128,
            IntTy::Isize => IntType::Isize,
        }),
        TyKind::Uint(uint) => PortableType::Int(match uint {
            UintTy::U8 => IntType::U8,
            UintTy::U16 => IntType::U16,
            UintTy::U32 => IntType::U32,
            UintTy::U64 => IntType::U64,
            UintTy::U128 => IntType::U128,
            UintTy::Usize => IntType::Usize,
        }),
        TyKind::Float(FloatTy::F32) => PortableType::Float(FloatType::F32),
        TyKind::Float(FloatTy::F64) => PortableType::Float(FloatType::F64),
        TyKind::Tuple(parts) => {
            PortableType::Tuple(parts.iter().map(|part| portable(tcx, part)).collect())
        }
        TyKind::Array(element, length) => PortableType::Array {
            element: boxed(element),
            length: portable_const(length),
        },
        TyKind::Slice(element) => PortableType::Slice(boxed(element)),
        TyKind::Ref(_, pointee, mutability) => PortableType::Reference {
            mutable: mutability.is_mut(),
            pointee: boxed(pointee),
        },
        TyKind::RawPtr(pointee, mutability) => PortableType::Pointer {
            mutable: mutability.is_mut(),
            pointee: boxed(pointee),
        },
        TyKind::Adt(adt, arguments) => PortableType::Adt {
            item: item_key(tcx, adt.did()),
            arguments: portable_arguments(tcx, arguments),
        },
        TyKind::Alias(_, alias) => match alias.kind.try_to_projection() {
            Some(associated) => PortableType::Projection {
                item: item_key(tcx, associated),
                arguments: portable_arguments(tcx, alias.args),
            },
            None => PortableType::Unportable(ty.to_string()),
        },
        TyKind::Float(_)
        | TyKind::Foreign(_)
        | TyKind::Pat(..)
        | TyKind::FnDef(..)
        | TyKind::FnPtr(..)
        | TyKind::UnsafeBinder(_)
        | TyKind::Dynamic(..)
        | TyKind::Closure(..)
        | TyKind::CoroutineClosure(..)
        | TyKind::Coroutine(..)
        | TyKind::CoroutineWitness(..)
        | TyKind::Bound(..)
        | TyKind::Placeholder(_)
        | TyKind::Infer(_)
        | TyKind::Error(_) => PortableType::Unportable(ty.to_string()),
    }
}

fn portable_arguments(tcx: TyCtxt<'_>, arguments: GenericArgsRef<'_>) -> Vec<PortableArgument> {
    arguments
        .iter()
        .map(|argument| match argument.kind() {
            GenericArgKind::Type(ty) => PortableArgument::Type(portable(tcx, ty)),
            GenericArgKind::Const(constant) => PortableArgument::Const(portable_const(constant)),
            GenericArgKind::Lifetime(_) => PortableArgument::Lifetime,
        })
        .collect()
}

fn portable_const(constant: ty::Const<'_>) -> PortableConst {
    if let ty::ConstKind::Param(parameter) = constant.kind() {
        return PortableConst::Parameter {
            index: parameter.index,
            name: parameter.name.to_string(),
        };
    }
    constant
        .try_to_value()
        .and_then(|value| value.try_to_leaf())
        .map_or_else(
            || PortableConst::Unportable(constant.to_string()),
            |leaf| PortableConst::Value(leaf.to_bits_unchecked()),
        )
}

/// Rebuilds a type another session wrote. Fails with what cannot be rebuilt, as that session
/// wrote it.
pub(super) fn rebuild<'tcx>(tcx: TyCtxt<'tcx>, written: &PortableType) -> Result<Ty<'tcx>, String> {
    let boxed = |inner: &PortableType| rebuild(tcx, inner);
    Ok(match written {
        PortableType::Parameter { index, name } => Ty::new_param(tcx, *index, Symbol::intern(name)),
        PortableType::Bool => tcx.types.bool,
        PortableType::Char => tcx.types.char,
        PortableType::Str => tcx.types.str_,
        PortableType::Never => tcx.types.never,
        PortableType::Int(int) => match int {
            IntType::I8 => tcx.types.i8,
            IntType::I16 => tcx.types.i16,
            IntType::I32 => tcx.types.i32,
            IntType::I64 => tcx.types.i64,
            IntType::I128 => tcx.types.i128,
            IntType::Isize => tcx.types.isize,
            IntType::U8 => tcx.types.u8,
            IntType::U16 => tcx.types.u16,
            IntType::U32 => tcx.types.u32,
            IntType::U64 => tcx.types.u64,
            IntType::U128 => tcx.types.u128,
            IntType::Usize => tcx.types.usize,
        },
        PortableType::Float(FloatType::F32) => tcx.types.f32,
        PortableType::Float(FloatType::F64) => tcx.types.f64,
        PortableType::Tuple(parts) => {
            let parts = parts.iter().map(boxed).collect::<Result<Vec<_>, _>>()?;
            Ty::new_tup(tcx, &parts)
        }
        PortableType::Array { element, length } => Ty::new_array_with_const_len(
            tcx,
            boxed(element)?,
            rebuild_const(tcx, length, tcx.types.usize)?,
        ),
        PortableType::Slice(element) => Ty::new_slice(tcx, boxed(element)?),
        PortableType::Reference { mutable, pointee } => Ty::new_ref(
            tcx,
            tcx.lifetimes.re_erased,
            boxed(pointee)?,
            mutability(*mutable),
        ),
        PortableType::Pointer { mutable, pointee } => {
            Ty::new_ptr(tcx, boxed(pointee)?, mutability(*mutable))
        }
        PortableType::Adt { item, arguments } => {
            let adt = item_of(tcx, *item)?;
            Ty::new_adt(
                tcx,
                tcx.adt_def(adt),
                rebuild_arguments(tcx, adt, arguments)?,
            )
        }
        PortableType::Projection { item, arguments } => {
            let associated = item_of(tcx, *item)?;
            Ty::new_projection_from_args(
                tcx,
                IsRigid::No,
                associated,
                rebuild_arguments(tcx, associated, arguments)?,
            )
        }
        PortableType::Unportable(written) => return Err(written.clone()),
    })
}

fn mutability(mutable: bool) -> ty::Mutability {
    if mutable {
        ty::Mutability::Mut
    } else {
        ty::Mutability::Not
    }
}

fn item_of(tcx: TyCtxt<'_>, key: ItemKey) -> Result<DefId, String> {
    let ItemKey(first, second) = key;
    tcx.def_path_hash_to_def_id(DefPathHash(Fingerprint::new(first, second)))
        .ok_or_else(|| format!("an item of the key {first:016x}{second:016x}"))
}

/// The arguments of `item`: a const argument has the type of the parameter it is given for.
fn rebuild_arguments<'tcx>(
    tcx: TyCtxt<'tcx>,
    item: DefId,
    arguments: &[PortableArgument],
) -> Result<GenericArgsRef<'tcx>, String> {
    let generics = tcx.generics_of(item);
    let rebuilt = arguments
        .iter()
        .enumerate()
        .map(|(index, argument)| -> Result<GenericArg<'tcx>, String> {
            Ok(match argument {
                PortableArgument::Type(ty) => rebuild(tcx, ty)?.into(),
                PortableArgument::Lifetime => tcx.lifetimes.re_erased.into(),
                PortableArgument::Const(constant) => {
                    if index >= generics.count() {
                        return Err(format!("a const argument of `{}`", tcx.def_path_str(item)));
                    }
                    let parameter = generics.param_at(index, tcx);
                    let ty = tcx
                        .type_of(parameter.def_id)
                        .instantiate_identity()
                        .skip_normalization();
                    rebuild_const(tcx, constant, ty)?.into()
                }
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tcx.mk_args(&rebuilt))
}

fn rebuild_const<'tcx>(
    tcx: TyCtxt<'tcx>,
    written: &PortableConst,
    ty: Ty<'tcx>,
) -> Result<ty::Const<'tcx>, String> {
    match written {
        PortableConst::Parameter { index, name } => Ok(ty::Const::new_param(
            tcx,
            ParamConst::new(*index, Symbol::intern(name)),
        )),
        PortableConst::Value(bits) => {
            let size = tcx
                .layout_of(TypingEnv::fully_monomorphized().as_query_input(ty))
                .map_err(|_| format!("a constant of `{ty}`"))?
                .size;
            let scalar = ty::ScalarInt::try_from_uint(*bits, size)
                .ok_or_else(|| format!("the constant {bits} of `{ty}`"))?;
            Ok(ty::Const::new_value(
                tcx,
                ty::ValTree::from_scalar_int(tcx, scalar),
                ty,
            ))
        }
        PortableConst::Unportable(written) => Err(written.clone()),
    }
}
