//! The needs an item's declaration states, apart from any body, gathered by owner.

use std::collections::{BTreeMap, BTreeSet};

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::Ty;
use rustc_middle::ty::fast_reject::SimplifiedType;
use rustc_span::Span;
use rydshift_ir::island::classification::Owner;
use rydshift_ir::need::Need;
use rydshift_ir::symbol::SymbolId;

use super::super::Resolver;
use super::scan::{Built, type_needs};

/// The needs found so far: by owner, each at most once per place.
#[derive(Clone)]
pub(super) struct Found<'r, 'tcx> {
    pub(super) resolver: &'r Resolver<'tcx>,
    pub(super) sites: BTreeMap<Owner, Vec<(Need, Span)>>,
    /// For each function, constant and static of the crate, what names it.
    pub(super) named: BTreeMap<SymbolId, BTreeSet<Owner>>,
    /// For each struct, enum and union of the crate, what reaches its representation, and
    /// where it first does.
    pub(super) touched: BTreeMap<SymbolId, BTreeMap<Owner, Span>>,
    /// For each struct, enum and union of the crate, what has a value of it.
    pub(super) mentioned: BTreeMap<SymbolId, BTreeSet<Owner>>,
    /// The structs and enums of the crate the address of a value of may be read.
    pub(super) addressed: BTreeSet<SymbolId>,
    /// For each trait and type, what reaches the type's impl of it through the trait; and for
    /// each trait, what reaches any impl of it so.
    pub(super) bound: FxHashMap<(DefId, SimplifiedType), BTreeSet<Owner>>,
    pub(super) bound_trait: FxHashMap<DefId, BTreeSet<Owner>>,
    /// For each struct and enum of the crate, what builds a value of it of fields alone.
    pub(super) built: BTreeMap<SymbolId, Vec<(Owner, Built)>>,
}

impl<'tcx> Found<'_, 'tcx> {
    pub(super) fn add(&mut self, def: LocalDefId, sites: impl IntoIterator<Item = (Need, Span)>) {
        let mut sites = sites.into_iter().peekable();
        if sites.peek().is_none() {
            return;
        }
        let known = self.sites.entry(self.owner(def)).or_default();
        for site in sites {
            if !known.contains(&site) {
                known.push(site);
            }
        }
    }

    pub(super) fn ty(&mut self, def: LocalDefId, ty: Ty<'tcx>, span: Span) {
        let mut sites = Vec::new();
        type_needs(self.resolver.tcx, ty, span, &mut sites);
        self.add(def, sites);
    }

    /// The type of the constant, static, alias or associated type `def`.
    fn declared_type(&mut self, def: LocalDefId) {
        let tcx = self.resolver.tcx;
        self.ty(
            def,
            tcx.type_of(def).instantiate_identity().skip_normalization(),
            tcx.def_span(def),
        );
    }

    /// The signature of the function `def`. Its parameters are read off its body, where each
    /// has its own place; one without a body has only the place of its declaration.
    fn signature(&mut self, def: LocalDefId, has_body: bool) {
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def).instantiate_identity().skip_normalization(),
        );
        let span = tcx.def_span(def);
        self.ty(def, signature.output(), span);
        if !has_body {
            for input in signature.inputs() {
                self.ty(def, *input, span);
            }
        }
    }

    fn associated(&mut self, owner: LocalDefId) {
        let tcx = self.resolver.tcx;
        for associated in tcx.associated_items(owner).in_definition_order() {
            let Some(local) = associated.def_id.as_local() else {
                continue;
            };
            let has_value = associated.defaultness(tcx).has_value();
            match tcx.def_kind(local) {
                DefKind::AssocFn => self.signature(local, has_value),
                DefKind::AssocConst => self.declared_type(local),
                DefKind::AssocTy if has_value => self.declared_type(local),
                _ => {}
            }
        }
    }

    /// What the declaration of `def` says, apart from any body.
    pub(super) fn declaration(&mut self, def: LocalDefId) {
        let tcx = self.resolver.tcx;
        let span = tcx.def_span(def);
        match tcx.def_kind(def) {
            DefKind::Union => self.add(def, [(Need::Union, span)]),
            DefKind::ForeignMod | DefKind::ForeignTy | DefKind::GlobalAsm => {
                self.add(def, [(Need::ForeignItem, span)]);
            }
            DefKind::Fn => self.signature(def, true),
            DefKind::Const | DefKind::Static { .. } | DefKind::TyAlias => self.declared_type(def),
            // A type of the platform's is its own, and none of its fields is translated.
            DefKind::Struct if self.resolver.is_host_type(def.to_def_id()) => {}
            DefKind::Struct | DefKind::Enum => {
                for field in tcx.adt_def(def).all_fields() {
                    let Some(local) = field.did.as_local() else {
                        continue;
                    };
                    self.ty(
                        def,
                        tcx.type_of(local)
                            .instantiate_identity()
                            .skip_normalization(),
                        tcx.def_span(local),
                    );
                }
            }
            DefKind::Trait => self.associated(def),
            DefKind::Impl { .. } => {
                self.declared_type(def);
                if let Some(trait_ref) = tcx.impl_opt_trait_ref(def) {
                    let trait_ref = trait_ref.instantiate_identity().skip_normalization();
                    for argument in trait_ref.args.types() {
                        self.ty(def, argument, span);
                    }
                }
                self.associated(def);
            }
            _ => {}
        }
    }
}
