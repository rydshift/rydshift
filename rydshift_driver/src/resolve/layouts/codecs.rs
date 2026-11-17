//! The codecs of messages generic code is handed. A worker spawned in a generic function whose
//! messages its type parameters choose writes them by the codec of each type parameter, or
//! projection of one, they name, which the function is handed; each call of it hands those of
//! what it puts there, which a generic caller is handed in turn. A codec carries the records a
//! collection keyed by its type keeps, so a decoded collection goes on as the sent one did. A
//! trait's method is handed, by each call of it, the codecs its default and each impl's method
//! need of what its own type parameters build, as it is handed the layouts they need; an impl's
//! record is built with those its methods need of what the impl's type parameters build, and
//! hands them on to each method.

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

use super::{Demand, DemandKind, LayoutNeed, below};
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
        DemandKind::Function { callee, arguments }
        | DemandKind::Member {
            callee, arguments, ..
        } => Some((*callee, arguments)),
        DemandKind::Requirement { method, arguments } => Some((*method, arguments)),
        DemandKind::Impl {
            implementation,
            arguments,
        } => Some((*implementation, arguments)),
        DemandKind::Standard(_) => None,
    }
}

/// Whether a call of the standard library's method at `path` from the program hands the codecs
/// an impl's own needs of what the method's type parameters build; any other standard method's
/// impl holds handles in their place.
pub(in crate::resolve) fn hands_codecs(path: &str) -> bool {
    matches!(
        path,
        "core::iter::traits::iterator::Iterator::fold"
            | "core::iter::traits::iterator::Iterator::try_fold"
    )
}

