//! How a family's island values are named, and what slot types and other own type parameters
//! of the method its bounds name.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::Clause;
use rustc_middle::ty::print::PrintTraitRefExt;
use rustc_middle::ty::{self, Region, Ty, TyCtxt, Visibility};
use rydshift_ir::island::classification::refusals::UnproxiedMethod;

use super::super::slots::Slot;
use super::super::{path_named, printed};
use super::mentions::Mentions;
use super::{Family, key_of, mention_name, value_name};

impl<'tcx> Family<'tcx> {
    /// The visibility its island values and their functions are written at (`written_visibility`).
    pub(in super::super) fn visibility(&self, tcx: TyCtxt<'tcx>) -> String {
        let types = self
            .nodes
            .iter()
            .flat_map(|node| {
                std::iter::once(node.ty)
                    .chain(node.traits.iter().flat_map(|bound| {
                        bound
                            .skip_binder()
                            .args
                            .iter()
                            .filter_map(|argument| argument.as_type())
                    }))
                    .chain(node.fixed.values().copied())
            })
            .chain(self.mentioned.iter().copied());
        written_visibility(tcx, types)
    }

    /// Has each island value of the family borrow for `lifetimes` too, which its bounds may not
    /// name: one that borrows for more is another type.
    pub(in super::super) fn borrowing(&mut self, lifetimes: Vec<Region<'tcx>>) {
        for lifetime in lifetimes {
            if !self.lifetimes.contains(&lifetime) {
                self.lifetimes.push(lifetime);
            }
        }
        let count = self.lifetimes.len();
        self.told_apart(&format!("for {count}"));
    }

    /// Names each island value of the family by `what` too, which its bounds do not tell.
    pub(in super::super) fn told_apart(&mut self, what: &str) {
        for node in &mut self.nodes {
            node.name = value_name(&format!("{} {what}", node.name));
        }
    }

    /// What the function asks of each slot type the family names, as the program's code of the
    /// family writes it.
    pub(in super::super) fn mention_where(&self, tcx: TyCtxt<'tcx>) -> Vec<String> {
        self.mention_bounds
            .iter()
            .enumerate()
            .flat_map(|(index, bounds)| {
                bounds.iter().map(move |trait_ref| {
                    format!(
                        "{}: {}",
                        mention_name(index),
                        printed(self.writing(tcx, *trait_ref).print_only_trait_path())
                    )
                })
            })
            .collect()
    }

    /// Names each island value by what it is, and refuses one whose bounds name a type of the
    /// program's, which a value of the island's cannot be bound by.
    /// Gives the method's other own type parameters the bounds name, the family's siblings.
    /// What `home` asks of each slot type the family names is what its code may ask of it.
    pub(super) fn name(
        &mut self,
        tcx: TyCtxt<'tcx>,
        method: DefId,
        parameter: &str,
        home: &[Clause<'tcx>],
    ) -> Result<Vec<Ty<'tcx>>, UnproxiedMethod> {
        let mut traits: Vec<String> = self
            .nodes
            .first()
            .map(|root| {
                root.traits
                    .iter()
                    .map(|trait_ref| printed(tcx.erase_and_anonymize_regions(*trait_ref)))
                    .collect()
            })
            .unwrap_or_default();
        traits.sort();
        // What the bounds fix tells apart families of one method's parameter, as each impl of a
        // trait whose method it is fixes its own.
        let mut fixed: Vec<String> = self
            .nodes
            .iter()
            .flat_map(|node| {
                let path: String = node.path.iter().map(|step| step.keyed(tcx)).collect();
                node.fixed.iter().map(move |(associated, value)| {
                    format!(
                        "{path}{} = {}",
                        associated.keyed(tcx),
                        printed(tcx.erase_and_anonymize_regions(*value))
                    )
                })
            })
            .collect();
        fixed.sort();
        // Each island value is written as a parameter past every one the method has: a
        // parameter left below names a slot's type, which the family is generic over, or another
        // of the method's own, which no island value of it can name.
        let floor = u32::MAX.saturating_sub(u32::try_from(self.nodes.len()).unwrap_or(u32::MAX));
        let mut mentioned = Vec::new();
        let mut own: Vec<Ty<'tcx>> = Vec::new();
        let mut refused = None;
        for node in &self.nodes {
            let named = node
                .traits
                .iter()
                .flat_map(|trait_ref| {
                    let args = tcx.instantiate_bound_regions_with_erased(*trait_ref).args;
                    args.types()
                        .skip(1)
                        .map(move |ty| (ty, printed(*trait_ref)))
                })
                .chain(node.fixed.iter().map(|(associated, value)| {
                    (
                        *value,
                        format!("{} = {}", tcx.item_name(associated.item), printed(*value)),
                    )
                }));
            for (ty, bound) in named {
                let found = Mentions::of(tcx, self.writing(tcx, ty), floor);
                if found.constant {
                    refused.get_or_insert(bound);
                    continue;
                }
                for slot in found.slots {
                    if !mentioned
                        .iter()
                        .any(|known| key_of(tcx, *known) == key_of(tcx, slot))
                    {
                        mentioned.push(slot);
                    }
                }
                for parameter in found.own {
                    if !own.contains(&parameter) {
                        own.push(parameter);
                    }
                }
            }
        }
        if let Some(bound) = refused {
            return Err(UnproxiedMethod::Mentions {
                parameter: parameter.to_owned(),
                bound,
            });
        }
        // A type of the function's the family names nowhere has no name in its code.
        let writable = |part: Ty<'tcx>| match part.kind() {
            ty::Param(_) | ty::Alias(..) => mentioned
                .iter()
                .any(|known| key_of(tcx, *known) == key_of(tcx, part)),
            _ => true,
        };
        self.mention_bounds = mentioned
            .iter()
            .map(|slot| {
                home.iter()
                    .filter_map(|clause| clause.as_trait_clause())
                    .map(|predicate| {
                        tcx.erase_and_anonymize_regions(
                            tcx.instantiate_bound_regions_with_erased(predicate)
                                .trait_ref,
                        )
                    })
                    .filter(|trait_ref| {
                        key_of(tcx, trait_ref.self_ty()) == key_of(tcx, *slot)
                            && trait_ref
                                .args
                                .iter()
                                .skip(1)
                                .flat_map(|argument| argument.walk())
                                .filter_map(|part| part.as_type())
                                .all(writable)
                    })
                    .collect()
            })
            .collect();
        self.mentioned = mentioned;
        // What the function asks of a slot type is part of what tells families apart, as their
        // code asks it of the proxies they are made at.
        let mut asked: Vec<String> = self
            .mention_bounds
            .iter()
            .flatten()
            .map(|trait_ref| printed(*trait_ref))
            .collect();
        asked.sort();
        asked.dedup();
        let root = format!(
            "{}::<{parameter}>: {} where {}; {}",
            path_named(tcx, method),
            traits.join(" + "),
            fixed.join(", "),
            asked.join(", ")
        );
        let keys: Vec<String> = self
            .nodes
            .iter()
            .map(|node| {
                let path: String = node.path.iter().map(|step| step.keyed(tcx)).collect();
                format!("{root}{path}")
            })
            .collect();
        for (node, key) in self.nodes.iter_mut().zip(keys) {
            node.name = value_name(&key);
        }
        Ok(own)
    }
}

