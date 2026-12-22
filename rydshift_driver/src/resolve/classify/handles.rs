//! The types whose values stay in an island: what is written there for each local type, and
//! which linked types already have an island host.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{GenericArgs, GenericParamDefKind, TyCtxt, TyKind, TypingEnv};
use rydshift_ir::adt::{Pointer, Representation};
use rydshift_ir::island::classification::Owner;
use rydshift_ir::island::classification::handles::{
    HandleHosting, HandleType, InstanceRecord, Instances,
};
use rydshift_ir::island::classification::homes::Relay;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::item::Item;
use rydshift_ir::symbol::SymbolId;

use super::crossing::instances_alike;
use super::crossing::records::named::sealed;
use super::home::block::{block_place, in_body};
use super::home::place::relayed;
use crate::resolve::Resolver;

/// What the struct, enum or union `def` is when its values stay in an island, or why it
/// cannot be one whose values do. One whose instances lay out or drop their values each as
/// its own has each value record its instance, which its drop and copy exports go through.
fn handle_type(
    tcx: TyCtxt<'_>,
    def: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<HandleType, Why> {
    let module = tcx.local_parent(def);
    let unplaced = |reason| Why::Unplaced(Box::new(reason));
    // A type a body declares is released among the items of its block.
    let (place, relay) = if tcx.def_kind(module) == DefKind::Mod {
        relayed(tcx, module, shared).map_err(unplaced)?
    } else if in_body(tcx, module) {
        (block_place(tcx, def).map_err(unplaced)?, Relay::default())
    } else {
        return Err(Why::Local);
    };
    let hosting = HandleHosting::Local {
        place,
        relay,
        lifetimes: tcx
            .generics_of(def)
            .own_params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamDefKind::Lifetime))
            .count(),
    };
    let name = tcx.item_ident(def).to_string();
    let exposed = tcx.effective_visibilities(()).is_reachable(def);
    if !instances_alike(tcx, def) {
        let typing = TypingEnv::non_body_analysis(tcx, def);
        let ty = tcx.type_of(def).instantiate_identity().skip_normalization();
        return Ok(HandleType {
            copied: has_copy(tcx, def),
            pointer: if ty.is_sized(tcx, typing) {
                Pointer::Thin
            } else {
                Pointer::Wide
            },
            name,
            hosting,
            exposed,
            instances: InstanceRecord::Wire(None),
        });
    }
    // At the defaults of what it is generic over, as each export names it.
    let defaults = GenericArgs::for_item(tcx, def.to_def_id(), |param, earlier| match param.kind {
        GenericParamDefKind::Type {
            has_default: true, ..
        } => tcx
            .type_of(param.def_id)
            .instantiate(tcx, earlier)
            .skip_normalization()
            .into(),
        GenericParamDefKind::Lifetime
        | GenericParamDefKind::Type { .. }
        | GenericParamDefKind::Const { .. } => tcx.mk_param_from_def(param),
    });
    let ty = tcx
        .type_of(def)
        .instantiate(tcx, defaults)
        .skip_normalization();
    let typing = TypingEnv::fully_monomorphized();
    Ok(HandleType {
        copied: tcx.type_is_copy_modulo_regions(typing, ty),
        pointer: if ty.is_sized(tcx, typing) {
            Pointer::Thin
        } else {
            Pointer::Wide
        },
        name,
        hosting,
        exposed,
        instances: InstanceRecord::Unrecorded,
    })
}

/// Whether some instance of `def` is `Copy`: a copy the host makes of a value of one is a value
/// of its own, and Rust copies a value of no other.
fn has_copy(tcx: TyCtxt<'_>, def: LocalDefId) -> bool {
    tcx.lang_items().copy_trait().is_some_and(|copy| {
        tcx.all_impls(copy).any(|implementation| {
            matches!(
                tcx.type_of(implementation).instantiate_identity().skip_normalization().kind(),
                TyKind::Adt(adt, _) if adt.did() == def.to_def_id()
            )
        })
    })
}