/// What each function needs the codecs of, and the types methods look up in the table.
pub(super) struct SettledCodecs<'tcx> {
    needs: CodecNeeds<'tcx>,
    pub(super) tabled: Vec<(DefId, Ty<'tcx>)>,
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

    /// What each function needs the codecs of, as what spawns a worker and what calls one
    /// demand them, and the types of both an impl's parameters and its method's own that a
    /// method looks the codec of up in the program's table, which no one hands it whole.
    pub(super) fn codec_needs(
        &self,
        demands: &[Demand<'tcx>],
        spawns: Vec<(DefId, Vec<Ty<'tcx>>)>,
    ) -> SettledCodecs<'tcx> {
        let mut needs: CodecNeeds<'tcx> = FxHashMap::default();
        for (owner, types) in spawns {
            for ty in types {
                for atom in codec_atoms(ty) {
                    add_need(&mut needs, owner, atom);
                }
            }
        }
        let tcx = self.tcx;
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
        // A type of both an impl's parameters and its method's own is looked up in the table.
        let mut tabled = Vec::new();
        for (owner, owned) in &mut needs {
            let Some(_) = self.trait_impl_of(*owner) else {
                continue;
            };
            let parent = tcx.generics_of(*owner).parent_count;
            owned.retain(|need| {
                let mixed = self.mixed_codec(*owner, *need, parent);
                if mixed {
                    tabled.push((*owner, *need));
                }
                !mixed
            });
        }
        // Each impl's method is handed what any call of the trait's method hands, in the method's
        // order, then what its impl's record is built with, which the record's member forwards
        // as it is handed them.
        for (function, method) in &meets {
            let required = method
                .and_then(|method| needs.get(&method).cloned())
                .unwrap_or_default();
            let built = tcx
                .impl_of_assoc(*function)
                .and_then(|implementation| needs.get(&implementation).cloned())
                .unwrap_or_default();
            if required.is_empty() && built.is_empty() {
                continue;
            }
            let met = required
                .iter()
                .map(|need| self.met_codec(*function, *need))
                .chain(built)
                .collect();
            needs.insert(*function, met);
        }
        SettledCodecs { needs, tabled }
    }

    /// Whether `need`, of `owner`, a method of an impl whose parameters are the first `parent`,
    /// is built of both the impl's parameters and the method's own where no call of the trait's
    /// method can name it.
    fn mixed_codec(&self, owner: DefId, need: Ty<'tcx>, parent: usize) -> bool {
        let indices: Vec<u32> = need
            .walk()
            .filter_map(|part| part.as_type())
            .filter_map(|part| match part.kind() {
                TyKind::Param(parameter) => Some(parameter.index),
                _ => None,
            })
            .collect();
        let impl_part = indices.iter().any(|index| usize::try_from(*index).is_ok_and(|index| index < parent));
        let own_part = indices.iter().any(|index| usize::try_from(*index).is_ok_and(|index| index >= parent));
        impl_part
            && own_part
            && self
                .requirement_of(
                    owner,
                    LayoutNeed {
                        ty: need,
                        kind: NeedKind::Hard,
                    },
                )
                .is_none_or(|(required_of, _)| Some(required_of) != self.met_method(owner))
    }

    /// The type parameters `ty` is built of, which key its instances in the program's table.
    pub(super) fn tabled_atoms(ty: Ty<'tcx>) -> Vec<Ty<'tcx>> {
        let mut atoms = Vec::new();
        for part in ty.walk().filter_map(|part| part.as_type()) {
            if matches!(part.kind(), TyKind::Param(_)) && !atoms.contains(&part) {
                atoms.push(part);
            }
        }
        atoms
    }

    /// The codec of `ty`, a type of no parameters the program's table holds for `owner`, with
    /// the proofs of what a decoded value of it keeps.
    pub(super) fn tabled_codec(&self, owner: DefId, ty: Ty<'tcx>, span: rustc_span::Span) -> Option<CodecArgument> {
        let messages = MessageCx {
            resolver: self,
            typing_env: TypingEnv::fully_monomorphized(),
            owner,
            handed: Handed::No,
        };
        let mut walk = Messages::new();
        if let Some(uncopied) = messages.uncopied(ty, &mut walk, span) {
            self.error_in(owner, span, uncopied_message(uncopied, ty));
            return None;
        }
        let mut proofs = walk.proofs;
        proofs.extend(KEPT.iter().filter_map(|kept| self.try_prove_in(owner, *kept, ty, span)));
        Some(CodecArgument {
            ty: self.resolve_type(ty, span),
            proofs,
        })
    }

    /// Settles what each function is handed the codecs of, what each call of one hands, and
    /// what each method looks up in the program's table by the layouts `layout_needs` hands it.
    /// Walks the codec of each type a call of `demands` hands, as the codecs settle them, for
    /// the closures of generic code it reaches, which it records. What does not cross is
    /// reported where the codecs settle.
    pub(super) fn reach_closures(&self, demands: &[Demand<'tcx>], settled: &SettledCodecs<'tcx>) {
        let tcx = self.tcx;
        for demand in demands {
            let Some((callee, arguments)) = codec_callee(&demand.kind) else {
                continue;
            };
            let Ok(callee_needs) = self.codec_needs_of(callee, &settled.needs) else {
                continue;
            };
            let messages = MessageCx {
                resolver: self,
                typing_env: TypingEnv::post_analysis(tcx, demand.owner),
                owner: demand.owner,
                handed: Handed::Codecs,
            };
            for need in callee_needs {
                let ty = self.codec_at(need, arguments, demand.owner);
                let mut walk = Messages::new();
                // Only the closures the walk records are kept: the codecs settle every type again.
                let _uncopied = messages.uncopied(ty, &mut walk, demand.span);
            }
        }
    }

    pub(super) fn settle_codecs(
        &self,
        demands: &[Demand<'tcx>],
        settled: SettledCodecs<'tcx>,
        layout_needs: &super::Needs<'tcx>,
        layouts: &mut Layouts,
    ) -> Vec<(SymbolId, Vec<PortableType>)> {
        let tcx = self.tcx;
        let SettledCodecs { needs, tabled } = settled;
        for (owner, ty) in tabled {
            let span = tcx.def_span(owner);
            let Some(symbol) = self.symbol_of(owner) else {
                continue;
            };
            let atoms = Self::tabled_atoms(ty);
            let Some(keyed) = atoms
                .iter()
                .map(|atom| self.atom_need(owner, *atom, layout_needs, span))
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            let template = self.marked_template(owner, ty, atoms, false, true);
            layouts.tabled_codecs.entry(symbol).or_default().push((
                self.resolve_type(ty, span),
                rydshift_ir::layout::ComposedIdentity {
                    template,
                    atoms: keyed,
                },
            ));
        }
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

    /// Each method of this crate's impls of traits, with the method of a crate's trait it meets,
    /// where it meets one: a standard trait's method is called by the runtime, which hands none.
    fn local_meets(&self) -> Vec<(DefId, Option<DefId>)> {
        let tcx = self.tcx;
        tcx.hir_crate_items(())
            .definitions()
            .filter(|local| tcx.def_kind(*local) == DefKind::AssocFn)
            .filter_map(|local| {
                let function = local.to_def_id();
                let implementation = tcx.impl_of_assoc(function)?;
                matches!(
                    tcx.def_kind(implementation),
                    DefKind::Impl { of_trait: true }
                )
                .then(|| (function, self.met_method(function)))
            })
            .collect()
    }

    /// Adds to what each call of a trait's method hands it the codecs its default and the impls'
    /// methods need of what its own type parameters build, to what an impl's record is built with
    /// those its methods need of what the impl's type parameters build, and to what each impl's
    /// method is handed what any call hands: whether anything was added.
    fn required_codecs(
        &self,
        needs: &mut CodecNeeds<'tcx>,
        meets: &[(DefId, Option<DefId>)],
    ) -> bool {
        let tcx = self.tcx;
        let mut changed = false;
        let known: Vec<(DefId, Vec<Ty<'tcx>>)> = needs
            .iter()
            .map(|(owner, owned)| (*owner, owned.clone()))
            .collect();
        for (owner, owned) in known {
            if let Some(implementation) = self.trait_impl_of(owner) {
                let parent = tcx.generics_of(owner).parent_count;
                for need in owned.iter().filter(|need| below(**need, parent)) {
                    changed |= add_need(needs, implementation, *need);
                }
            }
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
            let required = method
                .and_then(|method| needs.get(&method).cloned())
                .unwrap_or_default();
            for need in required {
                changed |= add_need(needs, *function, self.met_codec(*function, need));
            }
        }
        changed
    }

    /// The impl of a trait `function` is a method of, where it is one.
    fn trait_impl_of(&self, function: DefId) -> Option<DefId> {
        let tcx = self.tcx;
        let implementation = tcx.impl_of_assoc(function)?;
        matches!(
            tcx.def_kind(implementation),
            DefKind::Impl { of_trait: true }
        )
        .then_some(implementation)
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
        // A standard trait's method is met as a crate's is: a call of the program's hands an
        // impl's own the codecs it needs where it is one of `hands_codecs`, and the runtime's
        // own calls hand none, which the impl's method holds handles in place of.
        Some(method)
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
                .chain(
                    GenericArgs::identity_for_item(tcx, function)
                        .iter()
                        .skip(parent),
                ),
        );
        self.codec_at(need, arguments, function)
    }

    /// Whether `owner`, a method of a trait or of an impl of one, needs a codec nothing can hand
    /// it: one of what its own type parameters build where a standard trait's method is called
    /// by the runtime, or one built of the parameters of both its impl and its own.
    fn unhanded_codecs(&self, owner: DefId, types: &[Ty<'tcx>]) -> bool {
        let tcx = self.tcx;
        let implementation = self.trait_impl_of(owner);
        if tcx.trait_of_assoc(owner).is_none() && implementation.is_none() {
            return false;
        }
        // A default of a trait of a crate is the method itself: each call of it hands the codecs
        // of what the trait's arguments build, as of what its own type parameters build.
        if self.met_method(owner) == Some(owner) {
            return false;
        }
        let parent = tcx.generics_of(owner).parent_count;
        let method = self.met_method(owner);
        types.iter().any(|need| {
            if implementation.is_some() && below(*need, parent) {
                return false;
            }
            let Some(method) = method else {
                return true;
            };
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
        // A standard method an impl of the crate meets is required what that impl needs.
        if item.is_local() || needs.contains_key(&item) {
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
