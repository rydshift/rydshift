//! A method's signature as the island value's impl and its island function write it: its own
//! generics, its `where` clause, and each type with every island value written by its type.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericParamDefKind, Ty, TyCtxt};
use rydshift_ir::island::classification::proxies::Arguments;
use rydshift_ir::island::classification::refusals::UnproxiedMethod;

use super::super::clauses::impl_arguments;
use super::super::methods::{Numbered, method_args, split_binder, split_tuple};
use super::super::{clauses_written, printed};
use super::Family;

/// A method's signature as the island value's impl writes it.
pub(in crate::resolve) struct Signature<'tcx> {
    /// What it answers, with each island value as its family names it.
    pub(in crate::resolve) output_ty: Ty<'tcx>,
    /// The lifetimes its trait's bound for every lifetime binds, which the impl declares.
    pub(in crate::resolve) bound: Vec<String>,
    pub(in crate::resolve) generics: Vec<String>,
    pub(in crate::resolve) where_clause: Vec<String>,
    /// What the function whose call gave the island value asks of each slot type its family
    /// names, which the island function asks of its proxies of them.
    pub(in crate::resolve) mention_where: Vec<String>,
    pub(in crate::resolve) inputs: Vec<String>,
    /// Each input as the island function takes it: a reference to a trait object as a
    /// reference to a type parameter of `object_generics`, which the program's object
    /// instantiates and the island's proxy of it fills, and each argument of a tuple of them
    /// on its own, as `tupled` takes them apart.
    pub(in crate::resolve) function_inputs: Vec<String>,
    /// Where it takes its arguments as one tuple, the pattern that takes the tuple apart into
    /// the island function's arguments past the receiver, `argument0` on.
    pub(in crate::resolve) tupled: Option<String>,
    pub(in crate::resolve) object_generics: Vec<String>,
    pub(in crate::resolve) output: String,
    pub(in crate::resolve) unsafety: bool,
    /// Whether it takes its arguments as one tuple, as a function trait's method does.
    pub(in crate::resolve) arguments: Arguments,
    /// Each of its own type and const parameters, in order, as a turbofish names it, where it
    /// has no `impl Trait` in an argument's place.
    pub(in crate::resolve) turbofish: Option<Vec<String>>,
}

