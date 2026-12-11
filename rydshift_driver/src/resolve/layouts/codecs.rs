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
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, EarlyBinder, GenericArgsRef, Ty, TyKind, TypeVisitableExt, TypingEnv, Unnormalized,
};
use rydshift_ir::layout::{CodecArgument, HandedCodec, Layouts};
use rydshift_ir::link::{NeedKind, PortableType};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;

use super::{Demand, DemandKind, LayoutNeed, ProvedAssociated};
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

pub(super) type CodecNeeds<'tcx> = FxHashMap<DefId, Vec<Ty<'tcx>>>;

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
    /// The atoms an impl's record looks the codec of up in the program's table for a site of the
    /// proof of a bound of an associated type, built of the type's own parameters, by the impl.
    pub(super) associated: Vec<(DefId, ProvedAssociated, Ty<'tcx>)>,
}

pub(super) fn add_need<'tcx>(needs: &mut CodecNeeds<'tcx>, owner: DefId, need: Ty<'tcx>) -> bool {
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
    pub(super) fn codec_at(
        &self,
        need: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        owner: DefId,
    ) -> Ty<'tcx> {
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
        let mut associated = Vec::new();
        if spawns.is_empty() && self.linked_crates.is_empty() {
            return SettledCodecs {
                needs,
                tabled: Vec::new(),
                associated,
            };
        }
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
                        if !self.past_owner(demand.owner, atom) {
                            changed |= add_need(&mut needs, demand.owner, atom);
                            continue;
                        }
                        // Built of an associated type's own parameters, a bound of which the
                        // site proves: each use of the bound hands it, or, built of the impl's
                        // too, or another crate's declaration requiring it of no use, the impl's
                        // record looks it up in the program's table (`associated_table.rs`).
                        let Some(proved) = demand.associated else {
                            continue;
                        };
                        let required = match self.to_declaration(demand.owner, proved, atom) {
                            Some(moved) if proved.declaration.is_local() => {
                                changed |= add_need(&mut needs, proved.declaration, moved);
                                true
                            }
                            Some(moved) => self
                                .codec_needs_of(proved.declaration, &needs)
                                .is_ok_and(|required| required.contains(&moved)),
                            None => false,
                        };
                        let entry = (demand.owner, proved, atom);
                        if !required && !associated.contains(&entry) {
                            associated.push(entry);
                        }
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
        SettledCodecs {
            needs,
            tabled,
            associated,
        }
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
        let impl_part = indices
            .iter()
            .any(|index| usize::try_from(*index).is_ok_and(|index| index < parent));
        let own_part = indices
            .iter()
            .any(|index| usize::try_from(*index).is_ok_and(|index| index >= parent));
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
    pub(super) fn tabled_codec(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        span: rustc_span::Span,
    ) -> Option<CodecArgument> {
        let _declaration = self.declaring(owner);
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
        proofs.extend(
            KEPT.iter()
                .filter_map(|kept| self.try_prove_in(owner, *kept, ty, span)),
        );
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
                if self.past_owner(demand.owner, ty) {
                    continue;
                }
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
        (layout_needs, requirements): (&super::Needs<'tcx>, &super::Needs<'tcx>),
        layouts: &mut Layouts,
    ) -> Vec<(SymbolId, Vec<PortableType>)> {
        let tcx = self.tcx;
        let SettledCodecs {
            needs,
            tabled,
            associated,
        } = settled;
        for (owner, proved, atom) in associated {
            self.tabled_past_codec((owner, proved), atom, (layout_needs, requirements), layouts);
        }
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
            let declaration = self.declaring(owner);
            let resolved = self.resolve_type(ty, span);
            drop(declaration);
            layouts.tabled_codecs.entry(symbol).or_default().push((
                resolved,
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
            let declaration = self.declaring(*owner);
            layouts.codecs.insert(
                symbol,
                types
                    .iter()
                    .map(|ty| self.resolve_type(*ty, span))
                    .collect(),
            );
            drop(declaration);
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
            let _settling = self.settling(demand);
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
                // As a layout (`needs.rs`): a concrete type that does not normalize is a
                // requirement of an impl the call does not select.
                let exists = ty.has_param()
                    || tcx
                        .try_normalize_erasing_regions(
                            messages.typing_env,
                            Unnormalized::new_wip(ty),
                        )
                        .is_ok();
                if !exists {
                    handed.push(HandedCodec::Unread);
                    continue;
                }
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
                let ty = self.resolving_demand(demand, || self.resolve_type(ty, demand.span));
                handed.push(HandedCodec::Of(CodecArgument { ty, proofs }));
            }
            layouts.codec_sites.insert(index, handed);
        }
        portable
    }
}
