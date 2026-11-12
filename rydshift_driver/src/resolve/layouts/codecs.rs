//! The codecs of messages generic code is handed. A worker spawned in a generic function whose
//! messages its type parameters choose writes them by the codec of each type parameter, or
//! projection of one, they name, which the function is handed; each call of it hands those of
//! what it puts there, which a generic caller is handed in turn. A codec carries the records a
//! collection keyed by its type keeps, so a decoded collection goes on as the sent one did.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, EarlyBinder, GenericArgsRef, Ty, TyKind, TypingEnv, Unnormalized};
use rydshift_ir::layout::{CodecArgument, Layouts};
use rydshift_ir::link::PortableType;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;

use super::{Demand, DemandKind};
use crate::resolve::Resolver;
use crate::resolve::host::web::messages::{Handed, MessageCx, Messages, uncopied_message};

/// The traits whose records a collection keyed by a type keeps.
const KEPT: [StdTrait; 5] = [
    StdTrait::Hash,
    StdTrait::PartialEq,
    StdTrait::Ord,
    StdTrait::PartialOrd,
    StdTrait::BuildHasher,
];

type CodecNeeds<'tcx> = FxHashMap<DefId, Vec<Ty<'tcx>>>;

/// The type parameters, and projections of them, `ty` is built of: what a codec of it is
/// composed of.
fn codec_atoms(ty: Ty<'_>) -> Vec<Ty<'_>> {
    let mut atoms = Vec::new();
    let mut walker = ty.walk();
    while let Some(argument) = walker.next() {
        let Some(part) = argument.as_type() else {
            continue;
        };
        match part.kind() {
            TyKind::Param(_) => atoms.push(part),
            TyKind::Alias(_, alias) if matches!(alias.kind, ty::AliasTyKind::Projection { .. }) => {
                atoms.push(part);
                walker.skip_current_subtree();
            }
            _ => {}
        }
    }
    atoms
}

fn add_need<'tcx>(needs: &mut CodecNeeds<'tcx>, owner: DefId, need: Ty<'tcx>) -> bool {
    let owned = needs.entry(owner).or_default();
    if owned.contains(&need) {
        return false;
    }
    owned.push(need);
    true
}

impl<'tcx> Resolver<'tcx> {
    /// Notes that `owner` spawns a worker whose messages, `types`, its type parameters choose.
    pub(in crate::resolve) fn demand_codecs(&self, owner: DefId, types: Vec<Ty<'tcx>>) {
        self.layout_demands.borrow_mut().codecs.push((owner, types));
    }

