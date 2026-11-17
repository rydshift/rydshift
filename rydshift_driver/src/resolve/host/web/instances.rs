//! A place a worker's function becomes a value, or a worker is spawned, written in a generic
//! function and depending on its type parameters: written once for each instance rustc makes of
//! that function, keyed by the identities of the instance's type arguments and the values of its
//! const arguments, which the place reads as the program runs.

use rustc_hir::def_id::DefId;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::{
    self, EarlyBinder, GenericArgs, GenericArgsRef, Ty, TypingEnv, Unnormalized,
};
use rustc_span::Span;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::host::web::workers::InstanceKey;
use rydshift_ir::layout::LayoutSite;

use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The item the body is written in, whose instances a place in it is written for.
    pub(in crate::resolve) fn instanced_owner(&self) -> DefId {
        self.resolver.tcx.typeck_root_def_id(self.owner)
    }

    /// The arguments of each instance rustc makes of `owner`, its own arguments of those of each
    /// function it monomorphizes that is written in it, closures among them.
    pub(in crate::resolve) fn owner_instances(&self, owner: DefId) -> Vec<GenericArgsRef<'tcx>> {
        let tcx = self.resolver.tcx;
        // rustc's monomorphization stops the session at an error already reported, which the
        // build fails of anyway.
        if tcx.dcx().has_errors().is_some() {
            return Vec::new();
        }
        let count = tcx.generics_of(owner).count();
        let mut found: Vec<GenericArgsRef<'tcx>> = Vec::new();
        for unit in tcx.collect_and_partition_mono_items(()).codegen_units {
            for item in unit.items().keys() {
                let MonoItem::Fn(instance) = item else {
                    continue;
                };
                if tcx.typeck_root_def_id(instance.def_id()) != owner {
                    continue;
                }
                let Some(own) = instance.args.get(..count) else {
                    continue;
                };
                let own = tcx.mk_args(own);
                if !found.contains(&own) {
                    found.push(own);
                }
            }
        }
        found
    }

    /// `ty`, written in `owner`, at the instance of it `arguments` make.
    pub(in crate::resolve) fn at_instance(
        &self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
    ) -> Ty<'tcx> {
        let tcx = self.resolver.tcx;
        let instantiated = EarlyBinder::bind(tcx, ty)
            .instantiate(tcx, arguments)
            .skip_normalization();
        tcx.try_normalize_erasing_regions(
            TypingEnv::fully_monomorphized(),
            Unnormalized::new_wip(instantiated),
        )
        .unwrap_or(instantiated)
    }

    /// What picks an instance of `owner` as the program runs: the layouts of its type
    /// parameters, whose identities the place reads, and its const parameters.
    pub(in crate::resolve) fn instance_keyed_by(
        &self,
        owner: DefId,
        span: Span,
    ) -> (LayoutSite, Vec<GenericParamId>) {
        let tcx = self.resolver.tcx;
        let identity = GenericArgs::identity_for_item(tcx, owner);
        let types: Vec<Ty<'tcx>> = identity.types().collect();
        let consts = identity
            .consts()
            .filter_map(|constant| match constant.kind() {
                ty::ConstKind::Param(parameter) => Some(GenericParamId {
                    index: parameter.index,
                    name: parameter.name.to_string(),
                    is_self: false,
                }),
                _ => None,
            })
            .collect();
        let site = self
            .resolver
            .layout_site(self.owner, span, DemandKind::Standard(types));
        (site, consts)
    }

    /// The key of the instance `arguments` make.
    pub(in crate::resolve) fn instance_key(
        &self,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> InstanceKey {
        let tcx = self.resolver.tcx;
        InstanceKey {
            types: arguments
                .types()
                .map(|ty| TypeIdentity(tcx.type_id_hash(ty).as_u128()))
                .collect(),
            consts: self.resolver.const_arguments(arguments, span),
        }
    }
}
