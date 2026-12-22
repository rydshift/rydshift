//! The module the code of island values is written in. It is the crate's root, unless what the
//! code names is private to a module the root is outside of: rustc refuses any item outside such
//! a module whose header or bounds name what is private to it, so the code is written into the
//! deepest of those modules, inside all the others, which sees all of it.

use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LocalDefId};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeSuperVisitable, TypeVisitable, TypeVisitor};
use rydshift_ir::island::classification::refusals::UnproxiedMethod;
use rydshift_ir::island::shim::values::values_path;

use super::super::path_named;
use super::Family;
use super::visible::Visible;
use crate::resolve::Resolver;

/// The module of island values of `home`, as code anywhere `home` is seen names it: the root's
/// where it is none.
pub(in crate::resolve) fn values_of(tcx: TyCtxt<'_>, home: Option<LocalDefId>) -> String {
    match home {
        None => values_path("crate"),
        Some(module) => values_path(&path_named(tcx, module.to_def_id())),
    }
}

/// The module the exports of the island functions of the module of island values of `home` are
/// written in, as code anywhere `home` is seen names it: inside the root's, and beside another's,
/// as what is written into the crate's source goes at the end of a module of it.
pub(in crate::resolve) fn exports_of(tcx: TyCtxt<'_>, home: Option<LocalDefId>) -> String {
    match home {
        None => values_path("crate"),
        Some(module) => path_named(tcx, module.to_def_id()),
    }
}

/// How many modules `module` is inside.
fn depth(tcx: TyCtxt<'_>, module: LocalDefId) -> usize {
    std::iter::successors(tcx.opt_local_parent(module), |parent| {
        tcx.opt_local_parent(*parent)
    })
    .count()
}

/// The deeper of two homes. Everything one piece of code names is seen where that code is, so
/// every module it names private things of is around that place, and one of any two is inside
/// the other.
pub(in crate::resolve) fn deeper(
    tcx: TyCtxt<'_>,
    one: Option<LocalDefId>,
    other: Option<LocalDefId>,
) -> Option<LocalDefId> {
    match (one, other) {
        (Some(one), Some(other)) => Some(if depth(tcx, other) > depth(tcx, one) {
            other
        } else {
            one
        }),
        (one, None) => one,
        (None, other) => other,
    }
}

/// The module code naming `def`, which the root cannot name, is written in: the deepest module
/// that `def`, or a module around it, is private to.
fn scope(tcx: TyCtxt<'_>, def: DefId) -> Option<LocalDefId> {
    let local = def.as_local()?;
    let restricted = |item: LocalDefId| match tcx.visibility(item) {
        ty::Visibility::Restricted(module) => module
            .as_local()
            .map(|module| module.to_local_def_id())
            .filter(|module| *module != CRATE_DEF_ID),
        ty::Visibility::Public => None,
    };
    let mut home = restricted(local);
    let mut module = tcx.parent_module_from_def_id(local).to_local_def_id();
    while module != CRATE_DEF_ID {
        home = deeper(tcx, home, restricted(module));
        module = tcx.parent_module_from_def_id(module).to_local_def_id();
    }
    home
}

/// Finds the home of what a value names.
struct Homing<'visible, 'tcx> {
    tcx: TyCtxt<'tcx>,
    root: &'visible Visible,
    home: Option<LocalDefId>,
}

impl Homing<'_, '_> {
    fn named(&mut self, def: DefId) {
        if !self.root.nameable(self.tcx, def) {
            self.home = deeper(self.tcx, self.home, scope(self.tcx, def));
        }
    }
}

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for Homing<'_, 'tcx> {
    fn visit_ty(&mut self, ty: Ty<'tcx>) {
        match ty.kind() {
            ty::Adt(adt, _) => self.named(adt.did()),
            ty::Foreign(def) => self.named(*def),
            ty::Dynamic(predicates, ..) => {
                for predicate in *predicates {
                    match predicate.skip_binder() {
                        ty::ExistentialPredicate::Trait(trait_ref) => self.named(trait_ref.def_id),
                        ty::ExistentialPredicate::Projection(projection) => {
                            self.named(projection.def_id);
                        }
                        ty::ExistentialPredicate::AutoTrait(def) => self.named(def),
                    }
                }
            }
            ty::Alias(_, alias) => {
                if let Some(item) = alias.kind.try_to_projection()
                    && let Some(trait_def) = self.tcx.trait_of_assoc(item)
                {
                    self.named(trait_def);
                }
            }
            _ => {}
        }
        ty.super_visit_with(self);
    }
}

/// The home of code that names `value` and the items `defs`, as `root` tells what the root can
/// name.
pub(in crate::resolve) fn home_of<'tcx>(
    tcx: TyCtxt<'tcx>,
    root: &Visible,
    value: impl TypeVisitable<TyCtxt<'tcx>>,
    defs: impl IntoIterator<Item = DefId>,
) -> Option<LocalDefId> {
    let mut homing = Homing {
        tcx,
        root,
        home: None,
    };
    value.visit_with(&mut homing);
    for def in defs {
        homing.named(def);
    }
    homing.home
}

impl<'tcx> Family<'tcx> {
    /// Gives the family, and each sibling's in turn, its home: where its traits, what they are
    /// at, what its bounds fix and its methods' signatures are named, and its siblings are.
    pub(in crate::resolve) fn homed(&mut self, tcx: TyCtxt<'tcx>, root: &Visible) {
        let mut home = None;
        for sibling in &mut self.siblings {
            sibling.family.homed(tcx, root);
            home = deeper(tcx, home, sibling.family.home);
        }
        for node in &self.nodes {
            for bound in &node.traits {
                let trait_def = bound.def_id();
                let signatures: Vec<_> = tcx
                    .associated_items(trait_def)
                    .in_definition_order()
                    .filter(|item| matches!(item.kind, ty::AssocKind::Fn { .. }))
                    .map(|item| {
                        tcx.fn_sig(item.def_id)
                            .instantiate_identity()
                            .skip_normalization()
                    })
                    .collect();
                let fixed: Vec<Ty<'tcx>> = node.fixed.values().copied().collect();
                let named = home_of(
                    tcx,
                    root,
                    (bound.skip_binder().args, fixed, signatures),
                    [trait_def],
                );
                home = deeper(tcx, home, named);
            }
        }
        self.home = home;
    }
}

impl<'tcx> Resolver<'tcx> {
    /// Gives `family` its home.
    pub(in crate::resolve) fn home(
        &self,
        family: &mut Family<'tcx>,
    ) -> Result<(), UnproxiedMethod> {
        let mut values = self.island_values.borrow_mut();
        let root = values.visible.get_or_insert_with(|| Visible::of(self.tcx));
        family.homed(self.tcx, root);
        match family.home {
            Some(home) => values.writable(self.tcx, home),
            None => Ok(()),
        }
    }

    /// The home of code that names `value` and the items `defs`.
    pub(in crate::resolve) fn home_of(
        &self,
        value: impl TypeVisitable<TyCtxt<'tcx>>,
        defs: impl IntoIterator<Item = DefId>,
    ) -> Option<LocalDefId> {
        let mut values = self.island_values.borrow_mut();
        let root = values.visible.get_or_insert_with(|| Visible::of(self.tcx));
        home_of(self.tcx, root, value, defs)
    }
}
