//! The island values of the methods a proxy forwards (`docs/whitepaper/generic-islands.md`): each
//! own type parameter of a generic method, and each associated type its bounds leave free, is a
//! type the driver writes into the crate, which holds a value of the island's by its entry and
//! implements each trait its bounds require by calling an island function written beside it.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    self, AssocKind, Clause, ClauseKind, IsRigid, PolyTraitRef, Region, Ty, TyCtxt, TypeFoldable,
};
use rustc_type_ir::elaborate::elaborate;
use rydshift_ir::island::classification::refusals::{Unproxied, UnproxiedMethod};
use rydshift_ir::island::shim::values::{Families, MODULE};
use rydshift_ir::symbol::SymbolId;

use super::{
    bound_lifetimes_named, is_bound_lifetime, opaque_refused, opaque_return, path_named,
    proxied_traits,
};

mod associated;
mod folding;
pub(in crate::resolve) mod island;
mod mentions;
mod named;
pub(in crate::resolve) mod parameters;
mod siblings;
pub(super) mod signature;
pub(in crate::resolve) mod visible;
pub(super) mod written;

use crate::resolve::Resolver;
pub(in crate::resolve) use associated::Associated;
use folding::{Fixing, Writing};
pub(super) use mentions::{MENTION_PREFIX, mention_name, mention_slots};
pub(in crate::resolve) use parameters::OwnParameter;
pub(in crate::resolve) use siblings::Sibling;
pub(super) use siblings::sibling_name;
use visible::Visible;
use written::ValueFunction;

/// The island values the crate is analysed with, and those its classification found.
#[derive(Default)]
pub(in crate::resolve) struct IslandValues<'tcx> {
    /// The name of each family whose code the analysis was run with.
    pub(in crate::resolve) injected: BTreeSet<String>,
    /// The unstable features the analysis enabled for that code.
    pub(in crate::resolve) injected_features: BTreeSet<String>,
    /// The program's code of each family the classification found, by the name of its
    /// parameter's island value.
    pub(in crate::resolve) written: BTreeMap<String, String>,
    /// Each family found, by the same name.
    pub(in crate::resolve) families: BTreeMap<String, Family<'tcx>>,
    /// Each island function of a method of an island value, by its name: the family's name, and
    /// what it calls.
    pub(in crate::resolve) functions: BTreeMap<String, (String, ValueFunction<'tcx>)>,
    /// The unstable features of the standard library the code of each family uses.
    pub(in crate::resolve) features: BTreeMap<String, BTreeSet<String>>,
    /// The generic functions whose proxies found each family: the program needs a family's
    /// code only where one of them is an export of the island.
    pub(in crate::resolve) finders: BTreeMap<String, BTreeSet<SymbolId>>,
    /// The paths the code names items by, found as the first family is.
    pub(in crate::resolve) visible: Option<Visible>,
}

impl<'tcx> IslandValues<'tcx> {
    /// Keeps `family` and its code, or why it has none.
    pub(super) fn found(
        &mut self,
        resolver: &Resolver<'tcx>,
        family: Family<'tcx>,
        finder: Option<SymbolId>,
    ) -> Result<(), UnproxiedMethod> {
        let name = family.root().to_owned();
        self.finders.entry(name.clone()).or_default().extend(finder);
        if self.families.contains_key(&name) {
            return Ok(());
        }
        let visible = self
            .visible
            .get_or_insert_with(|| Visible::of(resolver.tcx));
        let (text, functions, features) =
            written::program(resolver, &family, visible, &self.injected_features)?;
        let text = visible.renamed(&text);
        self.features.insert(name.clone(), features);
        for function in functions {
            self.functions
                .insert(function.name.clone(), (name.clone(), function));
        }
        self.written.insert(name.clone(), text);
        self.families.insert(name, family);
        Ok(())
    }

    /// The program's code of every family a generic function among `exported` found, and of
    /// those it was analysed with, where the crate was not analysed with that of each.
    pub(in crate::resolve) fn unsettled(&self, exported: &BTreeSet<SymbolId>) -> Option<Families> {
        let needed: BTreeSet<&String> = self
            .written
            .keys()
            .filter(|name| {
                self.injected.contains(*name)
                    || self
                        .finders
                        .get(*name)
                        .is_some_and(|finders| !finders.is_disjoint(exported))
            })
            .collect();
        let settled = needed.iter().all(|name| self.injected.contains(*name));
        (!settled).then(|| Families {
            code: self
                .written
                .iter()
                .filter(|(name, _)| needed.contains(name))
                .map(|(name, text)| (name.clone(), text.clone()))
                .collect(),
            features: needed
                .iter()
                .filter_map(|name| self.features.get(*name))
                .flatten()
                .cloned()
                .collect(),
        })
    }