/// The types of linked crates whose values already stay in their islands.
fn dependency_handle_types(resolver: &Resolver<'_>) -> Vec<(SymbolId, Result<HandleType, Why>)> {
    let symbols = resolver.symbol_table();
    resolver
        .linked_crates
        .iter()
        .flat_map(|linked| linked.opaque.iter().map(move |symbol| (linked, *symbol)))
        .filter_map(|(linked, symbol)| {
            let item = match linked.items.item(symbol) {
                Ok(item) => item?,
                Err(message) => {
                    resolver.error_unplaced(format!(
                        "rydshift: cannot read the IR of `{}`, which the crate links: {message}",
                        linked.name
                    ));
                    return None;
                }
            };
            let Item::Adt(adt) = item else {
                return None;
            };
            let Representation::Opaque(opaque) = &adt.representation else {
                return None;
            };
            let symbol = symbols.get(adt.symbol)?;
            Some((
                adt.symbol,
                Ok(HandleType {
                    name: symbol.name.clone(),
                    hosting: HandleHosting::Dependency {
                        release: opaque.drop.clone(),
                        copy: opaque.copy.clone(),
                    },
                    exposed: adt.reachable,
                    copied: opaque.copy.is_some(),
                    pointer: opaque.pointer,
                    instances: match opaque.instances {
                        Instances::Alike => InstanceRecord::Unrecorded,
                        Instances::Each => InstanceRecord::Wire(Some(linked.name.clone())),
                    },
                }),
            ))
        })
        .collect()
}

/// The struct, enum or union of the crate whose destructor is one of `items`. Drop glue runs
/// wherever a value is dropped, so a destructor that must run in the island takes its type's
/// values there; any other trait impl's method is an island function of its own.
pub(super) fn destroyed_types(
    resolver: &Resolver<'_>,
    items: &BTreeSet<SymbolId>,
) -> BTreeSet<SymbolId> {
    let tcx = resolver.tcx;
    resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| items.contains(symbol))
        .filter_map(|(def, _)| {
            let implementation = tcx
                .opt_local_parent(def.as_local()?)
                .filter(|parent| tcx.def_kind(*parent) == (DefKind::Impl { of_trait: true }))?;
            let destructor = tcx
                .impl_opt_trait_ref(implementation)
                .map(|trait_ref| trait_ref.skip_binder().def_id);
            if destructor.is_none() || destructor != tcx.lang_items().drop_trait() {
                return None;
            }
            let implemented = tcx
                .type_of(implementation)
                .instantiate_identity()
                .skip_normalization();
            resolver.symbol_of(implemented.ty_adt_def()?.did())
        })
        .collect()
}

/// The struct, enum or union each impl of a trait of the crate is for, and each item in one: of
/// the crate, or a linked type whose values stay in its crate's island.
pub(super) fn implemented(resolver: &Resolver<'_>) -> BTreeMap<SymbolId, SymbolId> {
    let tcx = resolver.tcx;
    let of_trait = |def: LocalDefId| tcx.def_kind(def) == (DefKind::Impl { of_trait: true });
    let mut implemented = BTreeMap::new();
    for (def, symbol) in resolver.symbol_ids.borrow().iter() {
        let Some(local) = def.as_local() else {
            continue;
        };
        let implementation = if of_trait(local) {
            local
        } else {
            match tcx.opt_local_parent(local) {
                Some(parent) if of_trait(parent) => parent,
                Some(_) | None => continue,
            }
        };
        let ty = tcx
            .type_of(implementation)
            .instantiate_identity()
            .skip_normalization();
        if let Some(adt) = ty
            .ty_adt_def()
            .and_then(|adt| resolver.symbol_of(adt.did()))
        {
            implemented.insert(*symbol, adt);
        }
    }
    implemented
}

/// Every impl of a trait for each of `handles`, and everything in it.
pub(super) fn trait_impls(
    implemented: &BTreeMap<SymbolId, SymbolId>,
    handles: &BTreeMap<SymbolId, Result<HandleType, Why>>,
) -> BTreeMap<SymbolId, BTreeSet<SymbolId>> {
    let mut impls: BTreeMap<SymbolId, BTreeSet<SymbolId>> = BTreeMap::new();
    for (item, adt) in implemented {
        if handles.contains_key(adt) {
            impls.entry(*adt).or_default().insert(*item);
        }
    }
    impls
}