/// The signature of `method` of `trait_ref`, whose `Self` is an island value of `family`, with
/// each island value written by its type, `bound` the lifetimes `trait_ref` names that a bound
/// for every lifetime binds.
pub(in crate::resolve) fn signature<'tcx>(
    tcx: TyCtxt<'tcx>,
    family: &Family<'tcx>,
    trait_ref: ty::TraitRef<'tcx>,
    method: DefId,
    bound: &[String],
) -> Result<Signature<'tcx>, UnproxiedMethod> {
    if tcx.asyncness(method).is_async() {
        return Err(UnproxiedMethod::Async);
    }
    let (arguments, mut lifetimes) = method_args(tcx, method, trait_ref, Numbered::IslandValue);
    let own: Vec<ty::GenericArg<'tcx>> = arguments.iter().skip(trait_ref.args.len()).collect();
    let sig = tcx
        .fn_sig(method)
        .instantiate(tcx, arguments)
        .skip_normalization();
    let whole = family.writing(
        tcx,
        sig.map_bound(|sig| Ty::new_tup(tcx, sig.inputs_and_output)),
    );
    let (late, written) = split_binder(&printed(whole));
    lifetimes.extend(late);
    let mut types = split_tuple(&written);
    let output = types.pop().unwrap_or_else(|| "()".to_owned());
    let mut object_generics = Vec::new();
    let rust_call = sig.skip_binder().abi() == rustc_abi::ExternAbi::RustCall;
    let mut taken: Vec<(String, Ty<'tcx>)> = types
        .iter()
        .cloned()
        .zip(sig.skip_binder().inputs().iter().copied())
        .collect();
    // A function trait's arguments, one tuple, are each an argument of the island function, so
    // that each crosses as itself.
    let tupled = match taken.pop() {
        Some((written, ty)) if rust_call => {
            let mut parts = Vec::new();
            let pattern = flattened(ty, &written, taken.len().saturating_sub(1), &mut parts)
                .ok_or_else(|| UnproxiedMethod::Unreadable {
                    what: written.clone(),
                })?;
            taken.extend(parts);
            Some(pattern)
        }
        Some(last) => {
            taken.push(last);
            None
        }
        None => None,
    };
    let function_inputs = taken
        .iter()
        .enumerate()
        .map(|(index, (written, ty))| match ty.kind() {
            ty::Ref(_, pointee, _) if matches!(pointee.kind(), ty::Dynamic(..)) => {
                let (reference, bound) =
                    object(written).ok_or_else(|| UnproxiedMethod::Unreadable {
                        what: written.clone(),
                    })?;
                let name = format!("__RydshiftObject{index}");
                object_generics.push(format!(
                    "{name}: ?crate::__rydshift_extern_core::marker::Sized + {bound}"
                ));
                Ok(format!("{reference}{name}"))
            }
            _ => Ok(written.clone()),
        })
        .collect::<Result<Vec<_>, UnproxiedMethod>>()?;
    let clauses: Vec<ty::Clause<'tcx>> = tcx
        .clauses_of(method)
        .instantiate_own(tcx, arguments)
        .map(|(clause, _)| clause.skip_normalization())
        .collect();
    let (own_written, turbofish) = own_generics(tcx, method, &own, &clauses);
    let mut generics = lifetimes;
    generics.extend(own_written);
    let written_clauses: Vec<ty::Clause<'tcx>> = clauses
        .iter()
        .map(|clause| family.writing(tcx, *clause))
        .collect();
    let (impls, left) = impl_arguments(tcx, method, &own, written_clauses)
        .map_err(|what| UnproxiedMethod::Unreadable { what })?;
    let left: Vec<ty::Clause<'tcx>> = left
        .into_iter()
        .filter(|clause| !stated_by_generics(tcx, *clause))
        .collect();
    let where_clause = clauses_written(tcx, &left)
        .map_err(|what| UnproxiedMethod::Unreadable { what })?
        .iter()
        .map(|clause| impls.written(clause))
        .collect();
    let types: Vec<String> = types.iter().map(|ty| impls.written(ty)).collect();
    let function_inputs: Vec<String> = function_inputs.iter().map(|ty| impls.written(ty)).collect();
    let output_ty = tcx.instantiate_bound_regions_with_erased(sig).output();
    Ok(Signature {
        output_ty,
        bound: bound.to_vec(),
        generics,
        where_clause,
        mention_where: family.mention_where(tcx),
        inputs: types,
        function_inputs,
        tupled,
        object_generics,
        output,
        unsafety: !sig.safety().is_safe(),
        arguments: if rust_call {
            Arguments::Tupled
        } else {
            Arguments::Separate
        },
        turbofish,
    })
}

/// Each argument `ty`, written as `written`, holds, a tuple taken apart into its parts, pushed
/// onto `parts`, and the pattern that takes it apart into arguments numbered from `first`.
fn flattened<'tcx>(
    ty: Ty<'tcx>,
    written: &str,
    first: usize,
    parts: &mut Vec<(String, Ty<'tcx>)>,
) -> Option<String> {
    let ty::Tuple(fields) = ty.kind() else {
        let index = first.saturating_add(parts.len());
        parts.push((written.to_owned(), ty));
        return Some(format!("argument{index}"));
    };
    let written_parts = split_tuple(written);
    if written_parts.len() != fields.len() {
        return None;
    }
    let patterns = fields
        .iter()
        .zip(&written_parts)
        .map(|(field, written)| flattened(field, written, first, parts))
        .collect::<Option<Vec<String>>>()?;
    Some(format!(
        "({})",
        patterns
            .iter()
            .map(|pattern| format!("{pattern}, "))
            .collect::<String>()
    ))
}

