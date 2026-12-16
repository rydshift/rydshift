//! The host proxies of a generic function the program calls: each of its slots, a type parameter
//! or an associated type a bound leaves to the program's impl, stands for a value of the
//! program's, and its proxy implements each trait the slot's bounds require, their supertraits
//! among them, by calling the program's own implementation (`docs/whitepaper/generic-islands.md`).
//! What no proxy can implement is refused at the parameter the slot belongs to.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::print::{PrintTraitRefExt, with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{
    self, AssocItem, AssocKind, AssocTypeData, EarlyBinder, GenericArgsRef, GenericParamDefKind,
    ImplTraitInTraitData,
    PolyTraitRef, Region, Ty, TyCtxt, TypeFoldable, TypeSuperVisitable, TypeVisitable, TypeVisitor,
};
use rustc_span::Symbol;
use rustc_type_ir::elaborate::supertraits;
use rydshift_ir::island::classification::homes::Safety;
use rydshift_ir::island::classification::proxies::{Implemented, Proxies, ProxyImpl, ProxySlot};
use rydshift_ir::island::classification::refusals::{CannotCross, Unproxied, UnproxiedMethod};

use super::{Crosser, Walked};
use crate::resolve::paths::in_standard_library;

pub(in crate::resolve) mod adapters;
mod answers;
mod clauses;
mod methods;
pub(in crate::resolve) mod slots;
mod unparenthesised;
pub(in crate::resolve) mod values;

use clauses::clauses_written;
use methods::{Forwarding, Implementing};
use slots::{Slots, slots};

/// Whether a type names one of the function's type or const parameters.
struct Names<'parameters> {
    indices: &'parameters [u32],
}

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for Names<'_> {
    type Result = std::ops::ControlFlow<()>;

    fn visit_ty(&mut self, ty: Ty<'tcx>) -> Self::Result {
        match ty.kind() {
            ty::Param(parameter) if self.indices.contains(&parameter.index) => {
                std::ops::ControlFlow::Break(())
            }
            _ => ty.super_visit_with(self),
        }
    }

    fn visit_const(&mut self, constant: ty::Const<'tcx>) -> Self::Result {
        match constant.kind() {
            ty::ConstKind::Param(parameter) if self.indices.contains(&parameter.index) => {
                std::ops::ControlFlow::Break(())
            }
            _ => constant.super_visit_with(self),
        }
    }
}

/// Whether `value` names any of the parameters `indices` holds.
pub(super) fn names<'tcx>(value: impl TypeVisitable<TyCtxt<'tcx>>, indices: &[u32]) -> bool {
    value.visit_with(&mut Names { indices }).is_break()
}

/// `value` printed as Rust names it from anywhere in the crate.
pub(super) fn printed(value: impl std::fmt::Display) -> String {
    let written = with_no_trimmed_paths!(with_crate_prefix!(value.to_string()));
    unparenthesised::unparenthesised(&unparenthesised::aliased_atomics(&written))
}

/// The method whose `impl Trait` return `item` is, the associated type rustc gives a trait for
/// it, which has no name and no impl writes; none for every other item.
pub(in crate::resolve) fn opaque_return(item: &AssocItem) -> Option<DefId> {
    match item.kind {
        AssocKind::Type {
            data: AssocTypeData::Rpitit(ImplTraitInTraitData::Trait { fn_def_id, .. }),
        }
        | AssocKind::Type {
            data: AssocTypeData::Rpitit(ImplTraitInTraitData::Impl { fn_def_id }),
        } => Some(fn_def_id),
        AssocKind::Type {
            data: AssocTypeData::Normal(_),
        }
        | AssocKind::Const { .. }
        | AssocKind::Fn { .. } => None,
    }
}

/// Why no proxy implements `trait_name`, whose `method` returns an `impl Trait`.
pub(super) fn opaque_refused(tcx: TyCtxt<'_>, trait_name: &str, method: DefId) -> Unproxied {
    Unproxied::Method {
        trait_name: trait_name.to_owned(),
        name: tcx.item_name(method).to_string(),
        why: Box::new(UnproxiedMethod::Opaque),
    }
}

