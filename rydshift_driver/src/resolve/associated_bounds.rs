//! What a trait requires of each of its associated types, where it is implemented: a record of the
//! trait holds those of each. A generic associated type's bounds hold of its own parameters, which
//! the environment each is proved in declares.

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{
    Const, ConstKind, GenericParamDefKind, ParamConst, ParamEnv, TraitRef, Ty, TyCtxt, TyKind,
    TypeSuperVisitable, TypeVisitable, TypeVisitor, TypingEnv,
};
use rustc_type_ir::elaborate::elaborate;

use super::Resolver;

/// A bound, and the environment it is proved in.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Bounded<'tcx> {
    pub(super) bound: TraitRef<'tcx>,
    pub(super) env: TypingEnv<'tcx>,
}

impl<'tcx> Bounded<'tcx> {
    /// The bound in `root` and what its environment declares beside it of the parameters the bound
    /// names, so a bound that requires itself is met as itself.
    pub(super) fn within(self, tcx: TyCtxt<'tcx>, root: TypingEnv<'tcx>) -> Bounded<'tcx> {
        if self.env == root {
            return self;
        }
        let mut named = named_parameters(root.param_env);
        named.extend(named_parameters(self.bound));
        let declared = self
            .env
            .param_env
            .caller_bounds()
            .filter(|clause| named_parameters(*clause).is_subset(&named));
        Bounded {
            bound: self.bound,
            env: TypingEnv::new(ParamEnv::new(tcx, declared), root.typing_mode()),
        }
    }
}

impl<'tcx> Resolver<'tcx> {
    /// What the trait of `implemented` requires of each of its associated types.
    pub(super) fn associated_bounds(&self, implemented: Bounded<'tcx>) -> Vec<Bounded<'tcx>> {
        let tcx = self.tcx;
        let Bounded { bound, env } = implemented;
        let mut required = Vec::new();
        for item in tcx
            .associated_items(bound.def_id)
            .in_definition_order()
            .filter(|item| tcx.def_kind(item.def_id) == DefKind::AssocTy)
        {
            let generic = tcx
                .generics_of(item.def_id)
                .own_params
                .iter()
                .any(|param| !matches!(param.kind, GenericParamDefKind::Lifetime));
            // The type's own parameters stand for themselves, at places no parameter here has.
            let taken = if generic {
                let mut taken = named_parameters(env.param_env);
                taken.extend(named_parameters(bound));
                taken
            } else {
                FxHashSet::default()
            };
            let mut free = (0..u32::MAX).filter(|place| !taken.contains(place));
            let args = bound.args.extend_to(tcx, item.def_id, |param, _| {
                if matches!(param.kind, GenericParamDefKind::Lifetime) {
                    return tcx.lifetimes.re_erased.into();
                }
                let place = free.next().unwrap_or(param.index);
                match param.kind {
                    GenericParamDefKind::Const { .. } => {
                        Const::new_param(tcx, ParamConst::new(place, param.name)).into()
                    }
                    GenericParamDefKind::Type { .. } | GenericParamDefKind::Lifetime => {
                        Ty::new_param(tcx, place, param.name).into()
                    }
                }
            });
            let env = if generic {
                let declared = self
                    .own_clauses(item.def_id, args)
                    .into_iter()
                    .map(|(clause, _span)| clause);
                TypingEnv::new(
                    ParamEnv::new(
                        tcx,
                        env.param_env
                            .caller_bounds()
                            .chain(elaborate(tcx, declared)),
                    ),
                    env.typing_mode(),
                )
            } else {
                env
            };
            required.extend(
                tcx.explicit_item_bounds(item.def_id)
                    .iter_instantiated_copied(tcx, args)
                    .filter_map(|bound| bound.skip_normalization().0.as_trait_clause())
                    .map(|bound| Bounded {
                        bound: tcx.instantiate_bound_regions_with_erased(bound).trait_ref,
                        env,
                    }),
            );
        }
        required
    }
}

/// The places of the type and const parameters `value` names.
fn named_parameters<'tcx>(value: impl TypeVisitable<TyCtxt<'tcx>>) -> FxHashSet<u32> {
    let mut named = Parameters(FxHashSet::default());
    value.visit_with(&mut named);
    named.0
}

struct Parameters(FxHashSet<u32>);

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for Parameters {
    type Result = ();

    fn visit_ty(&mut self, ty: Ty<'tcx>) {
        if let TyKind::Param(parameter) = ty.kind() {
            self.0.insert(parameter.index);
        }
        ty.super_visit_with(self);
    }

    fn visit_const(&mut self, constant: Const<'tcx>) {
        if let ConstKind::Param(parameter) = constant.kind() {
            self.0.insert(parameter.index);
        }
        constant.super_visit_with(self);
    }
}
