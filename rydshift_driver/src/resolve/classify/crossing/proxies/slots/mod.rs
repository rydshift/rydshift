//! The slots of a generic island function: each type parameter, and each associated type a
//! slot's bounds leave to the program's impl, each a host proxy (`docs/whitepaper/generic-islands.md`).
//! The classification and the resolver find them, and every method their proxies have, here, so
//! both number them the same way.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    self, AssocKind, Clause, ClauseKind, GenericArgsRef, IsRigid, PolyTraitRef, Ty, TyCtxt,
    TypeFoldable,
};
use rustc_span::Symbol;
use rustc_type_ir::elaborate::elaborate;
use rydshift_ir::island::classification::refusals::{CannotCross, Unproxied};

use super::{
    Declared, clauses, declared, named, names, opaque_refused, opaque_return, path_named, printed,
    proxied_traits,
};
pub(in crate::resolve) use fixed::fixed_parameters;
use folders::{Entries, Inferring, Settling, Writing};
use others::of_another;

mod fixed;
mod folders;
mod others;

/// What a slot is, whatever regions it is written with.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Key<'tcx> {
    Parameter(ty::ParamTy),
    Associated(DefId, GenericArgsRef<'tcx>),
}

/// The key of the slot `ty` would be: a type parameter, or an associated type of a type.
fn key_of<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Key<'tcx>> {
    match ty.kind() {
        ty::Param(parameter) => Some(Key::Parameter(*parameter)),
        ty::Alias(_, alias) => alias.kind.try_to_projection().map(|associated| {
            Key::Associated(associated, tcx.erase_and_anonymize_regions(alias.args))
        }),
        _ => None,
    }
}

/// rustc's index of the function's parameter `ty` is, or an associated type of, where it is
/// one of `indices`.
fn root_of(ty: Ty<'_>, indices: &[u32]) -> Option<u32> {
    match ty.kind() {
        ty::Param(parameter) if indices.contains(&parameter.index) => Some(parameter.index),
        ty::Alias(_, alias) if alias.kind.try_to_projection().is_some() => {
            root_of(alias.self_ty(), indices)
        }
        _ => None,
    }
}

/// A slot of the function.
pub(in crate::resolve) struct Slot<'tcx> {
    pub(in crate::resolve) ty: Ty<'tcx>,
    key: Key<'tcx>,
    /// rustc's index of the parameter it is, or is an associated type of.
    root: u32,
    /// The trait and the name of each associated type it is reached by, outermost first.
    path: Vec<(DefId, String, String)>,
    /// Each trait its proxy implements, supertraits among them, each once, its `Self` the slot.
    pub(in crate::resolve) traits: Vec<PolyTraitRef<'tcx>>,
    /// Each associated type its bounds fix, by its definition, settled.
    pub(in crate::resolve) fixed: FxHashMap<DefId, Ty<'tcx>>,
    /// The place of the slot each associated type its bounds leave free is, by its definition.
    pub(in crate::resolve) free: FxHashMap<DefId, usize>,
    /// Each trait the island implements for a type of no slot, at arguments that name its proxy.
    pub(in crate::resolve) others: Vec<OtherImpl<'tcx>>,
}

/// A trait the function's bounds require of a type of no slot at arguments that name a slot, as
/// `u32: PartialEq<I::Item>` does: the island implements it for that type, which the orphan rule
/// allows where the slot's proxy is the first local type among its arguments.
pub(in crate::resolve) struct OtherImpl<'tcx> {
    pub(in crate::resolve) trait_ref: PolyTraitRef<'tcx>,
    /// Each associated type the bounds fix, by its definition.
    pub(in crate::resolve) fixed: FxHashMap<DefId, Ty<'tcx>>,
}

