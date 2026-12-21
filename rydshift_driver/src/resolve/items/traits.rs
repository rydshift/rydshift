//! Trait and impl items.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    Const, ConstKind, GenericArgKind, GenericArgs, GenericArgsRef, GenericParamDefKind, IsRigid,
    ParamConst, Ty, TyCtxt, TyKind, TypingEnv, Unnormalized,
};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, ProjectionEquality, TraitRef};
use rydshift_ir::item::{
    AssociatedConstantDeclaration, AssociatedTypeDeclaration, AssociatedTypeValue, Impl, Trait,
    TraitMethod,
};
use rydshift_ir::std_item::traits::supertrait_projection;
use rydshift_ir::types::StdAssociatedType;

use super::super::Resolver;
use super::super::body::proofs::associated_own::{
    associated_default_proofs, associated_value_proofs,
};
use super::super::body::proofs::bounds::{
    associated_item_bounds, associated_item_projections, trait_bound_proofs,
    trait_record_supertraits,
};
use super::super::body::proofs::copy_parts::copy_impl_parts;
use super::super::body::proofs::fixed::fixed_by_impls;
use super::associated_type_id;
use super::resolve_constant;
use super::resolve_function;
use crate::resolve::selection::std_trait_def;

pub(super) fn resolve_trait(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<Trait> {
    let tcx = resolver.tcx;
    let generics = resolver.generics(def_id.to_def_id());
    let own_trait = resolver.symbol_of(def_id.to_def_id())?;
    // A trait that stands for a protocol has the platform's requirements. Their Rust defaults
    // remain callable by Rust even though an adapter that omits one uses the platform's default.
    let host = match resolver.host_protocol(def_id) {
        Some(None) => return None,
        Some(Some(host)) => Some(host),
        None => None,
    };
    let supertraits = trait_record_supertraits(resolver, def_id);
    let mut methods = Vec::new();
    let mut associated_types = Vec::new();
    let mut associated_constants = Vec::new();
    for associated in tcx.associated_items(def_id).in_definition_order() {
        let Some(local) = associated.def_id.as_local() else {
            continue;
        };
        // Its types name its own parameters as well as the trait's.
        let _member = resolver.enter(associated.def_id);
        match tcx.def_kind(local) {
            // A method set aside that is no island function is the island's: either nothing
            // translated reaches it, or its rejection keeps the trait from being translated. One
            // that is stays a requirement, which impls that take it reach through the island.
            DefKind::AssocFn
                if resolver.is_set_aside(associated.def_id)
                    && resolver.island(associated.def_id).is_none() => {}
            DefKind::AssocFn => {
                let signature = tcx.instantiate_bound_regions_with_erased(
                    tcx.fn_sig(local)
                        .instantiate_identity()
                        .skip_normalization(),
                );
                methods.push(TraitMethod {
                    symbol: resolver.symbol_of(associated.def_id)?,
                    caller: resolver.requirement_caller(associated.def_id),
                    lending: resolver.lending(associated.def_id),
                    generics: resolver.generics(associated.def_id),
                    params: signature
                        .inputs()
                        .iter()
                        .map(|ty| resolver.resolve_type(*ty, tcx.def_span(local)))
                        .collect(),
                    output: resolver.resolve_type(signature.output(), tcx.def_span(local)),
                    default: associated
                        .defaultness(tcx)
                        .has_value()
                        .then(|| resolve_function(resolver, local))
                        .flatten(),
                });
            }
            // What a requirement of a protocol gives as `impl View` is its own opaque type in
            // the platform, which the protocol declares itself.
            DefKind::AssocTy if host.is_some() && associated.is_impl_trait_in_trait() => {}
            DefKind::AssocTy => {
                let own = resolver.generics(associated.def_id);
                associated_types.push(AssociatedTypeDeclaration {
                    id: associated_type_id(resolver, associated.def_id)?,
                    has_own_generics: generic_over_values(tcx, associated.def_id),
                    own_params: own.params,
                    requires_sized_self: tcx.generics_require_sized_self(associated.def_id),
                    bounds: associated_item_bounds(resolver, associated.def_id),
                    own_bounds: own.bounds,
                    own_projections: own.projections,
                    projections: associated_item_projections(resolver, associated.def_id),
                    default: associated.defaultness(tcx).has_value().then(|| {
                        resolver.resolve_type(
                            tcx.type_of(local)
                                .instantiate_identity()
                                .skip_normalization(),
                            tcx.def_span(local),
                        )
                    }),
                });
            }
            DefKind::AssocConst => {
                let ty = resolver.resolve_type(
                    tcx.type_of(local)
                        .instantiate_identity()
                        .skip_normalization(),
                    tcx.def_span(local),
                );
                associated_constants.push(AssociatedConstantDeclaration {
                    symbol: resolver.symbol_of(associated.def_id)?,
                    ty,
                    default: associated
                        .defaultness(tcx)
                        .has_value()
                        .then(|| resolve_constant(resolver, local))
                        .flatten(),
                });
            }
            _ => {}
        }
    }
    Some(Trait {
        symbol: own_trait,
        generics,
        supertraits,
        methods,
        associated_types,
        associated_constants,
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
        dyn_compatible: tcx.is_dyn_compatible(def_id.to_def_id()),
        host,
    })
}

pub(super) fn resolve_impl(resolver: &Resolver<'_>, impl_id: LocalDefId) -> Option<Impl> {
    let tcx = resolver.tcx;
    if resolver.is_set_aside(impl_id.to_def_id()) {
        return None;
    }
    resolver.check_conformance(impl_id);
    if resolver.is_platform_conformance(impl_id.to_def_id())
        || resolver.is_pending_impl(impl_id.to_def_id())
    {
        return None;
    }
    let rust_self_ty = tcx
        .type_of(impl_id)
        .instantiate_identity()
        .skip_normalization();
    let self_ty = resolver.resolve_type(rust_self_ty, tcx.def_span(impl_id));
    let trait_ref = match tcx.impl_opt_trait_ref(impl_id) {
        Some(trait_ref) => Some(resolver.resolve_trait_ref(
            trait_ref.instantiate_identity().skip_normalization(),
            tcx.def_span(impl_id),
        )?),
        None => None,
    };
    let mut functions = Vec::new();
    let mut associated_types = Vec::new();
    let mut associated_constants = Vec::new();
    for associated_id in tcx.associated_item_def_ids(impl_id) {
        let Some(local) = associated_id.as_local() else {
            resolver.error(
                tcx.def_span(*associated_id),
                "rydshift: this associated item is not local",
            );
            continue;
        };
        match tcx.def_kind(local) {
            DefKind::AssocFn => {
                functions.extend(resolve_function(resolver, local));
            }
            DefKind::AssocTy => {
                // Its type names its own parameters as well as the impl's.
                let _member = resolver.enter(*associated_id);
                let item = tcx.associated_item(*associated_id);
                let declaration = item.trait_item_def_id().unwrap_or(*associated_id);
                // A protocol declares the opaque type of a requirement itself.
                if item.is_impl_trait_in_trait()
                    && resolver.conformance_of(tcx.parent(declaration)).is_some()
                {
                    continue;
                }
                if let Some(id) = associated_type_id(resolver, declaration) {
                    associated_types.push(AssociatedTypeValue {
                        id,
                        has_own_generics: generic_over_values(tcx, declaration),
                        own_params: own_params(resolver, local.to_def_id()),
                        ty: resolver.resolve_type(
                            tcx.type_of(local)
                                .instantiate(tcx, GenericArgs::identity_for_item(tcx, local))
                                .skip_normalization(),
                            tcx.def_span(local),
                        ),
                        proofs: associated_value_proofs(
                            resolver,
                            impl_id,
                            declaration,
                            local,
                            tcx.def_span(local),
                        ),
                    });
                }
            }
            DefKind::AssocConst => {
                if let Some(constant) = resolve_constant(resolver, local) {
                    associated_constants.push(constant);
                }
            }
            _ => {}
        }
    }
    // A trait impl only the island runs every method of is one translated code reaches nothing
    // of, as code only an island uses is never translated.
    if resolver.only_the_island_runs(impl_id.to_def_id()) {
        return None;
    }
    if let Some(implemented) = tcx.impl_opt_trait_ref(impl_id) {
        let implemented = implemented.instantiate_identity().skip_normalization();
        for associated in tcx
            .associated_items(implemented.def_id)
            .in_definition_order()
        {
            if tcx.def_kind(associated.def_id) != DefKind::AssocTy
                || !associated.defaultness(tcx).has_value()
            {
                continue;
            }
            let Some(id) = associated_type_id(resolver, associated.def_id) else {
                continue;
            };
            if associated_types.iter().any(|value| value.id == id) {
                continue;
            }
            let span = tcx.def_span(impl_id);
            let Some(args) = default_args(tcx, impl_id, associated.def_id, implemented.args) else {
                resolver.error(
                    span,
                    format!(
                        "rydshift: the parameters of `{}`'s default do not fit past the impl's; this is a bug in rydshift",
                        tcx.def_path_str(associated.def_id)
                    ),
                );
                continue;
            };
            // The default's own parameters follow the impl's.
            let _following = resolver.following(associated.def_id);
            let projection = Ty::new_projection(tcx, IsRigid::No, associated.def_id, args);
            // Projected through the impl, the type's own parameters hold what it declares of them.
            let Ok(concrete) = tcx.try_normalize_erasing_regions(
                resolver.associated_value_env(impl_id, associated.def_id, args),
                Unnormalized::new_wip(projection),
            ) else {
                resolver.error(
                    span,
                    format!(
                        "rydshift: an associated type default did not normalize: `{}` taken by this impl",
                        tcx.def_path_str(associated.def_id)
                    ),
                );
                continue;
            };
            associated_types.push(AssociatedTypeValue {
                id,
                has_own_generics: generic_over_values(tcx, associated.def_id),
                own_params: own_params(resolver, associated.def_id),
                ty: resolver.resolve_type(concrete, span),
                proofs: associated_default_proofs(
                    resolver,
                    impl_id,
                    associated.def_id,
                    args,
                    concrete,
                    span,
                ),
            });
        }
    }
    let copy_parts = copy_impl_parts(
        resolver,
        impl_id.to_def_id(),
        rust_self_ty,
        tcx.def_span(impl_id),
        trait_ref.as_ref(),
    );
    let mut generics = resolver.generics(impl_id.to_def_id());
    generics
        .projections
        .extend(place_equality(resolver, impl_id, trait_ref.as_ref()));
    Some(Impl {
        symbol: resolver.symbol_of(impl_id.to_def_id())?,
        trait_ref,
        self_ty,
        generics,
        functions,
        given: resolver.given_proofs(impl_id),
        associated_types,
        associated_constants,
        copy_parts,
        trait_bounds: trait_bound_proofs(resolver, impl_id),
        fixed: fixed_by_impls(resolver, impl_id),
    })
}

/// What the method of an impl of `DerefMut` or `IndexMut` gives a borrow of, which the impl of
/// its supertrait names: the impl's record is typed by it.
fn place_equality(
    resolver: &Resolver<'_>,
    impl_id: LocalDefId,
    trait_ref: Option<&TraitRef>,
) -> Option<ProjectionEquality> {
    let tcx = resolver.tcx;
    let trait_ref = trait_ref?;
    let TraitId::Std(trait_id) = trait_ref.trait_id else {
        return None;
    };
    let (supertrait, associated) = trait_id.place_supertrait()?;
    // An impl of `Deref` names its `Target` itself.
    if supertrait == trait_id {
        return None;
    }
    let span = tcx.def_span(impl_id);
    let implemented = tcx
        .impl_opt_trait_ref(impl_id)?
        .instantiate_identity()
        .skip_normalization();
    let item = tcx
        .associated_item_def_ids(std_trait_def(tcx, supertrait)?)
        .iter()
        .copied()
        .find(|item| StdAssociatedType::parse(tcx.item_name(*item).as_str()) == Some(associated))?;
    let projection = Ty::new_projection(tcx, IsRigid::No, item, implemented.args);
    let Ok(value) = tcx.try_normalize_erasing_regions(
        TypingEnv::post_analysis(tcx, impl_id),
        Unnormalized::new_wip(projection),
    ) else {
        resolver.error(span, "rydshift: what this impl borrows has no type");
        return None;
    };
    Some(ProjectionEquality {
        projection: supertrait_projection(trait_ref, supertrait, associated),
        value: resolver.resolve_type(value, span),
    })
}

/// The arguments an impl, `impl_id`, takes its trait's default of the associated type
/// `associated` at, where it implements the trait at `implemented`: those, then each of the
/// type's own parameters moved past the impl's own, so that no place names the parameters of both
/// (`Resolver::following`). `None` where the places do not fit in rustc's indices.
fn default_args<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_id: LocalDefId,
    associated: DefId,
    implemented: GenericArgsRef<'tcx>,
) -> Option<GenericArgsRef<'tcx>> {
    let identity = GenericArgs::identity_for_item(tcx, associated);
    let parents = tcx.generics_of(associated).parent_count;
    let past = u32::try_from(tcx.generics_of(impl_id).count()).ok()?;
    let own = identity
        .iter()
        .skip(parents)
        .zip(0_u32..)
        .map(|(argument, place)| {
            let index = past.checked_add(place)?;
            Some(match argument.kind() {
                GenericArgKind::Type(ty) => match ty.kind() {
                    TyKind::Param(param) => Ty::new_param(tcx, index, param.name).into(),
                    _ => argument,
                },
                GenericArgKind::Const(constant) => match constant.kind() {
                    ConstKind::Param(param) => Const::new_param(
                        tcx,
                        ParamConst {
                            index,
                            name: param.name,
                        },
                    )
                    .into(),
                    _ => argument,
                },
                // A layout depends on no lifetime, and the default's are erased where it is read.
                GenericArgKind::Lifetime(_) => tcx.lifetimes.re_erased.into(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(tcx.mk_args_from_iter(implemented.iter().chain(own)))
}

/// The type and const parameters the associated type `def_id` declares itself.
fn own_params(resolver: &Resolver<'_>, def_id: DefId) -> Vec<GenericParam> {
    resolver.generics(def_id).params
}

/// Whether the associated type `def_id` is generic over a type or a constant of its own. One
/// generic only over lifetimes is one type once they are erased.
pub(in crate::resolve) fn generic_over_values(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    tcx.generics_of(def_id)
        .own_params
        .iter()
        .any(|param| match param.kind {
            GenericParamDefKind::Lifetime => false,
            GenericParamDefKind::Type { .. } | GenericParamDefKind::Const { .. } => true,
        })
}