    /// `need`, written in a callee, at the call `arguments` make, read in `owner`.
    fn codec_at(&self, need: Ty<'tcx>, arguments: GenericArgsRef<'tcx>, owner: DefId) -> Ty<'tcx> {
        let tcx = self.tcx;
        let instantiated = EarlyBinder::bind(tcx, need)
            .instantiate(tcx, arguments)
            .skip_normalization();
        tcx.try_normalize_erasing_regions(
            TypingEnv::post_analysis(tcx, owner),
            Unnormalized::new_wip(instantiated),
        )
        .unwrap_or(instantiated)
    }

    /// Settles what each function is handed the codecs of, and what each call of one hands.
    pub(super) fn settle_codecs(
        &self,
        demands: &[Demand<'tcx>],
        spawns: Vec<(DefId, Vec<Ty<'tcx>>)>,
        layouts: &mut Layouts,
    ) -> Vec<(SymbolId, Vec<PortableType>)> {
        let mut needs: CodecNeeds<'tcx> = FxHashMap::default();
        for (owner, types) in spawns {
            for ty in types {
                for atom in codec_atoms(ty) {
                    add_need(&mut needs, owner, atom);
                }
            }
        }
        loop {
            let mut changed = false;
            for demand in demands {
                let DemandKind::Function { callee, arguments } = &demand.kind else {
                    continue;
                };
                // A linked crate's needs that cannot be rebuilt are reported at the site below.
                let Ok(callee_needs) = self.codec_needs_of(*callee, &needs) else {
                    continue;
                };
                for need in callee_needs {
                    let handed = self.codec_at(need, arguments, demand.owner);
                    for atom in codec_atoms(handed) {
                        changed |= add_need(&mut needs, demand.owner, atom);
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let tcx = self.tcx;
        let mut portable = Vec::new();
        for (owner, types) in &needs {
            let span = tcx.def_span(*owner);
            // A trait's record hands its methods what its impl is built with, and no codec.
            let through_trait = tcx.trait_of_assoc(*owner).is_some()
                || tcx.impl_of_assoc(*owner).is_some_and(|implementation| {
                    matches!(
                        tcx.def_kind(implementation),
                        DefKind::Impl { of_trait: true }
                    )
                });
            if through_trait {
                self.error_in(
                    *owner,
                    span,
                    "rydshift: a trait's method spawns a worker, or calls what does, whose messages its type parameters choose, and a trait's record hands its methods no codec of them",
                );
                continue;
            }
            let Some(symbol) = self.symbol_of(*owner) else {
                continue;
            };
            layouts.codecs.insert(
                symbol,
                types
                    .iter()
                    .map(|ty| self.resolve_type(*ty, span))
                    .collect(),
            );
            portable.push((
                symbol,
                types
                    .iter()
                    .map(|ty| super::portable::portable(tcx, *ty))
                    .collect(),
            ));
        }
        portable.sort_by_key(|(symbol, _)| *symbol);
        for (index, demand) in demands.iter().enumerate() {
            let DemandKind::Function { callee, arguments } = &demand.kind else {
                continue;
            };
            let callee_needs = match self.codec_needs_of(*callee, &needs) {
                Ok(callee_needs) if callee_needs.is_empty() => continue,
                Ok(callee_needs) => callee_needs,
                Err(written) => {
                    self.error_in(
                        demand.owner,
                        demand.span,
                        format!(
                            "rydshift: what this calls is handed the codec of a type with `{written}` in it, which a crate that calls it cannot rebuild to hand on"
                        ),
                    );
                    continue;
                }
            };
            let messages = MessageCx {
                resolver: self,
                typing_env: TypingEnv::post_analysis(tcx, demand.owner),
                owner: demand.owner,
                handed: Handed::Codecs,
            };
            let mut handed = Vec::new();
            for need in callee_needs {
                let ty = self.codec_at(need, arguments, demand.owner);
                let mut walk = Messages::new();
                if let Some(uncopied) = messages.uncopied(ty, &mut walk, demand.span) {
                    self.error_in(demand.owner, demand.span, uncopied_message(uncopied, ty));
                    continue;
                }
                let mut proofs = walk.proofs;
                proofs
                    .extend(KEPT.iter().filter_map(|kept| {
                        self.try_prove_in(demand.owner, *kept, ty, demand.span)
                    }));
                handed.push(CodecArgument {
                    ty: self.resolve_type(ty, demand.span),
                    proofs,
                });
            }
            layouts.codec_sites.insert(index, handed);
        }
        portable
    }

    /// What `item` is handed the codecs of, in its own generics: as settled so far for an item
    /// of this crate, and as its crate wrote it for a linked one, or what of that cannot be
    /// rebuilt here.
    fn codec_needs_of(
        &self,
        item: DefId,
        needs: &CodecNeeds<'tcx>,
    ) -> Result<Vec<Ty<'tcx>>, String> {
        if item.is_local() {
            return Ok(needs.get(&item).cloned().unwrap_or_default());
        }
        let Some(written) = self
            .symbol_of(item)
            .and_then(|symbol| self.linked_codec_needs.get(&symbol))
        else {
            return Ok(Vec::new());
        };
        written
            .iter()
            .map(|ty| super::portable::rebuild(self.tcx, ty))
            .collect()
    }
}