    /// The families the crate was analysed with, whose code the island writes too.
    pub(in crate::resolve) fn injected_families(
        &self,
    ) -> impl Iterator<Item = (&String, &Family<'tcx>)> {
        self.families
            .iter()
            .filter(|(name, _)| self.injected.contains(*name))
    }

    /// The unstable features the code of the families the crate was analysed with uses.
    pub(in crate::resolve) fn kept_features(&self) -> BTreeSet<String> {
        self.injected_families()
            .filter_map(|(name, _)| self.features.get(name))
            .flatten()
            .cloned()
            .collect()
    }
}

/// An island value: a type parameter of the method's own, or an associated type of one.
#[derive(Clone)]
pub(in crate::resolve) struct Node<'tcx> {
    /// The type as the method names it.
    pub(super) ty: Ty<'tcx>,
    pub(super) name: String,
    pub(super) traits: Vec<PolyTraitRef<'tcx>>,
    /// Each associated type its bounds fix.
    pub(super) fixed: FxHashMap<Associated<'tcx>, Ty<'tcx>>,
    /// The island value each associated type its bounds leave free is.
    pub(super) free: FxHashMap<Associated<'tcx>, usize>,
    /// The associated types it is reached by, outermost first.
    pub(super) path: Vec<Associated<'tcx>>,
    /// Whether its bounds require it to be sized.
    pub(super) sized: bool,
}

/// The island values of one type parameter of a method: the parameter first.
#[derive(Clone)]
pub(in crate::resolve) struct Family<'tcx> {
    pub(super) nodes: Vec<Node<'tcx>>,
    /// The parameter as the method names it.
    pub(super) parameter: String,
    /// The lifetimes its bounds name, which each of its island values is generic over, in
    /// order.
    pub(super) lifetimes: Vec<Region<'tcx>>,
    /// The types of the function's slots its bounds name, which each of its island values is
    /// generic over after the lifetimes, in order (`MENTION_PREFIX`).
    pub(super) mentioned: Vec<Ty<'tcx>>,
    /// The traits the function's bounds give each of `mentioned`, as its proxy implements them,
    /// that name no type but the slot types the family names: what the family's code may ask of
    /// a value of one, which its island values are made at the proxies of.
    pub(super) mention_bounds: Vec<Vec<ty::TraitRef<'tcx>>>,
    /// The method's other own type parameters its bounds name, and theirs in turn, each an
    /// island value of its own family, which its tables are made at the island's types of.
    pub(super) siblings: Vec<Sibling<'tcx>>,
}

/// What the name of every island value starts with, before the hash of its key.
pub(super) const VALUE_PREFIX: &str = "__RydshiftIslandValue";

/// Whether `module` is the module of island values the driver writes at the crate's root.
pub(in crate::resolve) fn is_values_module(tcx: TyCtxt<'_>, module: LocalDefId) -> bool {
    is_values_module_of_any(tcx, module.to_def_id())
}

/// Whether `module`, of this crate or of one it links, is its crate's module of island values.
pub(in crate::resolve) fn is_values_module_of_any(tcx: TyCtxt<'_>, module: DefId) -> bool {
    tcx.def_kind(module) == DefKind::Mod
        && tcx.opt_parent(module).is_some_and(DefId::is_crate_root)
        && tcx
            .opt_item_name(module)
            .is_some_and(|name| name.as_str() == MODULE)
}

/// The name of the island value `key` names.
fn value_name(key: &str) -> String {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    format!("{VALUE_PREFIX}{:016x}", hasher.finish())
}

/// rustc's identity of a type parameter, or an associated type of one, whatever its regions.
pub(super) fn key_of<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    match ty.kind() {
        ty::Param(_) | ty::Alias(..) => Some(tcx.erase_and_anonymize_regions(ty)),
        _ => None,
    }
}

/// Whether `ty` is the parameter `root`, or an associated type of it.
fn rooted<'tcx>(ty: Ty<'tcx>, root: Ty<'tcx>) -> bool {
    if ty == root {
        return true;
    }
    match ty.kind() {
        ty::Alias(_, alias) if alias.kind.try_to_projection().is_some() => {
            rooted(alias.self_ty(), root)
        }
        _ => false,
    }
}