/// The path of the definition `def` as Rust names it from anywhere in the crate.
pub(super) fn path_named(tcx: TyCtxt<'_>, def: DefId) -> String {
    with_no_trimmed_paths!(with_crate_prefix!(tcx.def_path_str(def)))
}

/// Whether `method` does nothing in every impl and rustc warns against overriding it, as
/// `Eq::assert_receiver_is_total_eq`, so the default is exactly any override.
pub(super) fn idle(tcx: TyCtxt<'_>, method: DefId) -> bool {
    tcx.is_diagnostic_item(rustc_span::sym::assert_receiver_is_total_eq, method)
}

/// Whether a provided method is left to its trait's default for a type of the other side: it is
/// unstable, or its signature or bounds name what is, under a feature `enabled` does not enable,
/// or a bound only const code states. No type of a crate without the feature overrides it, and
/// the standard library's own overrides compute what the default computes.
pub(super) fn names_unstable(
    tcx: TyCtxt<'_>,
    method: DefId,
    enabled: impl Fn(Symbol) -> bool,
) -> bool {
    let unstable = |def: DefId| {
        tcx.lookup_stability(def)
            .is_some_and(|stability| stability.is_unstable() && !enabled(stability.feature))
    };
    if unstable(method) {
        return true;
    }
    // What a type names: its type, the associated type and trait it projects, an object's traits.
    let named = |ty: ty::Ty<'_>| -> bool {
        ty.walk()
            .filter_map(|part| part.as_type())
            .any(|part| match part.kind() {
                ty::Adt(adt, _) => unstable(adt.did()),
                ty::Alias(_, alias) => alias.kind.try_to_projection().is_some_and(|associated| {
                    unstable(associated) || unstable(tcx.parent(associated))
                }),
                ty::Dynamic(predicates, _) => predicates
                    .principal_def_id()
                    .into_iter()
                    .chain(predicates.auto_traits())
                    .any(unstable),
                _ => false,
            })
    };
    let signature = tcx
        .fn_sig(method)
        .instantiate_identity()
        .skip_normalization();
    if signature.skip_binder().inputs_and_output.iter().any(named) {
        return true;
    }
    let identity = ty::GenericArgs::identity_for_item(tcx, method);
    tcx.clauses_of(method)
        .instantiate_own(tcx, identity)
        .any(
            |(clause, _)| match clause.skip_normalization().kind().skip_binder() {
                ty::ClauseKind::Trait(predicate) => {
                    unstable(predicate.def_id()) || predicate.trait_ref.args.types().any(named)
                }
                ty::ClauseKind::Projection(predicate) => {
                    unstable(predicate.def_id())
                        || predicate.projection_term.args.types().any(named)
                        || predicate.term.as_type().is_some_and(named)
                }
                ty::ClauseKind::HostEffect(_) => true,
                ty::ClauseKind::RegionOutlives(_)
                | ty::ClauseKind::TypeOutlives(_)
                | ty::ClauseKind::ConstArgHasType(..)
                | ty::ClauseKind::WellFormed(_)
                | ty::ClauseKind::ConstEvaluatable(_)
                | ty::ClauseKind::UnstableFeature(_) => false,
            },
        )
}

