//! Static dispatch of a call of a trait's method to the impl's method it selects.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Instance, InstanceKind};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SymbolId;

use super::super::body::BodyResolver;
use super::super::host::{AppleItem, HostItem};
use super::super::paths::std_path;
use super::super::selection::revealed;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Whether a call of a method of the function traits, `def_id` at `generic_args`, runs an impl
    /// of the program's: a type of its own that implements the trait, whose method is called as
    /// any other is, handed the value and the tuple of what it takes.
    pub(super) fn calls_program_impl(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> bool {
        self.resolved_trait_method(def_id, generic_args)
            .is_some_and(|(_, target, _)| {
                self.resolver.is_user(target) && self.resolver.tcx.impl_of_assoc(target).is_some()
            })
    }

    /// The impl's method a call of the trait's method `def_id` at `generic_args` statically
    /// dispatches to, where it is one of the program's that is called as it is written.
    pub(super) fn resolved_trait_method(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<(SymbolId, DefId, GenericArgsRef<'tcx>)> {
        let trait_def = self.resolver.tcx.trait_of_assoc(def_id)?;
        let instance = Instance::try_resolve(
            self.resolver.tcx,
            self.typing_env,
            def_id,
            revealed(self.resolver.tcx, generic_args),
        )
        .ok()??;
        let InstanceKind::Item(target) = instance.def else {
            return None;
        };
        if self.resolver.tcx.def_span(target).from_expansion()
            && self
                .resolver
                .tcx
                .trait_of_assoc(target)
                .or_else(|| {
                    self.resolver
                        .tcx
                        .impl_of_assoc(target)
                        .and_then(|impl_id| self.resolver.tcx.impl_opt_trait_ref(impl_id))
                        .map(|trait_ref| trait_ref.skip_binder().def_id)
                })
                .is_some_and(|trait_id| {
                    let path = std_path(self.resolver.tcx, trait_id);
                    matches!(
                        StdTrait::parse(&path),
                        Some(
                            StdTrait::Fmt(FmtTrait::Debug)
                                | StdTrait::Clone
                                | StdTrait::Hash
                                | StdTrait::Default
                        )
                    )
                })
        {
            return None;
        }
        // A requirement of a protocol of the platform's is the platform's own of a type that conforms
        // by the platform's conformance, which the bindings' impl only declares.
        let self_ty = revealed(self.resolver.tcx, generic_args).types().next();
        if self_ty.is_some_and(|self_ty| self.resolver.conforms_on_platform(trait_def, self_ty))
            && !matches!(
                self.resolver.host_item(target),
                Some(HostItem::Apple(AppleItem::Binding(_)))
            )
        {
            return None;
        }
        // The poll of a future of what Swift awaits is the runtime's own, called as the standard
        // library's.
        if self
            .resolver
            .tcx
            .impl_of_assoc(target)
            .is_some_and(|impl_id| self.resolver.is_pending_impl(impl_id))
        {
            return None;
        }
        // An impl's method whose own bounds are proved at the impl where the trait's method
        // declares them of its parameters is called as the trait's: what it takes is the
        // requirement's.
        if self.resolver.is_user(trait_def)
            && target != def_id
            && self.own_records(def_id, generic_args) != self.own_records(target, instance.args)
        {
            return None;
        }
        self.resolver
            .symbol_of(target)
            .map(|symbol| (symbol, target, instance.args))
    }

    /// How many of the bounds `def_id` declares itself take a record at `generic_args`.
    fn own_records(&self, def_id: DefId, generic_args: GenericArgsRef<'tcx>) -> usize {
        let tcx = self.resolver.tcx;
        self.resolver
            .own_elaborated_trait_refs(def_id, generic_args, tcx.def_span(def_id))
            .into_iter()
            .filter(|trait_ref| {
                self.resolver.is_user(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id))
                        .is_some_and(|trait_id| !trait_id.is_marker())
            })
            .count()
    }
}