/// The slots of a generic island function.
pub(in crate::resolve) struct Slots<'tcx> {
    def: LocalDefId,
    declared: Declared,
    /// The function's lifetimes, each by rustc's index and its name.
    lifetimes: Vec<(u32, Symbol)>,
    /// Each type parameter a bound of a type of no slot fixes, by rustc's index (`fixed`).
    fixed_parameters: FxHashMap<u32, Ty<'tcx>>,
    pub(in crate::resolve) slots: Vec<Slot<'tcx>>,
}

/// A method a slot's proxy has, which it forwards or leaves to its trait's default.
pub(in crate::resolve) struct SlotMethod<'tcx> {
    pub(in crate::resolve) slot: usize,
    /// The method's trait, its `Self` the slot.
    pub(in crate::resolve) trait_ref: PolyTraitRef<'tcx>,
    pub(in crate::resolve) method: DefId,
    /// Its place among every method of every slot.
    pub(in crate::resolve) ordinal: u32,
}

/// The proxy of the slot at `place`, without its lifetimes.
pub(in crate::resolve) fn proxy_name(place: usize) -> String {
    format!("__RydshiftProxy{place}")
}

/// The name the proxies give the function's lifetime at `place` among its lifetimes, which no
/// lifetime of a trait's method is named.
pub(in crate::resolve) fn lifetime_name(place: usize) -> String {
    format!("'__rydshift{place}")
}

/// The clauses each key's bounds hold, which the slots take as they are found.
type Pending<'tcx> = FxHashMap<Key<'tcx>, Vec<Clause<'tcx>>>;