/// The type and const parameters of `method`'s own, at `own`, each as its generics declare
/// it, a type one `?Sized` where `clauses` do not require it to be sized, and as a turbofish
/// names them, where none is an `impl Trait` in an argument's place.
pub(in crate::resolve) fn own_generics<'tcx>(
    tcx: TyCtxt<'tcx>,
    method: DefId,
    own: &[ty::GenericArg<'tcx>],
    clauses: &[ty::Clause<'tcx>],
) -> (Vec<String>, Option<Vec<String>>) {
    let mut generics = Vec::new();
    let mut turbofish = Some(Vec::new());
    for (parameter, argument) in tcx.generics_of(method).own_params.iter().zip(own) {
        let name = parameter.name.to_string();
        match parameter.kind {
            GenericParamDefKind::Lifetime => {}
            GenericParamDefKind::Type { synthetic, .. } => {
                if synthetic {
                    turbofish = None;
                    continue;
                }
                let Some(param) = argument.as_type() else {
                    continue;
                };
                let sized = clauses.iter().any(|clause| {
                    clause.as_trait_clause().is_some_and(|predicate| {
                        predicate.self_ty().skip_binder() == param
                            && tcx.is_lang_item(predicate.def_id(), LangItem::Sized)
                    })
                });
                generics.push(if sized {
                    name.clone()
                } else {
                    format!("{name}: ?Sized")
                });
                if let Some(names) = &mut turbofish {
                    names.push(name);
                }
            }
            GenericParamDefKind::Const { .. } => {
                let ty = tcx
                    .type_of(parameter.def_id)
                    .instantiate_identity()
                    .skip_normalization();
                generics.push(format!("const {name}: {}", printed(ty)));
                if let Some(names) = &mut turbofish {
                    names.push(name);
                }
            }
        }
    }
    (generics, turbofish)
}

/// Whether the generics state `clause`, not the `where` clause: how sized a type is, which
/// they say otherwise and `?Sized` implies, or the type of a const parameter.
pub(in crate::resolve) fn stated_by_generics(tcx: TyCtxt<'_>, clause: ty::Clause<'_>) -> bool {
    match clause.kind().skip_binder() {
        ty::ClauseKind::Trait(predicate) => {
            [LangItem::Sized, LangItem::MetaSized, LangItem::PointeeSized]
                .into_iter()
                .any(|item| tcx.is_lang_item(predicate.def_id(), item))
        }
        ty::ClauseKind::ConstArgHasType(..) => true,
        ty::ClauseKind::Projection(_)
        | ty::ClauseKind::RegionOutlives(_)
        | ty::ClauseKind::TypeOutlives(_)
        | ty::ClauseKind::WellFormed(_)
        | ty::ClauseKind::ConstEvaluatable(_)
        | ty::ClauseKind::HostEffect(_)
        | ty::ClauseKind::UnstableFeature(_) => false,
    }
}

/// A reference to a trait object as it is written, split into the reference, its lifetime and
/// mutability with it, and the object's traits as a bound writes them.
pub(in crate::resolve) fn object(written: &str) -> Option<(String, String)> {
    let rest = written.strip_prefix('&')?;
    let mut reference = String::from("&");
    let rest = match rest.strip_prefix('\'') {
        Some(named) => {
            let (lifetime, after) = named.split_once(' ')?;
            reference.push_str(&format!("'{lifetime} "));
            after
        }
        None => rest,
    };
    let rest = match rest.strip_prefix("mut ") {
        Some(after) => {
            reference.push_str("mut ");
            after
        }
        None => rest,
    };
    let object = rest
        .strip_prefix('(')
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(rest);
    let bound = object.strip_prefix("dyn ")?;
    Some((reference, bound.to_owned()))
}