/// The visibility what names `types` is written at: that of the least visible type of the crate's
/// among them, which an impl of a more visible type may not name. A type is named only where it is
/// visible, so each restriction holds the module that names it, and the narrowest is within the
/// others.
pub(in super::super) fn written_visibility<'tcx>(
    tcx: TyCtxt<'tcx>,
    types: impl Iterator<Item = Ty<'tcx>>,
) -> String {
    visibility_within(tcx, narrowest_module(tcx, types))
}

/// The visibility the proxies of `slots` are written at: that of the least visible type or trait
/// of the crate's their bounds name, as an impl for a proxy may name the object of its trait.
pub(in super::super) fn proxies_visibility<'tcx>(
    tcx: TyCtxt<'tcx>,
    slots: &[Slot<'tcx>],
) -> String {
    let bounds = || {
        slots.iter().flat_map(|slot| {
            slot.traits
                .iter()
                .chain(slot.others.iter().map(|other| &other.trait_ref))
        })
    };
    let fixed = slots.iter().flat_map(|slot| {
        slot.fixed
            .values()
            .chain(slot.others.iter().flat_map(|other| other.fixed.values()))
            .copied()
    });
    let types = bounds()
        .flat_map(|bound| bound.skip_binder().args.types())
        .chain(fixed);
    let traits = bounds().map(|bound| bound.def_id());
    visibility_within(tcx, narrowest_named(tcx, named_by(types).chain(traits)))
}

/// The module the least visible type or trait of the crate's that `types` name is visible in, or
/// none where each is public.
pub(in super::super) fn narrowest_module<'tcx>(
    tcx: TyCtxt<'tcx>,
    types: impl Iterator<Item = Ty<'tcx>>,
) -> Option<DefId> {
    narrowest_named(tcx, named_by(types))
}

/// Each type and trait object's trait `types` name.
fn named_by<'tcx>(types: impl Iterator<Item = Ty<'tcx>>) -> impl Iterator<Item = DefId> {
    types
        .flat_map(|ty| ty.walk().filter_map(|part| part.as_type()))
        .filter_map(|part| match part.kind() {
            ty::Adt(adt, _) => Some(adt.did()),
            ty::Dynamic(predicates, _) => predicates.principal_def_id(),
            _ => None,
        })
}

/// The module the least visible of the crate's items among `named` is visible in, or none where
/// each is public.
fn narrowest_named(tcx: TyCtxt<'_>, named: impl Iterator<Item = DefId>) -> Option<DefId> {
    named
        .filter(|named| named.is_local())
        .filter_map(|named| match tcx.visibility(named) {
            Visibility::Public => None,
            Visibility::Restricted(module) => Some(module.to_def_id()),
        })
        .reduce(|narrowest, module| {
            if tcx.is_descendant_of(module, narrowest) {
                module
            } else {
                narrowest
            }
        })
}

/// The visibility of what is visible within the module `narrowest`, or everywhere.
pub(in super::super) fn visibility_within(tcx: TyCtxt<'_>, narrowest: Option<DefId>) -> String {
    match narrowest {
        None => "pub".to_owned(),
        Some(module) if module.is_crate_root() => "pub(crate)".to_owned(),
        Some(module) => format!("pub(in {})", path_named(tcx, module)),
    }
}
