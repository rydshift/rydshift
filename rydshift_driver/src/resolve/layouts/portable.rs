//! The types an item needs the layouts of, written so that the session of a crate that calls it
//! rebuilds them: an item by its key, a parameter by its position.

mod binders;

use rustc_data_structures::fingerprint::Fingerprint;
use rustc_hir::Safety;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, FloatTy, GenericArg, GenericArgKind, GenericArgsRef, IntTy, IsRigid, ParamConst, Ty,
    TyCtxt, TyKind, TypingEnv, UintTy,
};
use rustc_span::Symbol;
use rustc_span::def_id::DefPathHash;
use rydshift_ir::link::{
    ItemKey, PortableArgument, PortableConst, PortableExistentialPredicate, PortableTerm,
    PortableType,
};
use rydshift_ir::types::{FloatType, IntType};

use super::super::item_key;
use binders::{portable_bound_regions, portable_region, rebuild_bound_regions, rebuild_region};

/// `ty` as another session rebuilds it.
pub(super) fn portable<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> PortableType {
    let boxed = |inner: Ty<'tcx>| Box::new(portable(tcx, inner));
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
        TyKind::Ref(region, pointee, mutability) => PortableType::Reference {
            mutable: mutability.is_mut(),
            region: portable_region(tcx, region),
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
        TyKind::Alias(_, alias) => {
            match (alias.kind.try_to_projection(), alias.kind.try_to_opaque()) {
                (Some(associated), _) => PortableType::Projection {
                    item: item_key(tcx, associated),
                    arguments: portable_arguments(tcx, alias.args),
                },
                (None, Some(opaque)) => PortableType::Opaque {
                    item: item_key(tcx, opaque),
                    arguments: portable_arguments(tcx, alias.args),
                },
                (None, None) => PortableType::Unportable(ty.to_string()),
            }
        }
        TyKind::Dynamic(predicates, _) => PortableType::Dynamic(
            predicates
                .iter()
                .map(|predicate| {
                    let bound_regions = portable_bound_regions(tcx, predicate.bound_vars().iter());
                    let predicate = predicate.skip_binder();
                    match predicate {
                        ty::ExistentialPredicate::Trait(trait_ref) => {
                            PortableExistentialPredicate::Trait {
                                item: item_key(tcx, trait_ref.def_id),
                                arguments: portable_arguments(tcx, trait_ref.args),
                                bound_regions,
                            }
                        }
                        ty::ExistentialPredicate::Projection(projection) => {
                            PortableExistentialPredicate::Projection {
                                item: item_key(tcx, projection.def_id),
                                arguments: portable_arguments(tcx, projection.args),
                                term: match projection.term.kind() {
                                    ty::TermKind::Ty(ty) => PortableTerm::Type(portable(tcx, ty)),
                                    ty::TermKind::Const(constant) => {
                                        PortableTerm::Const(portable_const(constant))
                                    }
                                },
                                bound_regions,
                            }
                        }
                        ty::ExistentialPredicate::AutoTrait(def_id) => {
                            PortableExistentialPredicate::AutoTrait(item_key(tcx, def_id))
                        }
                    }
                })
                .collect(),
        ),
        TyKind::FnPtr(signature, header) => {
            let signature = signature.with(header);
            let bound_regions = portable_bound_regions(tcx, signature.bound_vars().iter());
            let signature = signature.skip_binder();
            PortableType::FunctionPointer {
                inputs_and_output: signature
                    .inputs_and_output
                    .iter()
                    .map(|part| portable(tcx, part))
                    .collect(),
                abi: signature.abi().as_packed(),
                safe: signature.safety().is_safe(),
                c_variadic: signature.c_variadic(),
                splatted: signature.splatted(),
                bound_regions,
            }
        }
        TyKind::FnDef(def_id, arguments) => {
            let bound_regions = portable_bound_regions(tcx, arguments.bound_vars().iter());
            PortableType::FunctionDef {
                item: item_key(tcx, def_id),
                arguments: portable_arguments(tcx, arguments.skip_binder()),
                bound_regions,
            }
        }
        TyKind::Closure(def_id, arguments) => PortableType::Closure {
            item: item_key(tcx, def_id),
            arguments: portable_arguments(tcx, arguments),
        },
        TyKind::CoroutineClosure(def_id, arguments) => PortableType::CoroutineClosure {
            item: item_key(tcx, def_id),
            arguments: portable_arguments(tcx, arguments),
        },
        TyKind::Coroutine(def_id, arguments) => PortableType::Coroutine {
            item: item_key(tcx, def_id),
            arguments: portable_arguments(tcx, arguments),
        },
        TyKind::CoroutineWitness(def_id, arguments) => PortableType::CoroutineWitness {
            item: item_key(tcx, def_id),
            arguments: portable_arguments(tcx, arguments),
        },
        TyKind::Float(_)
        | TyKind::Foreign(_)
        | TyKind::Pat(..)
        | TyKind::UnsafeBinder(_)
        | TyKind::Bound(..)
        | TyKind::Placeholder(_)
        | TyKind::Infer(_)
        | TyKind::Error(_) => PortableType::Unportable(ty.to_string()),
    }
}

