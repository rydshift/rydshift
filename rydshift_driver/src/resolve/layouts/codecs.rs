//! The codecs of messages generic code is handed. A worker spawned in a generic function whose
//! messages its type parameters choose writes them by the codec of each type parameter, or
//! projection of one, they name, which the function is handed; each call of it hands those of
//! what it puts there, which a generic caller is handed in turn. A codec carries the records a
//! collection keyed by its type keeps, so a decoded collection goes on as the sent one did. A
//! trait's method is handed, by each call of it, the codecs its default and each impl's method
//! need of what its own type parameters build, as it is handed the layouts they need.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, EarlyBinder, GenericArgs, GenericArgsRef, Ty, TyKind, TypingEnv, Unnormalized,
};
use rydshift_ir::layout::{CodecArgument, Layouts};
use rydshift_ir::link::{NeedKind, PortableType};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;

use super::{Demand, DemandKind, LayoutNeed};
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

/// The function a demand calls the codecs of, at the arguments it calls it with: a function of
/// a crate, the impl's method or the default a call of a trait's method selects, or the trait's
/// method a call through its trait reaches.
fn codec_callee<'tcx>(kind: &DemandKind<'tcx>) -> Option<(DefId, GenericArgsRef<'tcx>)> {
    match kind {
        DemandKind::Function { callee, arguments } | DemandKind::Member { callee, arguments, .. } => {
            Some((*callee, arguments))
        }
        DemandKind::Requirement { method, arguments } => Some((*method, arguments)),
        DemandKind::Standard(_) | DemandKind::Impl { .. } => None,
    }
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
        let meets = self.local_meets();
        loop {
            let mut changed = self.required_codecs(&mut needs, &meets);
            for demand in demands {
                let Some((callee, arguments)) = codec_callee(&demand.kind) else {
                    continue;
                };
                // A linked crate's needs that cannot be rebuilt are reported at the site below.
                let Ok(callee_needs) = self.codec_needs_of(callee, &needs) else {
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
        // Each impl's method that meets a trait's method is handed what any call of the method
        // hands, in the method's order, which the record's member forwards as it is handed it.
        for (function, method) in &meets {
            let Some(required) = needs.get(method).cloned() else {
                continue;
            };
            let met = required
                .iter()
                .map(|need| self.met_codec(*function, *need))
                .collect();
            needs.insert(*function, met);
        }
        let tcx = self.tcx;
        let mut portable = Vec::new();
        for (owner, types) in &needs {
            let span = tcx.def_span(*owner);
            if self.unhanded_codecs(*owner, types) {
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
            let Some((callee, arguments)) = codec_callee(&demand.kind) else {
                continue;
            };
            let callee_needs = match self.codec_needs_of(callee, &needs) {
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

    /// Each method of an impl of a trait of a crate this crate defines, with the trait's method
    /// it meets.
    fn local_meets(&self) -> Vec<(DefId, DefId)> {
        let tcx = self.tcx;
        tcx.hir_crate_items(())
            .definitions()
            .filter(|local| tcx.def_kind(*local) == DefKind::AssocFn)
            .filter_map(|local| {
                let function = local.to_def_id();
                tcx.impl_of_assoc(function)?;
                let method = tcx.associated_item(function).trait_item_def_id()?;
                self.is_user(method).then_some((function, method))
            })
            .collect()
    }

    /// Adds to what each call of a trait's method hands it the codecs its default and the impls'
    /// methods need of what its own type parameters build, and to what each impl's method is
    /// handed what any call hands: whether anything was added.
    fn required_codecs(&self, needs: &mut CodecNeeds<'tcx>, meets: &[(DefId, DefId)]) -> bool {
        let mut changed = false;
        let known: Vec<(DefId, Vec<Ty<'tcx>>)> =
            needs.iter().map(|(owner, owned)| (*owner, owned.clone())).collect();
        for (owner, owned) in known {
            let Some(method) = self.met_method(owner) else {
                continue;
            };
            for need in owned {
                let Some((required_of, required)) = self.requirement_of(
                    owner,
                    LayoutNeed {
                        ty: need,
                        kind: NeedKind::Hard,
                    },
                ) else {
                    continue;
                };
                if required_of == method {
                    changed |= add_need(needs, method, required.ty);
                }
            }
        }
        for (function, method) in meets {
            let required = needs.get(method).cloned().unwrap_or_default();
            for need in required {
                changed |= add_need(needs, *function, self.met_codec(*function, need));
            }
        }
        changed
    }

    /// The method of a trait of a crate that `function` meets: itself where it is a trait's
    /// method or default, the method an impl's method is for otherwise.
    fn met_method(&self, function: DefId) -> Option<DefId> {
        let tcx = self.tcx;
        let method = if tcx.trait_of_assoc(function).is_some() {
            function
        } else {
            tcx.impl_of_assoc(function)?;
            tcx.associated_item(function).trait_item_def_id()?
        };
        self.is_user(method).then_some(method)
    }

    /// `need`, written in the generics of the trait's method `function` meets, in `function`'s:
    /// the trait's arguments as the impl gives them, then its own parameters.
    fn met_codec(&self, function: DefId, need: Ty<'tcx>) -> Ty<'tcx> {
        let tcx = self.tcx;
        let Some(trait_ref) = tcx
            .impl_of_assoc(function)
            .and_then(|implementation| tcx.impl_opt_trait_ref(implementation))
        else {
            return need;
        };
        let parent = tcx.generics_of(function).parent_count;
        let arguments = tcx.mk_args_from_iter(
            trait_ref
                .instantiate_identity()
                .skip_normalization()
                .args
                .iter()
                .chain(GenericArgs::identity_for_item(tcx, function).iter().skip(parent)),
        );
        self.codec_at(need, arguments, function)
    }

    /// Whether `owner`, a method of a trait or of an impl of one, needs a codec no call of the
    /// trait's method can hand it: a standard trait's, whose record is the runtime's, or one of
    /// what an impl's own type parameters build, which its record would have to be built with.
    fn unhanded_codecs(&self, owner: DefId, types: &[Ty<'tcx>]) -> bool {
        let tcx = self.tcx;
        let through_trait = tcx.trait_of_assoc(owner).is_some()
            || tcx.impl_of_assoc(owner).is_some_and(|implementation| {
                matches!(
                    tcx.def_kind(implementation),
                    DefKind::Impl { of_trait: true }
                )
            });
        if !through_trait {
            return false;
        }
        let Some(method) = self.met_method(owner) else {
            return true;
        };
        types.iter().any(|need| {
            self.requirement_of(
                owner,
                LayoutNeed {
                    ty: *need,
                    kind: NeedKind::Hard,
                },
            )
            .is_none_or(|(required_of, _)| required_of != method)
        })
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
