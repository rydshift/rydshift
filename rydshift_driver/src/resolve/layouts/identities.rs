//! The identities of composed types (`rydshift_ir::layout::ComposedIdentity`). rustc's hash of a
//! type is no function of its parts' hashes, so a back end that composes layouts cannot compose
//! it. Each composed type whose identity generic code reads is a template instead: the type as
//! its item writes it and the atoms its instances differ by. Each crate tabulates rustc's
//! identity of every instance of a template its code instantiates, from rustc's own
//! monomorphization, and the crate that builds the program hands the runtime every crate's.

use std::collections::BTreeMap;

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId};
use rustc_middle::mono::MonoItem;
use rustc_middle::traits::ImplSource;
use rustc_middle::ty::{EarlyBinder, GenericArgsRef, TraitRef, Ty, TypingEnv, Unnormalized};
use rustc_span::Span;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::layout::{ArgumentLayout, ComposedIdentity, IdentityEntry};
use rydshift_ir::link::{NeedKind, PortableTemplate};

use super::composed::holds_const_parameter;
use super::{LayoutNeed, Needs, portable};
use crate::resolve::Resolver;

/// Whether `need` is handed whole even where the back end composes layouts: the identity of a
/// type that holds a const parameter, which its atoms' identities and its template do not key.
pub(super) fn composed_whole(need: LayoutNeed<'_>) -> bool {
    need.kind == NeedKind::Whole && holds_const_parameter(need.ty)
}

/// A composed type of `owner`'s generics whose identity generic code reads.
pub(in crate::resolve) struct Template<'tcx> {
    pub(super) owner: DefId,
    pub(super) ty: Ty<'tcx>,
    pub(super) atoms: Vec<Ty<'tcx>>,
    pub(super) template: TypeIdentity,
    /// Whether generic code is handed the layout of its instances from the table.
    pub(super) laid_out: bool,
    /// Whether generic code is handed the codec of its instances from the table.
    pub(super) coded: bool,
    /// The associated type generic over parameters of its own a bound of which `owner`, an
    /// impl, proves, whose own parameters `ty` names past the impl's: its instances are those of
    /// the uses of the type's bounds (`associated_table.rs`).
    pub(super) associated: Option<DefId>,
}

/// The entries of the program's table, by what each is looked up by.
pub(super) type Entries = BTreeMap<(TypeIdentity, Vec<TypeIdentity>), IdentityEntry>;

/// Adds `entry` to `entries`, with the layout any entry of its key has.
pub(in crate::resolve) fn add_entry(entries: &mut Entries, entry: IdentityEntry) {
    let key = (entry.template, entry.atoms.clone());
    match entries.get_mut(&key) {
        Some(known) => {
            if known.layout.is_none() {
                known.layout = entry.layout;
            }
            if known.codec.is_none() {
                known.codec = entry.codec;
            }
        }
        None => {
            entries.insert(key, entry);
        }
    }
}

/// What a crate's templates settle to: those of its own items, for the crates that link it, and
/// rustc's identity of each instance of any template its own code instantiates.
pub(in crate::resolve) struct Identities {
    pub templates: Vec<PortableTemplate>,
    pub entries: Vec<IdentityEntry>,
}