fn portable_arguments<'tcx>(
    tcx: TyCtxt<'tcx>,
    arguments: GenericArgsRef<'tcx>,
) -> Vec<PortableArgument> {
    arguments
        .iter()
        .map(|argument| match argument.kind() {
            GenericArgKind::Type(ty) => PortableArgument::Type(portable(tcx, ty)),
            GenericArgKind::Const(constant) => PortableArgument::Const(portable_const(constant)),
            GenericArgKind::Lifetime(region) => {
                PortableArgument::Lifetime(portable_region(tcx, region))
            }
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
        PortableType::Reference {
            mutable,
            region,
            pointee,
        } => Ty::new_ref(
            tcx,
            rebuild_region(tcx, region)?,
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
        PortableType::Opaque { item, arguments } => {
            let opaque = item_of(tcx, *item)?;
            Ty::new_opaque(
                tcx,
                IsRigid::No,
                opaque,
                rebuild_arguments(tcx, opaque, arguments)?,
            )
        }
        PortableType::Dynamic(predicates) => {
            let predicates = predicates
                .iter()
                .map(|predicate| rebuild_existential(tcx, predicate))
                .collect::<Result<Vec<_>, _>>()?;
            Ty::new_dynamic(
                tcx,
                tcx.mk_poly_existential_predicates(&predicates),
                tcx.lifetimes.re_erased,
            )
        }
        PortableType::FunctionPointer {
            inputs_and_output,
            abi,
            safe,
            c_variadic,
            splatted,
            bound_regions,
        } => {
            let parts = inputs_and_output
                .iter()
                .map(|part| rebuild(tcx, part))
                .collect::<Result<Vec<_>, _>>()?;
            let Some(abi) = rustc_abi::ExternAbi::ALL_VARIANTS
                .iter()
                .copied()
                .find(|known| known.as_packed() == *abi)
            else {
                return Err(format!("function ABI {abi}"));
            };
            let safety = if *safe { Safety::Safe } else { Safety::Unsafe };
            let kind = ty::FnSigKind::new(abi, safety, *c_variadic, *splatted, parts.len())
                .map_err(|error| format!("function signature: {error:?}"))?;
            let signature = ty::FnSig {
                inputs_and_output: tcx.mk_type_list(&parts),
                fn_sig_kind: kind,
            };
            let variables = rebuild_bound_regions(tcx, bound_regions)?;
            Ty::new_fn_ptr(
                tcx,
                ty::Binder::bind_with_vars(signature, tcx.mk_bound_variable_kinds(&variables)),
            )
        }
        PortableType::FunctionDef {
            item,
            arguments,
            bound_regions,
        } => {
            let def_id = item_of(tcx, *item)?;
            let arguments = rebuild_arguments(tcx, def_id, arguments)?;
            let variables = rebuild_bound_regions(tcx, bound_regions)?;
            Ty::new_fn_def(
                tcx,
                def_id,
                ty::Binder::bind_with_vars(arguments, tcx.mk_bound_variable_kinds(&variables)),
            )
        }
        PortableType::Closure { item, arguments } => {
            let def_id = item_of(tcx, *item)?;
            Ty::new_closure(tcx, def_id, rebuild_arguments(tcx, def_id, arguments)?)
        }
        PortableType::CoroutineClosure { item, arguments } => {
            let def_id = item_of(tcx, *item)?;
            Ty::new_coroutine_closure(tcx, def_id, rebuild_arguments(tcx, def_id, arguments)?)
        }
        PortableType::Coroutine { item, arguments } => {
            let def_id = item_of(tcx, *item)?;
            Ty::new_coroutine(tcx, def_id, rebuild_arguments(tcx, def_id, arguments)?)
        }
        PortableType::CoroutineWitness { item, arguments } => {
            let def_id = item_of(tcx, *item)?;
            Ty::new_coroutine_witness(tcx, def_id, rebuild_arguments(tcx, def_id, arguments)?)
        }
        PortableType::Unportable(written) => return Err(written.clone()),
    })
}

fn rebuild_existential<'tcx>(
    tcx: TyCtxt<'tcx>,
    written: &PortableExistentialPredicate,
) -> Result<ty::PolyExistentialPredicate<'tcx>, String> {
    let predicate = match written {
        PortableExistentialPredicate::Trait {
            item,
            arguments,
            bound_regions: _,
        } => {
            let def_id = item_of(tcx, *item)?;
            ty::ExistentialPredicate::Trait(ty::ExistentialTraitRef::new_from_args(
                tcx,
                def_id,
                rebuild_existential_arguments(tcx, def_id, arguments)?,
            ))
        }
        PortableExistentialPredicate::Projection {
            item,
            arguments,
            term,
            bound_regions: _,
        } => {
            let def_id = item_of(tcx, *item)?;
            let term = match term {
                PortableTerm::Type(ty) => rebuild(tcx, ty)?.into(),
                PortableTerm::Const(constant) => {
                    let ty = tcx
                        .type_of(def_id)
                        .instantiate_identity()
                        .skip_normalization();
                    rebuild_const(tcx, constant, ty)?.into()
                }
            };
            ty::ExistentialPredicate::Projection(ty::ExistentialProjection::new_from_args(
                tcx,
                def_id,
                rebuild_existential_arguments(tcx, def_id, arguments)?,
                term,
            ))
        }
        PortableExistentialPredicate::AutoTrait(item) => {
            ty::ExistentialPredicate::AutoTrait(item_of(tcx, *item)?)
        }
    };
    let variables = match written {
        PortableExistentialPredicate::Trait { bound_regions, .. }
        | PortableExistentialPredicate::Projection { bound_regions, .. } => {
            rebuild_bound_regions(tcx, bound_regions)?
        }
        PortableExistentialPredicate::AutoTrait(_) => Vec::new(),
    };
    Ok(ty::Binder::bind_with_vars(
        predicate,
        tcx.mk_bound_variable_kinds(&variables),
    ))
}

fn rebuild_existential_arguments<'tcx>(
    tcx: TyCtxt<'tcx>,
    item: DefId,
    arguments: &[PortableArgument],
) -> Result<GenericArgsRef<'tcx>, String> {
    rebuild_arguments_from(tcx, item, arguments, 1)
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
    rebuild_arguments_from(tcx, item, arguments, 0)
}

fn rebuild_arguments_from<'tcx>(
    tcx: TyCtxt<'tcx>,
    item: DefId,
    arguments: &[PortableArgument],
    offset: usize,
) -> Result<GenericArgsRef<'tcx>, String> {
    let generics = tcx.generics_of(item);
    let rebuilt = arguments
        .iter()
        .enumerate()
        .map(|(index, argument)| -> Result<GenericArg<'tcx>, String> {
            let Some(index) = index.checked_add(offset) else {
                return Err(format!(
                    "too many arguments of `{}`",
                    tcx.def_path_str(item)
                ));
            };
            Ok(match argument {
                PortableArgument::Type(ty) => rebuild(tcx, ty)?.into(),
                PortableArgument::Lifetime(region) => rebuild_region(tcx, region)?.into(),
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