/// The island values of `parameter`, a type parameter of `method`'s own, which the clauses of
/// `method` at the arguments a proxy instantiates it at bound as `clauses` says, the function
/// whose slots those arguments name bound by `home`.
pub(super) fn family<'tcx>(
    tcx: TyCtxt<'tcx>,
    method: DefId,
    parameter: Ty<'tcx>,
    clauses: &[Clause<'tcx>],
    home: &[Clause<'tcx>],
) -> Result<Family<'tcx>, UnproxiedMethod> {
    family_within(tcx, method, parameter, clauses, home, &[])
}

/// The island values of `parameter`, as `family` gives them, named by the families of `within`,
/// which are written as their siblings are.
pub(super) fn family_within<'tcx>(
    tcx: TyCtxt<'tcx>,
    method: DefId,
    parameter: Ty<'tcx>,
    clauses: &[Clause<'tcx>],
    home: &[Clause<'tcx>],
    within: &[Ty<'tcx>],
) -> Result<Family<'tcx>, UnproxiedMethod> {
    let named = parameter.to_string();
    let refused = |why| UnproxiedMethod::IslandValue {
        parameter: named.clone(),
        why: Box::new(why),
    };
    let mut pending: FxHashMap<Ty<'tcx>, Vec<Clause<'tcx>>> = FxHashMap::default();
    for clause in clauses {
        let self_ty = match clause.kind().skip_binder() {
            ClauseKind::Trait(predicate) if predicate.polarity == ty::ClausePolarity::Positive => {
                predicate.self_ty()
            }
            ClauseKind::Projection(predicate) => predicate.projection_term.self_ty(),
            _ => continue,
        };
        if rooted(self_ty, parameter)
            && let Some(key) = key_of(tcx, self_ty)
        {
            pending.entry(key).or_default().push(*clause);
        }
    }
    let mut family = Family {
        nodes: vec![Node {
            ty: parameter,
            name: String::new(),
            traits: Vec::new(),
            fixed: FxHashMap::default(),
            free: FxHashMap::default(),
            path: Vec::new(),
            sized: clauses.iter().any(|clause| {
                clause.as_trait_clause().is_some_and(|predicate| {
                    predicate.self_ty().skip_binder() == parameter
                        && tcx.is_lang_item(predicate.def_id(), rustc_attr_ir::LangItem::Sized)
                })
            }),
        }],
        parameter: named.clone(),
        lifetimes: Vec::new(),
        mentioned: Vec::new(),
        mention_bounds: Vec::new(),
        siblings: Vec::new(),
    };
    let mut keys = vec![key_of(tcx, parameter)];
    let mut at = 0;
    while let Some(node) = family.nodes.get(at) {
        let (ty, path) = (node.ty, node.path.clone());
        let key = key_of(tcx, ty);
        let held = key.and_then(|key| pending.remove(&key)).unwrap_or_default();
        let mut bounds = Vec::new();
        let mut fixed = FxHashMap::default();
        for clause in elaborate(tcx, held) {
            let kind = clause.kind();
            match kind.skip_binder() {
                ClauseKind::Trait(predicate)
                    if key_of(tcx, predicate.self_ty()) == key
                        && predicate.polarity == ty::ClausePolarity::Positive =>
                {
                    bounds.push(kind.rebind(predicate.trait_ref));
                }
                ClauseKind::Projection(predicate)
                    if key_of(tcx, predicate.projection_term.self_ty()) == key =>
                {
                    // What a bound for every lifetime fixes names those lifetimes as its trait
                    // does, which the impl declares.
                    if let Some(value) = predicate.term.as_type() {
                        let value = bound_lifetimes_named(tcx, kind.rebind(value))
                            .map_or(value, |(_, lasting)| lasting);
                        let associated = Associated::new(
                            tcx,
                            predicate.def_id(),
                            predicate.projection_term.args,
                        );
                        fixed.insert(associated, value);
                    }
                }
                _ => {}
            }
        }
        let traits = proxied_traits(tcx, &bounds).map_err(refused)?;
        let mut free = FxHashMap::default();
        for trait_ref in &traits {
            let trait_name = path_named(tcx, trait_ref.def_id());
            let args = trait_ref.skip_binder().args;
            // Each lifetime of the function's its trait's arguments or what it fixes name,
            // within a type among them, as a function trait's tuple of arguments names one. One
            // a bound for every lifetime binds is the impl's own, not the family's.
            let named_regions = args
                .iter()
                .chain(fixed.values().map(|ty| (*ty).into()))
                .flat_map(|argument| argument.walk())
                .filter_map(|part| part.as_region())
                .filter(|region| {
                    !region.is_static()
                        && !matches!(region.kind(), ty::ReBound(..))
                        && !is_bound_lifetime(*region)
                });
            for region in named_regions {
                if !family.lifetimes.contains(&region) {
                    family.lifetimes.push(region);
                }
            }
            for item in tcx
                .associated_items(trait_ref.def_id())
                .in_definition_order()
            {
                let associated = Associated::new(tcx, item.def_id, args);
                if !matches!(item.kind, AssocKind::Type { .. }) || fixed.contains_key(&associated) {
                    continue;
                }
                if let Some(method) = opaque_return(item) {
                    return Err(refused(opaque_refused(tcx, &trait_name, method)));
                }
                let name = item.name().to_string();
                if !tcx.generics_of(item.def_id).own_params.is_empty() {
                    return Err(refused(Unproxied::GenericAssociatedType {
                        trait_name,
                        name,
                    }));
                }
                if path.iter().any(|step| step.item == item.def_id) {
                    return Err(refused(Unproxied::Recursive { trait_name, name }));
                }
                let projection = Ty::new_projection(tcx, IsRigid::No, item.def_id, args);
                for (clause, _) in tcx
                    .explicit_item_bounds(item.def_id)
                    .iter_instantiated_copied(tcx, args)
                    .map(|bound| bound.skip_normalization())
                {
                    if let Some(projected) = key_of(tcx, projection) {
                        pending.entry(projected).or_default().push(clause);
                    }
                }
                let projected = key_of(tcx, projection);
                if let Some(known) = keys.iter().position(|known| *known == projected) {
                    free.insert(associated, known);
                    continue;
                }
                free.insert(associated, family.nodes.len());
                keys.push(projected);
                let mut deeper = path.clone();
                deeper.push(associated);
                let sized = tcx
                    .explicit_item_bounds(item.def_id)
                    .skip_binder()
                    .iter()
                    .any(|(clause, _)| {
                        clause.as_trait_clause().is_some_and(|predicate| {
                            tcx.is_lang_item(predicate.def_id(), rustc_attr_ir::LangItem::Sized)
                        })
                    });
                family.nodes.push(Node {
                    ty: projection,
                    name: String::new(),
                    traits: Vec::new(),
                    fixed: FxHashMap::default(),
                    free: FxHashMap::default(),
                    path: deeper,
                    sized,
                });
            }
        }
        if let Some(node) = family.nodes.get_mut(at) {
            node.traits = traits;
            node.fixed = fixed;
            node.free = free;
        }
        at = at.saturating_add(1);
    }
    let own = family.name(tcx, method, &named, home)?;
    family.siblings_of(tcx, method, clauses, home, &own, within)?;
    Ok(family)
}

impl<'tcx> Family<'tcx> {
    /// `value` with each island value written by its name, and each associated type the bounds
    /// fix written as what they fix it to.
    pub(super) fn writing<T: TypeFoldable<TyCtxt<'tcx>>>(&self, tcx: TyCtxt<'tcx>, value: T) -> T {
        value.fold_with(&mut Writing { tcx, family: self })
    }

    /// `value` with each associated type of an island value the bounds fix as what they fix it
    /// to, as the program's impl of the island value states it.
    pub(super) fn fixing<T: TypeFoldable<TyCtxt<'tcx>>>(&self, tcx: TyCtxt<'tcx>, value: T) -> T {
        value.fold_with(&mut Fixing { tcx, family: self })
    }

    /// The name of the island value of the parameter.
    pub(super) fn root(&self) -> &str {
        self.nodes.first().map_or("", |node| node.name.as_str())
    }

    /// The place of the island value `ty` is, where it is one.
    pub(super) fn place(&self, tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<usize> {
        let key = key_of(tcx, ty)?;
        self.nodes
            .iter()
            .position(|node| key_of(tcx, node.ty) == Some(key))
    }
}

/// The items of the program's half of island values the crate holds, each but the island
/// functions of their methods, which the program calls.
pub(in crate::resolve) fn anchored(
    resolver: &Resolver<'_>,
) -> BTreeSet<rydshift_ir::symbol::SymbolId> {
    let tcx = resolver.tcx;
    tcx.hir_crate_items(())
        .definitions()
        .filter(|def| {
            !tcx.opt_item_name(def.to_def_id())
                .is_some_and(|name| name.as_str().starts_with(written::FUNCTION_PREFIX))
                && std::iter::successors(tcx.opt_local_parent(*def), |parent| {
                    tcx.opt_local_parent(*parent)
                })
                .any(|module| {
                    tcx.opt_item_name(module.to_def_id()).is_some_and(|name| {
                        name.as_str() == rydshift_ir::island::shim::values::MODULE
                    })
                })
        })
        .filter_map(|def| resolver.symbol_of(def.to_def_id()))
        .collect()
}
