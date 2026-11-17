//! The provided methods of the iterator traits, which an impl of the program's may write its own
//! of: which a definition is, and the generics the trait declares one with at an impl.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::GenericArgs;
use rustc_span::Symbol;
use rydshift_ir::call::ProvidedLink;
use rydshift_ir::generics::Generics;
use rydshift_ir::provided::ProvidedMethod;
use rydshift_ir::std_item::StdTrait;

use super::Resolver;
use super::paths::std_path;
use super::selection::std_trait_def;

impl Resolver<'_> {
    /// The provided method of an iterator trait the trait's method `def_id` is.
    pub(super) fn provided_method(&self, def_id: DefId) -> Option<ProvidedMethod> {
        let trait_def = self.tcx.trait_of_assoc(def_id)?;
        if self.is_user(trait_def) || !self.tcx.defaultness(def_id).has_value() {
            return None;
        }
        let trait_id = StdTrait::parse(&std_path(self.tcx, trait_def))?;
        ProvidedMethod::of(trait_id, self.tcx.item_name(def_id).as_str())
    }

    /// The definition of `method`, a provided method of an iterator trait.
    pub(super) fn provided_def(&self, method: ProvidedMethod) -> Option<DefId> {
        let trait_def = std_trait_def(self.tcx, method.trait_id())?;
        self.tcx
            .associated_items(trait_def)
            .filter_by_name_unhygienic(Symbol::intern(method.rust_name()))
            .find(|item| item.is_fn())
            .map(|item| item.def_id)
    }

    /// Each provided method `method`'s default reaches, through any other's, as its trait
    /// declares it.
    pub(super) fn provided_links(&self, method: ProvidedMethod) -> Vec<ProvidedLink> {
        let mut links: Vec<ProvidedLink> = Vec::new();
        let mut pending = method.calls().to_vec();
        while let Some(next) = pending.pop() {
            if next == method || links.iter().any(|link| link.method == next) {
                continue;
            }
            let Some(def_id) = self.provided_def(next) else {
                continue;
            };
            links.push(ProvidedLink {
                method: next,
                declared: self.generics(def_id),
            });
            pending.extend(next.calls());
        }
        links
    }

    /// For `function`, an impl's own of a provided method of an iterator trait, the generics the
    /// trait declares that method with at the impl, in the function's own parameters.
    pub(super) fn declared_by_trait(&self, function: DefId) -> Option<Box<Generics>> {
        let tcx = self.tcx;
        let implementation = tcx.impl_of_assoc(function)?;
        let declared = tcx.associated_item(function).trait_item_def_id()?;
        self.provided_method(declared)?;
        let trait_ref = tcx.impl_opt_trait_ref(implementation)?.skip_binder();
        let args = GenericArgs::identity_for_item(tcx, function).rebase_onto(
            tcx,
            implementation,
            trait_ref.args,
        );
        Some(Box::new(self.generics_with(function, declared, args)))
    }
}
