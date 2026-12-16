//! The layouts generic code is handed (`rydshift_ir::layout`). Each site the resolver meets, a call or
//! the record of an impl, demands the layouts of some types. Once every body of the crate is
//! resolved, each function and impl needs the layouts of the types built from its parameters
//! that its sites demand, and each site hands on what it demands: the layout, where the type is
//! known, and one of what its item needs otherwise.

mod associated;
mod associated_table;
pub(in crate::resolve) mod codecs;
mod composed;
mod concrete;
mod demands;
mod discriminant;
mod identities;
mod meets;
mod needs;
mod portable;
mod records;
mod requirements;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgKind, GenericArgsRef, Ty, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::layout::Layouts;
use rydshift_ir::link::{NeedKind, PortableNeed};
use rydshift_ir::symbol::SymbolId;

use super::Resolver;
pub(in crate::resolve) use associated::ProvedAssociated;
use associated::RequirementScope;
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
    /// The associated type generic over parameters of its own a bound of which the site proves,
    /// in its impl, the owner: what the site demands of the type's own parameters each use of
    /// the bound hands (`associated.rs`).
    associated: Option<ProvedAssociated>,
    /// The proof the site is of, which other items than the owner may reach.
    made_in: Option<usize>,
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
    /// The associated type whose bounds' proofs in an impl are being made, which each demand
    /// made meanwhile is of.
    proving: Option<ProvedAssociated>,
    /// Where a site of such a proof is settled, what the uses of the bound hand it.
    scope: Option<RequirementScope<'tcx>>,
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
        if self.layout_demands.borrow().codecs.is_empty() && self.linked_crates.is_empty() {
            return;
        }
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
        // So does an impl's record that looks up the codec a site of the proof of a bound of an
        // associated type hands, of each parameter its type is built of.
        for (owner, proved, atom) in &settled_codecs.associated {
            for parameter in associated::keyed_parameters(self.tcx, *atom) {
                let holder = if self.past_owner(*owner, parameter) {
                    let Some(moved) = self.to_declaration(*owner, *proved, parameter) else {
                        continue;
                    };
                    (proved.declaration, moved)
                } else {
                    (*owner, parameter)
                };
                if holder.0.is_local() {
                    add_need(
                        &mut needs,
                        &mut overgrown,
                        holder.0,
                        LayoutNeed {
                            ty: holder.1,
                            kind: NeedKind::Whole,
                        },
                    );
                }
            }
        }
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
        let exported = self.exported_requirements();
        loop {
            let mut changed = false;
            requirements = self.settled_requirements(&needs, &exported);
            for demand in &demands {
                let Ok(demanded) = self.demanded(demand, &needs, &requirements) else {
                    continue;
                };
                for need in demanded {
                    // A site that proves no bound of an associated type is reported where it
                    // settles.
                    let Some(split) = self.split_past(demand, need) else {
                        continue;
                    };
                    // What another crate's declaration requires its crate settled.
                    for (holder, need) in split.into_iter().filter(|(holder, _)| holder.is_local())
                    {
                        changed |= add_need(&mut needs, &mut overgrown, holder, need);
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
            let _settling = self.settling(demand);
            // What an item whose needs grew without end hands on is not settled.
            if overgrown.contains(&demand.owner) {
                layouts.sites.push(Vec::new());
                continue;
            }
            let handed = match self.demanded(demand, &needs, &requirements) {
                Ok(demanded) => demanded
                    .into_iter()
                    .filter_map(|need| {
                        if self.past_owner(demand.owner, need.ty) {
                            self.handed_past(demand, need, &needs, &requirements)
                        } else {
                            self.handed(demand.owner, need, &needs, demand.span)
                        }
                    })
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
        layouts.framed = self.caches.framed_members.take().into_iter().collect();
        self.reject_unhanded(&records, &needs, &requirements);
        let codec_needs = self.settle_codecs(
            &demands,
            settled_codecs,
            (&needs, &requirements),
            &mut layouts,
        );
        let mut portable = Vec::new();
        for (owner, types) in &needs {
            // What an associated type's bounds' proofs need of its own parameters each use hands,
            // among the requirements.
            if types.is_empty() || self.tcx.def_kind(*owner) == DefKind::AssocTy {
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
}

/// The demand being settled, until it is dropped, when the one before it is again.
struct Settling<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    outer: Option<usize>,
}

impl Drop for Settling<'_, '_> {
    fn drop(&mut self) {
        self.resolver.settling.set(self.outer);
    }
}

impl<'tcx> Resolver<'tcx> {
    /// Reports an error of `owner`'s, charged to it and to its module as one met while
    /// resolving it would be, and to each other item that reaches the demand being settled.
    fn error_in(&self, owner: DefId, span: Span, message: impl Into<String>) {
        let message = message.into();
        let reaching = self.settling.get().map(|made| self.items_reaching(made));
        let others = reaching
            .into_iter()
            .flatten()
            .filter(|other| *other != owner);
        for charged in std::iter::once(owner).chain(others) {
            let _owner = self.enter(charged);
            let previous = self.current.get();
            if let Some(local) = charged.as_local() {
                self.current.set(
                    self.module_of(self.tcx.parent_module_from_def_id(local).to_local_def_id()),
                );
            }
            self.error(span, message.clone());
            self.current.set(previous);
        }
    }

    /// While what it gives is held, `demand` is the one being settled.
    fn settling(&self, demand: &Demand<'_>) -> Settling<'_, 'tcx> {
        Settling {
            resolver: self,
            outer: self.settling.replace(demand.made_in),
        }
    }

    /// Whether `ty`, demanded by a site of `owner`, is built of a parameter past `owner`'s: one of
    /// an associated type's own, which the proofs of its bounds in an impl name past the impl's
    /// (`items/traits.rs`), and which each use of the bound hands (`associated.rs`).
    fn past_owner(&self, owner: DefId, ty: Ty<'_>) -> bool {
        !below(ty, self.tcx.generics_of(owner).count())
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