impl<'tcx> Resolver<'tcx> {
    /// What the identity of `ty`, a composed type of `owner`'s generics, is looked up by, which
    /// the crate tabulates.
    pub(super) fn composed_identity(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<ComposedIdentity> {
        let atoms = self.atoms(owner, ty);
        let layouts = atoms
            .iter()
            .map(|atom| self.atom_need(owner, *atom, needs, span))
            .collect::<Option<Vec<_>>>()?;
        let template = self.template(owner, ty, atoms, false);
        Some(ComposedIdentity {
            template,
            atoms: layouts,
        })
    }

    /// What the layout of `ty`, a type of `owner`'s generics no layout of its parts composes,
    /// is looked up by in the table: its template, and `layouts`, what the site hands of
    /// `atoms`, the parameters it is built of.
    pub(super) fn tabled_layout(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        atoms: Vec<Ty<'tcx>>,
        layouts: Vec<ArgumentLayout>,
    ) -> ComposedIdentity {
        ComposedIdentity {
            template: self.template(owner, ty, atoms, true),
            atoms: layouts,
        }
    }

    /// The template of `ty`, of `owner`'s generics and keyed by `atoms`, which the crate
    /// tabulates, its layouts too where `laid_out` says.
    fn template(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        atoms: Vec<Ty<'tcx>>,
        laid_out: bool,
    ) -> TypeIdentity {
        self.marked_template(owner, ty, atoms, laid_out, false)
    }

    /// The template of `ty`, as `template`, its codecs too where `coded` says.
    pub(super) fn marked_template(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        atoms: Vec<Ty<'tcx>>,
        laid_out: bool,
        coded: bool,
    ) -> TypeIdentity {
        self.owned_template((owner, None), ty, atoms, laid_out, coded)
    }

    /// The template of `ty`, as `marked_template`, of `owner` and, where it is one of the proof
    /// of a bound of an associated type generic over parameters of its own, that type.
    pub(super) fn owned_template(
        &self,
        (owner, associated): (DefId, Option<DefId>),
        ty: Ty<'tcx>,
        atoms: Vec<Ty<'tcx>>,
        laid_out: bool,
        coded: bool,
    ) -> TypeIdentity {
        let template = TypeIdentity(self.tcx.type_id_hash(ty).as_u128());
        let mut templates = self.identity_templates.borrow_mut();
        match templates.iter_mut().find(|known| {
            known.owner == owner
                && known.associated == associated
                && known.ty == ty
                && known.atoms == atoms
        }) {
            Some(known) => {
                known.laid_out |= laid_out;
                known.coded |= coded;
            }
            None => templates.push(Template {
                owner,
                ty,
                atoms,
                template,
                laid_out,
                coded,
                associated,
            }),
        }
        template
    }

    /// The crate's templates, and rustc's identity of each instance of its own and its linked
    /// crates' its code instantiates.
    pub(in crate::resolve) fn settle_identities(&self) -> Identities {
        let own = std::mem::take(&mut *self.identity_templates.borrow_mut());
        let mut templates: Vec<PortableTemplate> = own
            .iter()
            .filter_map(|template| {
                Some(PortableTemplate {
                    owner: self.symbol_of(template.owner)?,
                    template: template.template,
                    ty: portable::portable(self.tcx, template.ty),
                    atoms: template
                        .atoms
                        .iter()
                        .map(|atom| portable::portable(self.tcx, *atom))
                        .collect(),
                    laid_out: template.laid_out,
                    coded: template.coded,
                    associated: match template.associated {
                        Some(associated) => Some(self.symbol_of(associated)?),
                        None => None,
                    },
                })
            })
            .collect();
        templates.sort_by_key(|template| (template.owner, template.template));
        let mut entries = Entries::new();
        // rustc's monomorphization stops the session at an error already reported, which the
        // build fails of anyway; it is not run then, so every error is reported.
        let reported = self.tcx.dcx().has_errors().is_some();
        if !reported && (!own.is_empty() || !self.linked_templates.is_empty()) {
            self.tabulate(&own, &mut entries);
        }
        Identities {
            templates,
            entries: entries.into_values().collect(),
        }
    }

    /// Adds rustc's identity of each instance of `own`'s and the linked crates' templates that
    /// a function rustc monomorphizes in this crate is written in.
    fn tabulate(&self, own: &[Template<'tcx>], entries: &mut Entries) {
        let tcx = self.tcx;
        let partitions = tcx.collect_and_partition_mono_items(());
        let declarations = self.tabled_declarations(own);
        let mut instantiated = FxHashSet::default();
        for unit in partitions.codegen_units {
            for item in unit.items().keys() {
                let MonoItem::Fn(instance) = item else {
                    continue;
                };
                for (owner, arguments) in self.instance_owners(instance.def_id(), instance.args) {
                    if instantiated.insert((owner, arguments)) {
                        self.tabulate_owner(own, owner, arguments, entries);
                    }
                }
                if !declarations.is_empty() {
                    self.tabulate_uses(own, &declarations, *instance, &mut instantiated, entries);
                }
            }
        }
    }

    /// The items whose generics a monomorphized function `def` at `arguments` is written in, each
    /// at its own arguments: the function a closure is written in, and an impl its method is of,
    /// or the impl that meets a provided method of its trait.
    fn instance_owners(
        &self,
        def: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> Vec<(DefId, GenericArgsRef<'tcx>)> {
        let tcx = self.tcx;
        // An item's own arguments come first in those of what is written in it.
        let own = |owner: DefId| {
            arguments
                .get(..tcx.generics_of(owner).count())
                .map(|written| (owner, tcx.mk_args(written)))
        };
        let root = tcx.typeck_root_def_id(def);
        let mut owners: Vec<_> = own(root).into_iter().collect();
        if tcx.def_kind(root) != DefKind::AssocFn {
            return owners;
        }
        let container = tcx.parent(root);
        match tcx.def_kind(container) {
            DefKind::Impl { .. } => owners.extend(own(container)),
            DefKind::Trait => {
                let trait_ref = TraitRef::from_assoc(tcx, container, arguments);
                let selected = tcx.codegen_select_candidate(
                    TypingEnv::fully_monomorphized().as_query_input(trait_ref),
                );
                if let Ok(ImplSource::UserDefined(implementation)) = selected {
                    owners.push((implementation.impl_def_id, implementation.args));
                }
            }
            _ => {}
        }
        owners
    }

    /// Adds rustc's identity of each template of `owner` at `arguments`.
    fn tabulate_owner(
        &self,
        own: &[Template<'tcx>],
        owner: DefId,
        arguments: GenericArgsRef<'tcx>,
        entries: &mut Entries,
    ) {
        // A template of the proof of an associated type's bound is tabulated by its uses.
        for template in own
            .iter()
            .filter(|template| template.owner == owner && template.associated.is_none())
        {
            self.tabulate_instance(
                owner,
                Tabulated {
                    template: template.template,
                    ty: template.ty,
                    atoms: &template.atoms,
                    laid_out: template.laid_out,
                    coded: template.coded,
                },
                arguments,
                entries,
            );
        }
        if owner.is_local() {
            return;
        }
        let Some(symbol) = self.symbol_of(owner) else {
            return;
        };
        for template in self
            .linked_templates
            .iter()
            .filter(|template| template.owner == symbol && template.associated.is_none())
        {
            let rebuilt = portable::rebuilt::rebuild(self.tcx, &template.ty).and_then(|ty| {
                template
                    .atoms
                    .iter()
                    .map(|atom| portable::rebuilt::rebuild(self.tcx, atom))
                    .collect::<Result<Vec<_>, _>>()
                    .map(|atoms| (ty, atoms))
            });
            match rebuilt {
                Ok((ty, atoms)) => self.tabulate_instance(
                    owner,
                    Tabulated {
                        template: template.template,
                        ty,
                        atoms: &atoms,
                        laid_out: template.laid_out,
                        coded: template.coded,
                    },
                    arguments,
                    entries,
                ),
                Err(written) => self.error(
                    self.tcx.def_span(CRATE_DEF_ID),
                    format!(
                        "rydshift: the identity of a type with `{written}` in it, which a crate this one links reads in generic code that this one instantiates, cannot be rebuilt here"
                    ),
                ),
            }
        }
    }

    /// Adds rustc's identity of the template `tabulated` of `owner` at `arguments`, and its
    /// layout where the template is laid out.
    pub(super) fn tabulate_instance(
        &self,
        owner: DefId,
        tabulated: Tabulated<'_, 'tcx>,
        arguments: GenericArgsRef<'tcx>,
        entries: &mut Entries,
    ) {
        let Tabulated {
            template,
            ty,
            atoms,
            laid_out,
            coded,
        } = tabulated;
        let tcx = self.tcx;
        let instance = |written: Ty<'tcx>| {
            let instantiated = EarlyBinder::bind(tcx, written)
                .instantiate(tcx, arguments)
                .skip_normalization();
            let normalized = tcx
                .try_normalize_erasing_regions(
                    TypingEnv::fully_monomorphized(),
                    Unnormalized::new_wip(instantiated),
                )
                .ok();
            if normalized.is_none() {
                self.error(
                    tcx.def_span(owner),
                    format!(
                        "rydshift: `{instantiated}`, an instance of a type whose identity this item reads, does not normalize"
                    ),
                );
            }
            normalized
        };
        let identity = |concrete: Ty<'tcx>| TypeIdentity(tcx.type_id_hash(concrete).as_u128());
        let Some(atoms) = atoms
            .iter()
            .map(|atom| instance(*atom).map(identity))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let Some(concrete) = instance(ty) else {
            return;
        };
        let layout = if laid_out {
            let span = tcx.def_span(owner);
            let Some(layout) =
                self.type_layout(owner, TypingEnv::fully_monomorphized(), concrete, span)
            else {
                return;
            };
            Some(layout)
        } else {
            None
        };
        let codec = if coded {
            let Some(codec) = self.tabled_codec(owner, concrete, tcx.def_span(owner)) else {
                return;
            };
            Some(codec)
        } else {
            None
        };
        add_entry(
            entries,
            IdentityEntry {
                template,
                atoms,
                identity: identity(concrete),
                layout,
                codec,
            },
        );
    }
}

/// A template one instance of which is tabulated.
pub(super) struct Tabulated<'atoms, 'tcx> {
    pub(super) template: TypeIdentity,
    pub(super) ty: Ty<'tcx>,
    pub(super) atoms: &'atoms [Ty<'tcx>],
    pub(super) laid_out: bool,
    pub(super) coded: bool,
}