/// Whether `output`, what a provided method of the trait `trait_def` answers, is a type of the
/// trait's crate, holding `self_ty`, that code outside that crate cannot build, as
/// `Iterator::map` gives a `Map<Self, F>` only `core` makes: no override returns another. The
/// standard library's crates are one here, as `Read` of `alloc` gives a `Take` of `core`. A public
/// field behind a feature the crate does not enable is hidden, as `Take`'s are, kept for `std`.
pub(super) fn unbuildable_answer<'tcx>(
    tcx: TyCtxt<'tcx>,
    trait_def: DefId,
    output: Ty<'tcx>,
    self_ty: Ty<'tcx>,
) -> bool {
    matches!(output.kind(), ty::Adt(adt, adt_args)
        if (adt.did().krate == trait_def.krate
                || (in_standard_library(tcx, adt.did().krate)
                    && in_standard_library(tcx, trait_def.krate)))
            && adt.all_fields().any(|field| {
                !tcx.visibility(field.did).is_public()
                    || tcx.lookup_stability(field.did).is_some_and(|stability| {
                        stability.is_unstable() && !tcx.features().enabled(stability.feature)
                    })
            })
            && adt_args.types().any(|argument| argument == self_ty))
}

/// What the name of each lifetime a binder binds starts with, as proxies and island values
/// write it.
const BOUND_PREFIX: &str = "'__rydshiftb";

/// What the name of each lifetime an island value's impl takes from a bound for every lifetime
/// starts with: the impl's island functions declare them beside where clauses that bind their own.
const IMPL_PREFIX: &str = "'__rydshifti";

/// What `binder` holds with each lifetime it binds an early parameter named for its place, and
/// those names, or nothing where it binds a type or a constant, which no `for<>` writes.
pub(super) fn bound_lifetimes_named<'tcx, T: TypeFoldable<TyCtxt<'tcx>>>(
    tcx: TyCtxt<'tcx>,
    binder: ty::Binder<'tcx, T>,
) -> Option<(Vec<String>, T)> {
    lifetimes_named(tcx, binder, BOUND_PREFIX)
}

/// As `bound_lifetimes_named`, for the lifetimes an island value's impl declares.
pub(super) fn impl_lifetimes_named<'tcx, T: TypeFoldable<TyCtxt<'tcx>>>(
    tcx: TyCtxt<'tcx>,
    binder: ty::Binder<'tcx, T>,
) -> Option<(Vec<String>, T)> {
    lifetimes_named(tcx, binder, IMPL_PREFIX)
}

fn lifetimes_named<'tcx, T: TypeFoldable<TyCtxt<'tcx>>>(
    tcx: TyCtxt<'tcx>,
    binder: ty::Binder<'tcx, T>,
    prefix: &str,
) -> Option<(Vec<String>, T)> {
    let mut bound = Vec::new();
    for variable in binder.bound_vars() {
        match variable {
            ty::BoundVariableKind::Region(_) => bound.push(format!("{prefix}{}", bound.len())),
            ty::BoundVariableKind::Ty(_) | ty::BoundVariableKind::Const => return None,
        }
    }
    let value = tcx.instantiate_bound_regions_uncached(binder, |region| {
        let index = region.var.as_u32();
        Region::new_early_param(
            tcx,
            ty::EarlyParamRegion {
                index,
                name: Symbol::intern(&format!("{prefix}{index}")),
            },
        )
    });
    Some((bound, value))
}

/// Whether `region` is a lifetime a binder binds, as `bound_lifetimes_named` names it.
pub(super) fn is_bound_lifetime(region: Region<'_>) -> bool {
    matches!(region.kind(), ty::ReEarlyParam(parameter) if parameter.name.as_str().starts_with(BOUND_PREFIX))
}

/// The type parameters of `def`, the impl's first, each by rustc's index and the name it is
/// written by, where it is not an `impl Trait` in an argument's place.
pub(super) type Declared = Vec<(u32, Option<String>)>;

