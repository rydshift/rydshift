//! The types an item needs the layouts of, written so that the session of a crate that calls it
//! rebuilds them: an item by its key, a parameter by its position.

mod binders;
pub(super) mod rebuilt;

use rustc_middle::ty::{
    self, FloatTy, GenericArgKind, GenericArgsRef, IntTy, Ty, TyCtxt, TyKind, UintTy,
};
use rydshift_ir::link::{
    PortableArgument, PortableConst, PortableExistentialPredicate, PortableTerm, PortableType,
};
use rydshift_ir::types::{FloatType, IntType};

use super::super::item_key;
use binders::{portable_bound_regions, portable_region};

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
