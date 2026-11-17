//! The layouts generic code is handed (`rydshift_ir::layout`). Each site the resolver meets, a call or
//! the record of an impl, demands the layouts of some types. Once every body of the crate is
//! resolved, each function and impl needs the layouts of the types built from its parameters
//! that its sites demand, and each site hands on what it demands: the layout, where the type is
//! known, and one of what its item needs otherwise.

pub(in crate::resolve) mod codecs;
mod composed;
mod concrete;
mod demands;
mod discriminant;
mod identities;
mod portable;
mod records;
mod requirements;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    EarlyBinder, GenericArgKind, GenericArgsRef, Ty, TypeVisitableExt, TypingEnv, Unnormalized,
};
use rustc_span::Span;
use rydshift_ir::backend::LayoutHanding;
use rydshift_ir::layout::{ArgumentLayout, ComposedLayout, Layouts};
use rydshift_ir::link::{NeedKind, PortableNeed};
use rydshift_ir::symbol::SymbolId;

use super::Resolver;
use identities::composed_whole;
pub(in crate::resolve) use identities::{Template, add_entry};

/// How many layouts one item may need. An item that would need more needs ever more, as one
/// that calls itself at ever larger types does.
const MOST_NEEDED: usize = 64;

/// What a site demands the layouts of.
pub(in crate::resolve) enum DemandKind<'tcx> {
    /// A function of the standard library, which reads the layouts of these types.
    Standard(Vec<Ty<'tcx>>),
    /// A function of a crate, called at these arguments.
    Function {
        callee: DefId,
        arguments: GenericArgsRef<'tcx>,
    },
    /// The record of an impl of a crate, built at these arguments.
    Impl {
        implementation: DefId,
        arguments: GenericArgsRef<'tcx>,
    },
    /// A call of a crate's trait method through its trait, at these arguments: whatever impl
    /// meets it is handed what its own type parameters build.
    Requirement {
        method: DefId,
        arguments: GenericArgsRef<'tcx>,
    },
    /// A call of the trait method `method`, at `method_arguments`, that selects the function
    /// `callee` meets it with, at `arguments`: what the impl's record needs, what the callee
    /// needs, then what the method requires of any call, which the member that meets it takes.
    Member {
        implementation: DefId,
        callee: DefId,
        arguments: GenericArgsRef<'tcx>,
        method: DefId,
        method_arguments: GenericArgsRef<'tcx>,
    },
}

struct Demand<'tcx> {
    /// The item that hands the site what it is handed: a function, the function a closure is
    /// written in, or an impl.
    owner: DefId,
    span: Span,
    kind: DemandKind<'tcx>,
    /// How what the site reads is handed to it. A hash map reads the size of its entries and a
    /// vector the layout of its elements only to grow as Rust's do: where nothing can hand it,
    /// the map grows as for entries of four bytes or more, and the vector's capacity is
    /// unknown. A type's identity is handed whole.
    need: NeedKind,
}

/// A type an item needs the layout of, and how it must be handed it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct LayoutNeed<'tcx> {
    pub(super) ty: Ty<'tcx>,
    pub(super) kind: NeedKind,
}

#[derive(Default)]
pub(super) struct LayoutDemands<'tcx> {
    demands: Vec<Demand<'tcx>>,
    /// The types of the messages of each worker a function spawns that its type parameters
    /// choose, by the function (`codecs.rs`).
    codecs: Vec<(DefId, Vec<Ty<'tcx>>)>,
}

/// What the layouts of a crate settle to: the table its IR names sites in, and the types each
/// of its items needs, for the crates that call them.
pub(super) struct Settled {
    pub layouts: Layouts,
    pub needs: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each call of each of its traits' methods hands the layouts of.
    pub requirements: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each of its functions is handed the message codecs of.
    pub codec_needs: Vec<(SymbolId, Vec<rydshift_ir::link::PortableType>)>,
}

type Needs<'tcx> = FxHashMap<DefId, Vec<LayoutNeed<'tcx>>>;

impl<'tcx> Resolver<'tcx> {
    /// Settles what each item needs and each site hands on.
    /// Runs the codec pass over the demands as they are, for the closures of generic code it
    /// reaches a message through, which it records; what it settles is settled again with the
    /// layouts.
    pub(in crate::resolve) fn walk_codecs(&self) {
        let demands = std::mem::take(&mut self.layout_demands.borrow_mut().demands);
        let spawns = self.layout_demands.borrow().codecs.clone();
        // Only the closures the pass records are kept: the layouts settle every codec again.
        let reached = self.codec_needs(&demands, spawns);
        self.reach_closures(&demands, &reached);
        let mut held = self.layout_demands.borrow_mut();
        let added = std::mem::take(&mut held.demands);
        held.demands = demands;
        held.demands.extend(added);
    }