/// The type parameters of `def`, or why one of them has no proxy: a constant has none, but
/// where `at` is an instance at the function's constants, which gives each its value.
pub(super) fn declared(
    tcx: TyCtxt<'_>,
    def: LocalDefId,
    at: Option<GenericArgsRef<'_>>,
) -> Result<Declared, CannotCross> {
    let mut declared = Vec::new();
    let mut generics = Some(tcx.generics_of(def));
    let mut chain = Vec::new();
    while let Some(current) = generics {
        chain.push(current);
        generics = current.parent.map(|parent| tcx.generics_of(parent));
    }
    for current in chain.into_iter().rev() {
        for parameter in &current.own_params {
            match parameter.kind {
                GenericParamDefKind::Lifetime => {}
                GenericParamDefKind::Const { .. } if at.is_some() => {}
                GenericParamDefKind::Const { .. } => {
                    return Err(CannotCross::Unproxied {
                        parameter: parameter.name.to_string(),
                        why: Box::new(Unproxied::Const),
                    });
                }
                GenericParamDefKind::Type { synthetic, .. } => declared.push((
                    parameter.index,
                    (!synthetic).then(|| parameter.name.to_string()),
                )),
            }
        }
    }
    Ok(declared)
}

/// The name a refusal gives the parameter rustc indexes as `index`.
pub(super) fn named(declared: &Declared, index: u32) -> String {
    declared
        .iter()
        .find(|(known, _)| *known == index)
        .and_then(|(_, name)| name.clone())
        .unwrap_or_else(|| "impl Trait".to_owned())
}

/// Each trait a proxy or an island value bound by `traits` implements, their supertraits among
/// them, each once, or why it cannot implement one. A marker the compiler implements itself needs
/// no impl.
pub(super) fn proxied_traits<'tcx>(
    tcx: TyCtxt<'tcx>,
    traits: &[PolyTraitRef<'tcx>],
) -> Result<Vec<PolyTraitRef<'tcx>>, Unproxied> {
    let mut seen: Vec<PolyTraitRef<'tcx>> = Vec::new();
    for bound in traits {
        for required in supertraits(tcx, *bound) {
            if !seen.contains(&required) && implemented(tcx, required.def_id())? {
                seen.push(required);
            }
        }
    }
    Ok(seen)
}

