//! The island values a forwarded method hands the program: one for each type parameter of its
//! own, and one for each reference to a trait object it takes, which the program holds as an
//! island value of a type parameter standing for the object.

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{self, Clause, Ty, TyCtxt};
use rustc_span::Symbol;
use rydshift_ir::island::classification::refusals::UnproxiedMethod;

use super::super::super::Crosser;
use super::super::methods::{Numbered, method_args};
use super::{family, is_values_module};

/// A type parameter of a forwarded method's own, and the island value a value of it is handed to
/// the program as.
pub(in crate::resolve) struct OwnParameter<'tcx> {
    /// The parameter, or the trait object a reference of an input refers to.
    pub(in crate::resolve) ty: Ty<'tcx>,
    /// The parameter as the method names it, or the object as the export writes it.
    pub(in crate::resolve) parameter: String,
    /// The name of the island value's type.
    pub(in crate::resolve) written: String,
    /// The module of island values it is written in (`homes.rs`).
    pub(in crate::resolve) values: String,
    /// The slot types its family names, in order.
    pub(in crate::resolve) mentioned: Vec<Ty<'tcx>>,
    /// The other own type parameters its family names, in order.
    pub(in crate::resolve) siblings: Vec<Ty<'tcx>>,
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// The island value of each type parameter of `method`'s own, at `own`, which `clauses`
    /// bound, then of each trait object a reference among `inputs` refers to, written by
    /// `written`, each family kept with the crate's, or why one has none. `home` bounds the
    /// function whose slots the arguments name.
    pub(in crate::resolve) fn island_values(
        &self,
        method: DefId,
        own: &[ty::GenericArg<'tcx>],
        clauses: &[Clause<'tcx>],
        home: &[Clause<'tcx>],
        inputs: &[Ty<'tcx>],
        written: impl Fn(Ty<'tcx>) -> String,
    ) -> Result<Vec<OwnParameter<'tcx>>, UnproxiedMethod> {
        let tcx = self.tcx();
        let mut found = Vec::new();
        for (parameter, argument) in tcx.generics_of(method).own_params.iter().zip(own) {
            match parameter.kind {
                ty::GenericParamDefKind::Lifetime => {}
                ty::GenericParamDefKind::Const { .. } => {
                    return Err(UnproxiedMethod::Constant {
                        name: parameter.name.to_string(),
                    });
                }
                ty::GenericParamDefKind::Type { .. } => {
                    let Some(ty) = argument.as_type() else {
                        continue;
                    };
                    let family = family(tcx, method, ty, clauses, home)?;
                    let written = family.root().to_owned();
                    let mentioned = family.mentioned.clone();
                    let siblings = family.siblings.iter().map(|sibling| sibling.ty).collect();
                    let values = self.resolver.island_values.borrow_mut().found(
                        self.resolver,
                        family,
                        self.finding,
                    )?;
                    found.push(OwnParameter {
                        ty,
                        parameter: parameter.name.to_string(),
                        written,
                        values,
                        mentioned,
                        siblings,
                    });
                }
            }
        }
        for object in objects(tcx, method, inputs) {
            let family = family(tcx, method, object.parameter, &object.clauses, home)?;
            let root = family.root().to_owned();
            let mentioned = family.mentioned.clone();
            let siblings = family.siblings.iter().map(|sibling| sibling.ty).collect();
            let values = self
                .resolver
                .island_values
                .borrow_mut()
                .found(self.resolver, family, self.finding)?;
            found.push(OwnParameter {
                ty: object.object,
                parameter: written(object.lasting(tcx)),
                written: root,
                values,
                mentioned,
                siblings,
            });
        }
        Ok(found)
    }
}

/// A reference to a trait object a method takes, and the type parameter standing for the
/// object, which the program holds as an island value.
pub(in crate::resolve) struct Object<'tcx> {
    /// The place of the input among the method's.
    input: usize,
    object: Ty<'tcx>,
    parameter: Ty<'tcx>,
    /// What the object's traits require of the parameter.
    clauses: Vec<Clause<'tcx>>,
}

impl<'tcx> Object<'tcx> {
    /// The object with no lifetime but `'static`, as a type argument names it.
    fn lasting(&self, tcx: TyCtxt<'tcx>) -> Ty<'tcx> {
        match self.object.kind() {
            ty::Dynamic(predicates, _) => Ty::new_dynamic(tcx, predicates, tcx.lifetimes.re_static),
            _ => self.object,
        }
    }
}

/// Each reference to a trait object among `inputs`, the inputs of `method`.
fn objects<'tcx>(tcx: TyCtxt<'tcx>, method: DefId, inputs: &[Ty<'tcx>]) -> Vec<Object<'tcx>> {
    let base = tcx.generics_of(method).count();
    inputs
        .iter()
        .enumerate()
        .filter_map(|(input, ty)| {
            let ty::Ref(_, object, _) = ty.kind() else {
                return None;
            };
            let ty::Dynamic(predicates, _) = object.kind() else {
                return None;
            };
            // Past every parameter the method has, as no type it names is.
            let index = u32::try_from(base.saturating_add(input)).ok()?;
            let parameter = Ty::new_param(
                tcx,
                index,
                Symbol::intern(&format!("__RydshiftObject{input}")),
            );
            let clauses = predicates
                .iter()
                .map(|predicate| predicate.with_self_ty(tcx, parameter))
                .collect();
            Some(Object {
                input,
                object: *object,
                parameter,
                clauses,
            })
        })
        .collect()
}

/// The arguments a forwarded call of `method` instantiates its own generics at, after
/// `trait_args`: each lifetime erased, and each type parameter at the island value its
/// family names, the clauses of `method` settled by `settle` bounding it; or nothing where one
/// has no island value the crate was analysed with. `home` bounds the function whose slots
/// `trait_args` name.
pub(in crate::resolve) fn forwarded_arguments<'tcx>(
    tcx: TyCtxt<'tcx>,
    method: DefId,
    trait_args: ty::GenericArgsRef<'tcx>,
    home: &[Clause<'tcx>],
    settle: impl Fn(Clause<'tcx>) -> Clause<'tcx>,
) -> Option<Vec<ty::GenericArg<'tcx>>> {
    // The method's own parameters numbered as the classification numbers them, which tells a
    // slot's type a bound names from another of the method's own.
    let trait_ref = ty::TraitRef::new_from_args(tcx, tcx.parent(method), trait_args);
    let (arguments, _) = method_args(tcx, method, trait_ref, Numbered::Proxy);
    let clauses: Vec<Clause<'tcx>> = tcx
        .clauses_of(method)
        .instantiate_own(tcx, arguments)
        .map(|(clause, _)| settle(clause.skip_normalization()))
        .collect();
    let mut own = Vec::new();
    for parameter in &tcx.generics_of(method).own_params {
        match parameter.kind {
            ty::GenericParamDefKind::Lifetime => own.push(tcx.lifetimes.re_erased.into()),
            ty::GenericParamDefKind::Const { .. } => return None,
            ty::GenericParamDefKind::Type { .. } => {
                let ty = arguments
                    .get(usize::try_from(parameter.index).ok()?)?
                    .as_type()?;
                let found = family(tcx, method, ty, &clauses, home).ok()?;
                let adt = island_value_adt(tcx, found.root())?;
                let lifetimes = found
                    .lifetimes
                    .iter()
                    .map(|_| ty::GenericArg::from(tcx.lifetimes.re_erased));
                let mentioned = found
                    .mentioned
                    .iter()
                    .map(|slot| ty::GenericArg::from(*slot));
                own.push(
                    Ty::new_adt(
                        tcx,
                        tcx.adt_def(adt),
                        tcx.mk_args_from_iter(lifetimes.chain(mentioned)),
                    )
                    .into(),
                );
            }
        }
    }
    Some(own)
}

/// The struct the driver wrote for the island value called `name`.
fn island_value_adt(tcx: TyCtxt<'_>, name: &str) -> Option<DefId> {
    tcx.hir_crate_items(())
        .definitions()
        .find(|def| {
            tcx.def_kind(*def) == rustc_hir::def::DefKind::Struct
                && tcx.item_name(def.to_def_id()).as_str() == name
                && tcx
                    .opt_local_parent(*def)
                    .is_some_and(|parent| is_values_module(tcx, parent))
        })
        .map(LocalDefId::to_def_id)
}

/// The island value the program holds each trait object a reference among `inputs`, the inputs
/// of `method`, refers to as, by the input's place; or nothing where one has no island value
/// the crate was analysed with, `home` bounding the function whose slots they name.
pub(in crate::resolve) fn forwarded_objects<'tcx>(
    tcx: TyCtxt<'tcx>,
    method: DefId,
    inputs: &[Ty<'tcx>],
    home: &[Clause<'tcx>],
) -> Option<Vec<(usize, Ty<'tcx>)>> {
    objects(tcx, method, inputs)
        .into_iter()
        .map(|object| {
            let found = family(tcx, method, object.parameter, &object.clauses, home).ok()?;
            let adt = island_value_adt(tcx, found.root())?;
            let lifetimes = found
                .lifetimes
                .iter()
                .map(|_| ty::GenericArg::from(tcx.lifetimes.re_erased));
            Some((
                object.input,
                Ty::new_adt(tcx, tcx.adt_def(adt), tcx.mk_args_from_iter(lifetimes)),
            ))
        })
        .collect()
}