/// The slots of `def`, or why one of them has no proxy.
pub(in crate::resolve) fn slots<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: LocalDefId,
) -> Result<Slots<'tcx>, CannotCross> {
    let declared = declared(tcx, def)?;
    let indices: Vec<u32> = declared.iter().map(|(index, _)| *index).collect();
    let mut pending: Pending<'tcx> = FxHashMap::default();
    let mut others = Vec::new();
    for clause in clauses(tcx, def.to_def_id()) {
        let rooted = match clause.kind().skip_binder() {
            ClauseKind::Trait(predicate) if predicate.polarity == ty::ClausePolarity::Positive => {
                root_of(predicate.self_ty(), &indices).map(|_| predicate.self_ty())
            }
            ClauseKind::Projection(predicate) => {
                let self_ty = predicate.projection_term.self_ty();
                root_of(self_ty, &indices).map(|_| self_ty)
            }
            ClauseKind::TypeOutlives(_) | ClauseKind::RegionOutlives(_) => continue,
            _ => None,
        };
        match rooted.and_then(|self_ty| key_of(tcx, self_ty)) {
            Some(key) => pending.entry(key).or_default().push(clause),
            // A bound of a type of no slot, which names one only among its trait's arguments, is
            // an impl of the island's for that type.
            None if names(clause, &indices) && of_another(clause, &indices) => others.push(clause),
            None if names(clause, &indices) => {
                return Err(other_bound(&declared, &indices, clause));
            }
            None => {}
        }
    }
    let parameters = own_params(tcx, def);
    let fixed_parameters = fixed_parameters(tcx, def, &indices);
    let mut found = Slots {
        lifetimes: parameters
            .iter()
            .filter(|parameter| matches!(parameter.kind, ty::GenericParamDefKind::Lifetime))
            .map(|parameter| (parameter.index, parameter.name))
            .collect(),
        slots: Vec::new(),
        fixed_parameters,
        declared,
        def,
    };
    for parameter in parameters.iter().filter(|parameter| {
        matches!(parameter.kind, ty::GenericParamDefKind::Type { .. })
            && !found.fixed_parameters.contains_key(&parameter.index)
    }) {
        found.slots.push(Slot {
            ty: Ty::new_param(tcx, parameter.index, parameter.name),
            key: Key::Parameter(ty::ParamTy::new(parameter.index, parameter.name)),
            root: parameter.index,
            path: Vec::new(),
            traits: Vec::new(),
            fixed: FxHashMap::default(),
            free: FxHashMap::default(),
            others: Vec::new(),
        });
    }
    let mut at = 0;
    while let Some(slot) = found.slots.get(at) {
        let (key, root, path) = (slot.key, slot.root, slot.path.clone());
        let held = pending.remove(&key).unwrap_or_default();
        let mut bounds = Vec::new();
        let mut fixed = FxHashMap::default();
        let mut free = FxHashMap::default();
        for clause in elaborate(tcx, held) {
            let kind = clause.kind();
            match kind.skip_binder() {
                ClauseKind::Trait(predicate)
                    if key_of(tcx, predicate.self_ty()) == Some(key)
                        && predicate.polarity == ty::ClausePolarity::Positive =>
                {
                    bounds.push(kind.rebind(predicate.trait_ref));
                }
                ClauseKind::Projection(predicate)
                    if key_of(tcx, predicate.projection_term.self_ty()) == Some(key) =>
                {
                    if let Some(value) = predicate.term.as_type() {
                        fixed.insert(predicate.def_id(), value);
                    }
                }
                _ => {}
            }
        }
        let traits = proxied_traits(tcx, &bounds).map_err(|why| found.refused(at, why))?;
        for trait_ref in &traits {
            let trait_name = path_named(tcx, trait_ref.def_id());
            let args = tcx.instantiate_bound_regions_with_erased(*trait_ref).args;
            for item in tcx
                .associated_items(trait_ref.def_id())
                .in_definition_order()
            {
                if !matches!(item.kind, AssocKind::Type { .. }) || fixed.contains_key(&item.def_id)
                {
                    continue;
                }
                if let Some(method) = opaque_return(item) {
                    return Err(found.refused(at, opaque_refused(tcx, &trait_name, method)));
                }
                let name = item.name().to_string();
                if !tcx.generics_of(item.def_id).own_params.is_empty() {
                    return Err(
                        found.refused(at, Unproxied::GenericAssociatedType { trait_name, name })
                    );
                }
                if path
                    .iter()
                    .any(|(associated, _, _)| *associated == item.def_id)
                {
                    return Err(found.refused(at, Unproxied::Recursive { trait_name, name }));
                }
                let projection = Ty::new_projection(tcx, IsRigid::No, item.def_id, args);
                let Some(projected) = key_of(tcx, projection) else {
                    continue;
                };
                for (clause, _) in tcx
                    .explicit_item_bounds(item.def_id)
                    .iter_instantiated_copied(tcx, args)
                    .map(|bound| bound.skip_normalization())
                {
                    let self_ty = match clause.kind().skip_binder() {
                        ClauseKind::Trait(predicate) => predicate.self_ty(),
                        ClauseKind::Projection(predicate) => predicate.projection_term.self_ty(),
                        _ => continue,
                    };
                    if let Some(bounded) = key_of(tcx, self_ty) {
                        pending.entry(bounded).or_default().push(clause);
                    }
                }
                if let Some(known) = found.slots.iter().position(|known| known.key == projected) {
                    free.insert(item.def_id, known);
                    continue;
                }
                free.insert(item.def_id, found.slots.len());
                let mut deeper = path.clone();
                deeper.push((item.def_id, trait_name.clone(), name));
                found.slots.push(Slot {
                    ty: projection,
                    key: projected,
                    root,
                    path: deeper,
                    traits: Vec::new(),
                    fixed: FxHashMap::default(),
                    free: FxHashMap::default(),
                    others: Vec::new(),
                });
            }
        }
        if let Some(slot) = found.slots.get_mut(at) {
            slot.traits = traits;
            slot.fixed = fixed;
            slot.free = free;
        }
        at = at.saturating_add(1);
    }
    // A fixed type may name what another slot fixes, which it then is.
    let settled: Vec<FxHashMap<DefId, Ty<'tcx>>> = found
        .slots
        .iter()
        .map(|slot| {
            slot.fixed
                .iter()
                .map(|(associated, value)| (*associated, found.settle(tcx, *value)))
                .collect()
        })
        .collect();
    for (slot, fixed) in found.slots.iter_mut().zip(settled) {
        slot.fixed = fixed;
    }
    found.take_others(tcx, others)?;
    Ok(found)
}

