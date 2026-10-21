//! Trait and impl items.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;

use super::super::Resolver;
use super::super::body::proofs::bounds::{
    associated_item_bounds, associated_value_proofs, trait_bound_proofs, trait_record_supertraits,
};
use super::super::body::proofs::copy_impl_parts;
use super::associated_type_id;
use super::resolve_constant;
use super::resolve_function;
use crate::ir::item::{
    AssociatedConstantDeclaration, AssociatedTypeDeclaration, AssociatedTypeValue, Impl, Trait,
    TraitMethod,
};

pub(super) fn resolve_trait(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<Trait> {
    let tcx = resolver.tcx;
    let generics = resolver.generics(def_id.to_def_id());
    let own_trait = resolver.symbol_of(def_id.to_def_id())?;
    let supertraits = trait_record_supertraits(resolver, def_id);
    let mut methods = Vec::new();
    let mut associated_types = Vec::new();
    let mut associated_constants = Vec::new();
    for associated in tcx.associated_items(def_id).in_definition_order() {
        let Some(local) = associated.def_id.as_local() else {
            continue;
        };
        match tcx.def_kind(local) {
            DefKind::AssocFn => {
                let signature = tcx.instantiate_bound_regions_with_erased(
                    tcx.fn_sig(local)
                        .instantiate_identity()
                        .skip_normalization(),
                );
                methods.push(TraitMethod {
                    symbol: resolver.symbol_of(associated.def_id)?,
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
            DefKind::AssocTy => associated_types.push(AssociatedTypeDeclaration {
                id: associated_type_id(resolver, associated.def_id)?,
                bounds: associated_item_bounds(resolver, associated.def_id),
                default: associated.defaultness(tcx).has_value().then(|| {
                    resolver.resolve_type(
                        tcx.type_of(local)
                            .instantiate_identity()
                            .skip_normalization(),
                        tcx.def_span(local),
                    )
                }),
            }),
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
    })
}

pub(super) fn resolve_impl(resolver: &Resolver<'_>, impl_id: LocalDefId) -> Option<Impl> {
    let tcx = resolver.tcx;
    if resolver.is_set_aside(impl_id.to_def_id()) {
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
                if let Some(function) = resolve_function(resolver, local) {
                    functions.push(function);
                }
            }
            DefKind::AssocTy => {
                let item = tcx.associated_item(*associated_id);
                let declaration = item.trait_item_def_id().unwrap_or(*associated_id);
                if let Some(id) = associated_type_id(resolver, declaration) {
                    associated_types.push(AssociatedTypeValue {
                        id,
                        ty: resolver.resolve_type(
                            tcx.type_of(local)
                                .instantiate_identity()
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
    let trait_consts = tcx
        .impl_opt_trait_ref(impl_id)
        .map(|trait_ref| {
            resolver.const_arguments(
                trait_ref.instantiate_identity().skip_normalization().args,
                tcx.def_span(impl_id),
            )
        })
        .unwrap_or_default();
    let copy_parts = copy_impl_parts(
        resolver,
        impl_id.to_def_id(),
        rust_self_ty,
        tcx.def_span(impl_id),
        trait_ref.as_ref(),
    );
    Some(Impl {
        symbol: resolver.symbol_of(impl_id.to_def_id())?,
        trait_ref,
        self_ty,
        generics: resolver.generics(impl_id.to_def_id()),
        functions,
        associated_types,
        associated_constants,
        copy_parts,
        trait_bounds: trait_bound_proofs(resolver, impl_id),
        trait_consts,
    })
}