    pub(super) fn settle_layouts(&self) -> Settled {
        let demands = std::mem::take(&mut self.layout_demands.borrow_mut().demands);
        let codec_demands = std::mem::take(&mut self.layout_demands.borrow_mut().codecs);
        let records = self.records();
        let mut needs: Needs<'tcx> = FxHashMap::default();
        let mut requirements: Needs<'tcx>;
        let mut overgrown: Vec<DefId> = Vec::new();
        // A method that looks a codec up in the program's table is handed the layouts of what
        // keys it, whose identities it reads.
        let settled_codecs = self.codec_needs(&demands, codec_demands);
        for (owner, ty) in &settled_codecs.tabled {
            for atom in Self::tabled_atoms(*ty) {
                add_need(
                    &mut needs,
                    &mut overgrown,
                    *owner,
                    LayoutNeed {
                        ty: atom,
                        kind: NeedKind::Whole,
                    },
                );
            }
        }
        loop {
            let mut changed = false;
            requirements = self.settled_requirements(&needs);
            for demand in &demands {
                let Ok(demanded) = self.demanded(demand, &needs, &requirements) else {
                    continue;
                };
                for need in demanded {
                    for need in self.needed(demand.owner, need) {
                        changed |= add_need(&mut needs, &mut overgrown, demand.owner, need);
                    }
                }
            }
            for record in &records {
                for member in &record.members {
                    for need in self.member_needs(record, member, (&needs, &requirements)) {
                        for need in self.needed(record.implementation, need) {
                            changed |=
                                add_need(&mut needs, &mut overgrown, record.implementation, need);
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for owner in &overgrown {
            self.error_in(
                *owner,
                self.tcx.def_span(*owner),
                "rydshift: the layouts this item hands on grow without end, as those of a function that calls itself at ever larger types do",
            );
        }
        let mut layouts = Layouts::default();
        for demand in &demands {
            // What an item whose needs grew without end hands on is not settled.
            if overgrown.contains(&demand.owner) {
                layouts.sites.push(Vec::new());
                continue;
            }
            let handed = match self.demanded(demand, &needs, &requirements) {
                Ok(demanded) => demanded
                    .into_iter()
                    .filter_map(|need| self.handed(demand.owner, need, &needs, demand.span))
                    .collect(),
                Err(written) => {
                    self.error_in(
                        demand.owner,
                        demand.span,
                        format!(
                            "rydshift: what this calls is handed whole the layout of a type with `{written}` in it, which a crate that calls it cannot rebuild to hand on"
                        ),
                    );
                    Vec::new()
                }
            };
            layouts.sites.push(handed);
        }
        for record in &records {
            self.member_sites(record, &needs, &requirements, &mut layouts);
        }
        self.reject_unhanded(&records, &needs, &requirements);
        let codec_needs = self.settle_codecs(&demands, settled_codecs, &needs, &mut layouts);
        let mut portable = Vec::new();
        for (owner, types) in &needs {
            if types.is_empty() {
                continue;
            }
            let Some(symbol) = self.symbol_of(*owner) else {
                continue;
            };
            layouts
                .needs
                .insert(symbol, types.iter().map(|need| need.kind.hard()).collect());
            portable.push((
                symbol,
                types
                    .iter()
                    .map(|need| PortableNeed {
                        ty: portable::portable(self.tcx, need.ty),
                        kind: need.kind,
                    })
                    .collect(),
            ));
        }
        portable.sort_by_key(|(symbol, _)| *symbol);
        let mut required = Vec::new();
        for (method, types) in &requirements {
            let Some(symbol) = self.symbol_of(*method) else {
                continue;
            };
            layouts
                .requirements
                .insert(symbol, types.iter().map(|need| need.kind.hard()).collect());
            required.push((
                symbol,
                types
                    .iter()
                    .map(|need| PortableNeed {
                        ty: portable::portable(self.tcx, need.ty),
                        kind: need.kind,
                    })
                    .collect(),
            ));
        }
        required.sort_by_key(|(symbol, _)| *symbol);
        Settled {
            layouts,
            needs: portable,
            requirements: required,
            codec_needs,
        }
    }

    /// What `owner` needs for `need`: the type itself, or, where the back end composes layouts,
    /// the atoms it is built of, each needed as `need` is. What only a hash map's growth reads is
    /// composed of atoms that may be missing, and is missing where one is.
    fn needed(&self, owner: DefId, need: LayoutNeed<'tcx>) -> Vec<LayoutNeed<'tcx>> {
        if composed_whole(need) {
            return vec![need];
        }
        match self.reach.layouts {
            LayoutHanding::Composed => self
                .atoms(owner, need.ty)
                .into_iter()
                .map(|ty| LayoutNeed {
                    ty,
                    kind: need.kind,
                })
                .collect(),
            LayoutHanding::Whole => vec![need],
        }
    }

    /// The types a demand reads the layouts of, in the generics of its owner. Fails with a type
    /// a linked crate needs that cannot be rebuilt here.
    fn demanded(
        &self,
        demand: &Demand<'tcx>,
        needs: &Needs<'tcx>,
        requirements: &Needs<'tcx>,
    ) -> Result<Vec<LayoutNeed<'tcx>>, String> {
        Ok(match &demand.kind {
            DemandKind::Standard(types) => types
                .iter()
                .map(|ty| LayoutNeed {
                    ty: self.settled_type(demand.owner, *ty),
                    kind: demand.need,
                })
                .collect(),
            DemandKind::Function { callee, arguments } => {
                self.instantiated(demand, self.needs_of(*callee, needs)?, arguments)
            }
            DemandKind::Impl {
                implementation,
                arguments,
            } => self.instantiated(demand, self.needs_of(*implementation, needs)?, arguments),
            DemandKind::Requirement { method, arguments } => self.instantiated(
                demand,
                self.requirements_of(*method, requirements)?,
                arguments,
            ),
            DemandKind::Member {
                implementation,
                callee,
                arguments,
                method,
                method_arguments,
            } => {
                let mut demanded =
                    self.instantiated(demand, self.needs_of(*implementation, needs)?, arguments);
                demanded.extend(self.instantiated(
                    demand,
                    self.needs_of(*callee, needs)?,
                    arguments,
                ));
                demanded.extend(self.instantiated(
                    demand,
                    self.requirements_of(*method, requirements)?,
                    method_arguments,
                ));
                demanded
            }
        })
    }

    /// `needed`, in the generics of an item, at `arguments`, in the generics of `demand`'s owner.
    fn instantiated(
        &self,
        demand: &Demand<'tcx>,
        needed: Vec<LayoutNeed<'tcx>>,
        arguments: GenericArgsRef<'tcx>,
    ) -> Vec<LayoutNeed<'tcx>> {
        needed
            .into_iter()
            .map(|need| {
                let instantiated = EarlyBinder::bind(self.tcx, need.ty)
                    .instantiate(self.tcx, arguments)
                    .skip_normalization();
                LayoutNeed {
                    ty: self.settled_type(demand.owner, instantiated),
                    kind: need.kind,
                }
            })
            .collect()
    }

    /// `ty` normalized in the generics of `owner`, its lifetimes erased, so that two sites that
    /// demand one type demand one need.
    fn settled_type(&self, owner: DefId, ty: Ty<'tcx>) -> Ty<'tcx> {
        let tcx = self.tcx;
        let erased = tcx.erase_and_anonymize_regions(ty);
        tcx.try_normalize_erasing_regions(
            TypingEnv::post_analysis(tcx, owner),
            Unnormalized::new_wip(erased),
        )
        .unwrap_or(erased)
    }

    /// What `item` needs, in its own generics: as settled so far for an item of this crate,
    /// and as its crate wrote it for a linked one.
    fn needs_of(&self, item: DefId, needs: &Needs<'tcx>) -> Result<Vec<LayoutNeed<'tcx>>, String> {
        if item.is_local() {
            return Ok(needs.get(&item).cloned().unwrap_or_default());
        }
        if let Some(rebuilt) = self.rebuilt_needs.borrow().get(&item) {
            return rebuilt.clone();
        }
        let rebuilt = self
            .symbol_of(item)
            .and_then(|symbol| self.linked_needs.get(&symbol))
            .map_or_else(
                || Ok(Vec::new()),
                |written| {
                    written
                        .iter()
                        .map(|need| {
                            portable::rebuild(self.tcx, &need.ty).map(|ty| LayoutNeed {
                                ty,
                                kind: need.kind,
                            })
                        })
                        .collect::<Result<Vec<_>, _>>()
                },
            );
        self.rebuilt_needs
            .borrow_mut()
            .insert(item, rebuilt.clone());
        rebuilt
    }

    /// What a site in `owner` hands on for `need`: its layout where it is known, and the need of
    /// `owner` that holds it otherwise.
    fn handed(
        &self,
        owner: DefId,
        need: LayoutNeed<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<ArgumentLayout> {
        let ty = super::selection::reveal_opaque(self.tcx, need.ty);
        // A coroutine becomes the target runtime's future object. Its storage layout is absent
        // where only collection growth asks, but identity and other hard uses need the concrete
        // layout the caller knows.
        if need.kind == NeedKind::Soft
            && matches!(ty.kind(), rustc_middle::ty::TyKind::Coroutine(..))
        {
            return Some(ArgumentLayout::Unknown);
        }
        if ty.has_param() {
            // A back end that composes layouts is handed atoms and composes the rest of them.
            if self.reach.layouts == LayoutHanding::Composed
                && !composed_whole(need)
                && self.atoms(owner, ty) != [ty]
            {
                let recipe = self.recipe(owner, ty, needs, span)?;
                let identity = match need.kind {
                    NeedKind::Whole => Some(self.composed_identity(owner, ty, needs, span)?),
                    NeedKind::Soft | NeedKind::Hard => None,
                };
                return Some(ArgumentLayout::Composed(Box::new(ComposedLayout {
                    recipe,
                    identity,
                })));
            }
            let position = needs
                .get(&owner)
                .and_then(|needed| needed.iter().position(|need| need.ty == ty));
            if position.is_none() {
                self.error_in(owner, span, "rydshift: a layout its item is not handed");
            }
            return position.map(ArgumentLayout::Need);
        }
        let tcx = self.tcx;
        // An opaque result at a concrete call site was revealed above. A rebuilt coroutine from
        // another crate is concrete here and is laid out in a fully monomorphized environment.
        let typing_env = match ty.kind() {
            rustc_middle::ty::TyKind::Coroutine(..) => TypingEnv::fully_monomorphized(),
            _ => TypingEnv::post_analysis(tcx, owner),
        };
        self.type_layout(owner, typing_env, ty, span)
            .map(ArgumentLayout::Known)
    }
}

impl Resolver<'_> {
    /// Reports an error of `owner`'s, charged to it and to its module as one met while
    /// resolving it would be.
    fn error_in(&self, owner: DefId, span: Span, message: impl Into<String>) {
        let _owner = self.enter(owner);
        let previous = self.current.get();
        if let Some(local) = owner.as_local() {
            self.current
                .set(self.module_of(self.tcx.parent_module_from_def_id(local).to_local_def_id()));
        }
        self.error(span, message);
        self.current.set(previous);
    }
}

/// Adds `need` to what `owner` needs, when it is built from parameters, and is not there yet or
/// is there to be handed when it can be and now must be.
fn add_need<'tcx>(
    needs: &mut Needs<'tcx>,
    overgrown: &mut Vec<DefId>,
    owner: DefId,
    need: LayoutNeed<'tcx>,
) -> bool {
    if !need.ty.has_param() {
        return false;
    }
    let needed = needs.entry(owner).or_default();
    if let Some(known) = needed.iter_mut().find(|known| known.ty == need.ty) {
        let upgraded = need.kind > known.kind;
        known.kind = known.kind.max(need.kind);
        return upgraded;
    }
    if needed.len() >= MOST_NEEDED {
        if !overgrown.contains(&owner) {
            overgrown.push(owner);
        }
        return false;
    }
    needed.push(need);
    true
}

/// Whether every parameter `ty` is built from is one of the first `count` of its item's.
fn below(ty: Ty<'_>, count: usize) -> bool {
    parameter_indexes(ty).all(|index| index < count)
}

/// The index of each parameter `ty` is built from, among its item's, as it meets them.
fn parameter_indexes(ty: Ty<'_>) -> impl Iterator<Item = usize> {
    ty.walk().filter_map(|part| {
        let index = match part.kind() {
            GenericArgKind::Type(ty) => match ty.kind() {
                rustc_middle::ty::TyKind::Param(parameter) => parameter.index,
                _ => return None,
            },
            GenericArgKind::Const(constant) => match constant.kind() {
                rustc_middle::ty::ConstKind::Param(parameter) => parameter.index,
                _ => return None,
            },
            GenericArgKind::Lifetime(_) => return None,
        };
        usize::try_from(index).ok()
    })
}