/// Why no proxy stands for the parameter `clause` names first among `indices`: it bounds a type
/// that is no slot.
fn other_bound(declared: &Declared, indices: &[u32], clause: Clause<'_>) -> CannotCross {
    let parameter = indices
        .iter()
        .find(|index| names(clause, &[**index]))
        .copied()
        .unwrap_or_default();
    CannotCross::Unproxied {
        parameter: named(declared, parameter),
        why: Box::new(Unproxied::OtherBound {
            bound: printed(clause),
        }),
    }
}

/// The generic parameters of `def`, its impl's first.
fn own_params(tcx: TyCtxt<'_>, def: LocalDefId) -> Vec<&ty::GenericParamDef> {
    let mut chain = Vec::new();
    let mut generics = Some(tcx.generics_of(def));
    while let Some(current) = generics {
        chain.push(current);
        generics = current.parent.map(|parent| tcx.generics_of(parent));
    }
    chain
        .into_iter()
        .rev()
        .flat_map(|current| &current.own_params)
        .collect()
}

impl<'tcx> Slots<'tcx> {
    /// Where the function's bounds hold.
    pub(in crate::resolve) fn typing_env(&self, tcx: TyCtxt<'tcx>) -> ty::TypingEnv<'tcx> {
        ty::TypingEnv::non_body_analysis(tcx, self.def)
    }

    /// rustc's index of each of the function's type parameters, in the order it declares them.
    pub(in crate::resolve) fn indices(&self) -> Vec<u32> {
        self.declared.iter().map(|(index, _)| *index).collect()
    }

    /// Whether the function has an `impl Trait` in an argument's place.
    pub(in crate::resolve) fn has_unnamed(&self) -> bool {
        self.declared.iter().any(|(_, name)| name.is_none())
    }

    /// Each type parameter a bound fixes, by rustc's index, and the type it fixes it to.
    pub(in crate::resolve) fn fixed_parameters(&self) -> impl Iterator<Item = (u32, Ty<'tcx>)> {
        self.fixed_parameters
            .iter()
            .map(|(index, ty)| (*index, *ty))
    }

    /// What a bound fixes `ty` to, where it is a type parameter that no slot stands for.
    pub(in crate::resolve) fn fixed_parameter(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let ty::Param(parameter) = ty.kind() else {
            return None;
        };
        self.fixed_parameters.get(&parameter.index).copied()
    }

    /// The place of the slot `ty` is, where it is one.
    pub(in crate::resolve) fn place(&self, tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<usize> {
        let key = key_of(tcx, ty)?;
        self.slots.iter().position(|slot| slot.key == key)
    }

    /// `ty`, settled, with each slot it holds written as the entry the program holds a value of
    /// it by, which is how such a value crosses inside another.
    pub(in crate::resolve) fn as_entries(&self, tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
        self.settle(tcx, ty)
            .fold_with(&mut Entries { tcx, slots: self })
    }

    /// Whether `ty`, settled, holds a value of a slot inside it.
    pub(in crate::resolve) fn holds(&self, tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
        self.as_entries(tcx, ty) != self.settle(tcx, ty)
    }

    /// The function's bounds, settled: what a family of island values its slots' methods hand
    /// the program may ask of a slot type.
    pub(in crate::resolve) fn bounds(&self, tcx: TyCtxt<'tcx>) -> Vec<Clause<'tcx>> {
        clauses(tcx, self.def.to_def_id())
            .map(|clause| self.settle(tcx, clause))
            .collect()
    }

    /// `value` with each associated type a slot fixes written as what it fixes it to.
    pub(in crate::resolve) fn settle<T: TypeFoldable<TyCtxt<'tcx>>>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: T,
    ) -> T {
        value.fold_with(&mut Settling { tcx, slots: self })
    }

    /// Why the slot at `place` has no proxy: `why`, of the associated types it is reached by.
    pub(in crate::resolve) fn refused(&self, place: usize, why: Unproxied) -> CannotCross {
        let Some(slot) = self.slots.get(place) else {
            return CannotCross::Unproxied {
                parameter: "impl Trait".to_owned(),
                why: Box::new(why),
            };
        };
        let why = slot
            .path
            .iter()
            .rev()
            .fold(why, |why, (_, trait_name, name)| Unproxied::Associated {
                trait_name: trait_name.clone(),
                name: name.clone(),
                why: Box::new(why),
            });
        CannotCross::Unproxied {
            parameter: named(&self.declared, slot.root),
            why: Box::new(why),
        }
    }

    /// Every method every slot's proxy has, in the order the island numbers them.
    pub(in crate::resolve) fn methods(&self, tcx: TyCtxt<'tcx>) -> Vec<SlotMethod<'tcx>> {
        let mut methods = Vec::new();
        let mut ordinal = 0_u32;
        for (place, slot) in self.slots.iter().enumerate() {
            let others = slot.others.iter().map(|other| &other.trait_ref);
            for trait_ref in slot.traits.iter().chain(others) {
                for item in tcx
                    .associated_items(trait_ref.def_id())
                    .in_definition_order()
                {
                    if !matches!(item.kind, AssocKind::Fn { .. }) {
                        continue;
                    }
                    methods.push(SlotMethod {
                        slot: place,
                        trait_ref: *trait_ref,
                        method: item.def_id,
                        ordinal,
                    });
                    ordinal = ordinal.saturating_add(1);
                }
            }
        }
        methods
    }

    /// The proxy of the slot at `place` as the export names its type, with its lifetimes.
    pub(in crate::resolve) fn proxy(&self, place: usize) -> String {
        let lifetimes = self.lifetime_names();
        if lifetimes.is_empty() {
            proxy_name(place)
        } else {
            format!("{}<{}>", proxy_name(place), lifetimes.join(", "))
        }
    }

    /// The proxy of the slot at `place` as the export names it in an expression, rustc
    /// inferring its lifetimes.
    pub(in crate::resolve) fn proxy_inferred(&self, place: usize) -> String {
        if self.lifetimes.is_empty() {
            proxy_name(place)
        } else {
            let elided = vec!["'_"; self.lifetimes.len()];
            format!("{}<{}>", proxy_name(place), elided.join(", "))
        }
    }

    /// The function's lifetimes as every proxy names them.
    pub(in crate::resolve) fn lifetime_names(&self) -> Vec<String> {
        (0..self.lifetimes.len()).map(lifetime_name).collect()
    }

    /// `value` as the export writes it: each slot as its proxy, and each of the function's
    /// lifetimes by the name the proxies give it.
    pub(in crate::resolve) fn writing<T: TypeFoldable<TyCtxt<'tcx>>>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: T,
    ) -> T {
        value.fold_with(&mut Writing { tcx, slots: self })
    }

    /// `value` printed as an expression of the export names it: each slot as its proxy, and
    /// every lifetime left to rustc.
    pub(in crate::resolve) fn inferred<T: TypeFoldable<TyCtxt<'tcx>> + std::fmt::Display>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: T,
    ) -> String {
        printed(
            tcx.erase_and_anonymize_regions(value.fold_with(&mut Inferring { tcx, slots: self })),
        )
    }

    /// `value` printed as the export writes it.
    pub(in crate::resolve) fn written<T: TypeFoldable<TyCtxt<'tcx>> + std::fmt::Display>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: T,
    ) -> String {
        printed(self.writing(tcx, value))
    }
}