/// The destructor of each of `handles` that has one, with the impl it is in: the island runs it
/// when it drops a value, and nothing else can.
pub(super) fn destructors(
    resolver: &Resolver<'_>,
    handles: &BTreeMap<SymbolId, Result<HandleType, Why>>,
) -> BTreeMap<SymbolId, BTreeSet<SymbolId>> {
    let tcx = resolver.tcx;
    resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| handles.contains_key(symbol))
        .filter_map(|(def, symbol)| {
            let destructor = tcx.adt_destructor(*def)?.did;
            let implementation = tcx.parent(destructor);
            let declared: BTreeSet<SymbolId> = [destructor, implementation]
                .into_iter()
                .filter_map(|def| resolver.symbol_of(def))
                .collect();
            Some((*symbol, declared))
        })
        .collect()
}

/// The structs and enums of the crate that crates linking it can name, and that hold a value of
/// a type in `kept` in their fields, through whatever their fields are made of: a crate that
/// links this one may lend such a value to its island, which reaches the value it holds only
/// where the island keeps the whole. What holds one of those holds a kept value too.
pub(super) fn holding_types(
    resolver: &Resolver<'_>,
    kept: &BTreeSet<SymbolId>,
) -> BTreeSet<SymbolId> {
    let tcx = resolver.tcx;
    let exported: Vec<(LocalDefId, SymbolId)> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| {
            let local = def.as_local()?;
            (matches!(tcx.def_kind(local), DefKind::Struct | DefKind::Enum)
                && tcx.effective_visibilities(()).is_exported(local))
            .then_some((local, *symbol))
        })
        .collect();
    let mut holding = BTreeSet::new();
    loop {
        let found: Vec<SymbolId> = exported
            .iter()
            .filter(|(_, symbol)| !kept.contains(symbol) && !holding.contains(symbol))
            .filter(|(local, _)| {
                tcx.adt_def(*local).all_fields().any(|field| {
                    let mut parts = tcx
                        .type_of(field.did)
                        .instantiate_identity()
                        .skip_normalization()
                        .walk();
                    while let Some(part) = parts.next() {
                        let Some(TyKind::Adt(held, _)) = part.as_type().map(|ty| *ty.kind()) else {
                            continue;
                        };
                        if held.is_phantom_data() {
                            parts.skip_current_subtree();
                            continue;
                        }
                        if resolver.symbol_of(held.did()).is_some_and(|symbol| {
                            kept.contains(&symbol) || holding.contains(&symbol)
                        }) {
                            return true;
                        }
                    }
                    false
                })
            })
            .map(|(_, symbol)| *symbol)
            .collect();
        if found.is_empty() {
            return holding;
        }
        holding.extend(found);
    }
}

/// The crate's structs and enums that another crate cannot build a value of (`sealed`).
pub(super) fn sealed_types(resolver: &Resolver<'_>) -> BTreeSet<SymbolId> {
    let tcx = resolver.tcx;
    resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| {
            let local = def.as_local()?;
            (matches!(tcx.def_kind(local), DefKind::Struct | DefKind::Enum)
                && sealed(tcx, tcx.adt_def(local)))
            .then_some(*symbol)
        })
        .collect()
}

/// The linked types whose values stay in a dependency's island.
pub(super) fn dependency_kept(resolver: &Resolver<'_>) -> BTreeSet<SymbolId> {
    let symbols = resolver.symbol_table();
    resolver
        .linked_crates
        .iter()
        .flat_map(|linked| linked.opaque.iter().copied())
        .filter(|symbol| symbols.get(*symbol).is_some())
        .collect()
}

/// Each struct, enum and union of the crate that something in `needy` charges a need to, and
/// each linked type whose values already stay in its crate's island.
pub(super) fn handle_types(
    resolver: &Resolver<'_>,
    needy: &BTreeSet<Owner>,
    shared: &BTreeSet<PathBuf>,
) -> BTreeMap<SymbolId, Result<HandleType, Why>> {
    let tcx = resolver.tcx;
    let local = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| needy.contains(&Owner::Item(**symbol)))
        .filter_map(|(def, symbol)| {
            let local = def.as_local()?;
            matches!(
                tcx.def_kind(local),
                DefKind::Struct | DefKind::Enum | DefKind::Union
            )
            .then(|| (*symbol, handle_type(tcx, local, shared)))
        })
        .collect::<BTreeMap<_, _>>();
    local
        .into_iter()
        .chain(dependency_handle_types(resolver))
        .collect()
}