/// Whether a proxy or an island value implements the trait `def` with an impl of its own, or why
/// it cannot: a marker the compiler implements itself needs none, and `Copy` is written as the
/// marker it is, as copies are of one entry.
pub(super) fn implemented(tcx: TyCtxt<'_>, def: DefId) -> Result<bool, Unproxied> {
    let trait_name = path_named(tcx, def);
    let definition = tcx.trait_def(def);
    if tcx.trait_is_auto(def)
        || [
            LangItem::Copy,
            LangItem::Sized,
            LangItem::MetaSized,
            LangItem::PointeeSized,
        ]
        .into_iter()
        .any(|item| tcx.is_lang_item(def, item))
    {
        return Ok(false);
    }
    // `Fn`, `FnMut` and `FnOnce` are implemented as any trait, by calling the other side's
    // function; an async one answers through a future it names by a generic associated type, or
    // of its own that no proxy can be.
    if definition.paren_sugar && !tcx.is_fn_trait(def) {
        return Err(Unproxied::FunctionTrait { trait_name });
    }
    if definition.deny_explicit_impl {
        return Err(Unproxied::Builtin { trait_name });
    }
    Ok(true)
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// The slots of `def`, at `at` where that is an instance at its constants, and the proxy of
    /// each, or why one of them has none.
    pub(super) fn proxy_slots(
        &mut self,
        def: LocalDefId,
        at: Option<GenericArgsRef<'tcx>>,
        walked: &mut Walked,
    ) -> Result<(Slots<'tcx>, Proxies), CannotCross> {
        let tcx = self.tcx();
        let found = slots(tcx, def, at)?;
        let methods = found.methods(tcx);
        let mut index = 0_u32;
        let mut proxied = Vec::new();
        for place in 0..found.slots.len() {
            let mut forwarding = Forwarding {
                slots: &found,
                place,
                methods: &methods,
                index: &mut index,
                walked,
            };
            let implementations = self
                .implementations(&mut forwarding)
                .map_err(|why| found.refused(place, why))?;
            proxied.push(ProxySlot {
                copied: found.slots.get(place).is_some_and(|slot| slot.copied),
                implementations,
            });
        }
        let named = found.slots.iter().flat_map(|slot| {
            let bounds = slot
                .traits
                .iter()
                .chain(slot.others.iter().map(|other| &other.trait_ref))
                .flat_map(|bound| bound.skip_binder().args.types());
            let fixed = slot
                .fixed
                .values()
                .chain(slot.others.iter().flat_map(|other| other.fixed.values()))
                .copied();
            bounds.chain(fixed)
        });
        let proxies = Proxies {
            lifetimes: found.lifetime_names(),
            visibility: values::named::written_visibility(tcx, named),
            slots: proxied,
            mentions: values::mention_slots(tcx, def, &found),
        };
        Ok((found, proxies))
    }

    /// The impls of the proxy of the slot at `forwarding.place`: one for each trait its bounds
    /// require, supertraits among them, each once.
    fn implementations(
        &mut self,
        forwarding: &mut Forwarding<'_, 'tcx>,
    ) -> Result<Vec<ProxyImpl>, Unproxied> {
        let tcx = self.tcx();
        let Some(slot) = forwarding.slots.slots.get(forwarding.place) else {
            return Ok(Vec::new());
        };
        let mut implementations = Vec::new();
        for required in &slot.traits {
            let def = required.def_id();
            let trait_name = path_named(tcx, def);
            let trait_ref = forwarding
                .slots
                .settle(tcx, tcx.instantiate_bound_regions_with_erased(*required));
            let trait_path = printed(
                forwarding
                    .slots
                    .writing(tcx, trait_ref)
                    .print_only_trait_path(),
            );
            let (associated, methods) = self.forwarded(
                &trait_name,
                (*required, trait_ref),
                Implementing::Proxy,
                forwarding,
            )?;
            implementations.push(ProxyImpl {
                trait_path,
                implemented: Implemented::Proxy,
                safety: match tcx.trait_def(def).safety {
                    rustc_hir::Safety::Safe => Safety::Safe,
                    rustc_hir::Safety::Unsafe => Safety::Unsafe,
                },
                associated,
                methods,
            });
        }
        for other in &slot.others {
            let def = other.trait_ref.def_id();
            let trait_name = path_named(tcx, def);
            let trait_ref = forwarding.slots.settle(
                tcx,
                tcx.instantiate_bound_regions_with_erased(other.trait_ref),
            );
            let written = forwarding.slots.writing(tcx, trait_ref);
            let implementing = Implementing::Type {
                fixed: &other.fixed,
            };
            let (associated, methods) = self.forwarded(
                &trait_name,
                (other.trait_ref, trait_ref),
                implementing,
                forwarding,
            )?;
            implementations.push(ProxyImpl {
                trait_path: printed(written.print_only_trait_path()),
                implemented: Implemented::Type {
                    ty: printed(written.self_ty()),
                },
                safety: match tcx.trait_def(def).safety {
                    rustc_hir::Safety::Safe => Safety::Safe,
                    rustc_hir::Safety::Unsafe => Safety::Unsafe,
                },
                associated,
                methods,
            });
        }
        Ok(implementations)
    }
}

/// The clauses `def` declares, its parents' among them.
pub(super) fn clauses(tcx: TyCtxt<'_>, def: DefId) -> impl Iterator<Item = ty::Clause<'_>> {
    tcx.clauses_of(def)
        .instantiate_identity(tcx)
        .clauses
        .into_iter()
        .map(|clause| clause.skip_normalization())
}

/// `clauses` of `def`, at `at` where that is an instance at the function's constants.
pub(super) fn clauses_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: DefId,
    at: Option<GenericArgsRef<'tcx>>,
) -> impl Iterator<Item = ty::Clause<'tcx>> {
    clauses(tcx, def).map(move |clause| match at {
        Some(at) => EarlyBinder::bind(tcx, clause)
            .instantiate(tcx, at)
            .skip_normalization(),
        None => clause,
    })
}
