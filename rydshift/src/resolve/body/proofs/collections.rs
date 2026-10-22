//! What a standard collection built from values is handed beside its values: the proofs its
//! keys or elements hash and compare by, and the layouts it sorts them or grows by. A call that
//! builds one and the record of its `FromIterator` both carry them.

use rustc_middle::ty::{TraitRef as RustTraitRef, Ty, TyKind};
use rustc_span::{Span, sym};

use super::ProofCx;
use crate::ir::call::Proof;
use crate::ir::layout::LayoutSite;
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::collection::CollectionKind;
use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The records a collection is built with: how its keys or elements hash and compare.
    fn construction_proofs(
        &self,
        kind: CollectionKind,
        element: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match kind {
            CollectionKind::HashMap | CollectionKind::HashSet => vec![
                self.prove(StdTrait::Hash, element, &[], span),
                self.prove(StdTrait::PartialEq, element, &[], span),
            ],
            CollectionKind::BTreeMap | CollectionKind::BTreeSet => {
                vec![self.prove(StdTrait::Ord, element, &[], span)]
            }
            // A heap compares by `PartialOrd::le`, `ge` and `lt`.
            CollectionKind::BinaryHeap => {
                vec![self.prove(StdTrait::PartialOrd, element, &[], span)]
            }
            CollectionKind::VecDeque => Vec::new(),
        }
    }

    /// The records a collection built from values is handed: how it orders or hashes them,
    /// and for a map or a set of the tree, how it sorts them and tells equal ones apart, which
    /// it does once before it builds the tree.
    fn building_proofs(&self, kind: CollectionKind, element: Ty<'tcx>, span: Span) -> Vec<Proof> {
        let mut proofs = self.construction_proofs(kind, element, span);
        match kind {
            CollectionKind::BTreeMap => {
                proofs.push(self.prove(StdTrait::PartialEq, element, &[], span));
            }
            CollectionKind::BTreeSet => {
                proofs.push(self.prove(StdTrait::PartialOrd, element, &[], span));
                proofs.push(self.prove(StdTrait::PartialEq, element, &[], span));
            }
            CollectionKind::HashMap
            | CollectionKind::HashSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap => {}
        }
        proofs
    }

    /// What a collection built from values reads the layout of: a map of a tree sorts its
    /// entries, and a set its elements, before it builds its tree; a hash map grows by the size
    /// of its entries.
    fn building_layouts(
        &self,
        kind: CollectionKind,
        collection: Ty<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(_, arguments) = collection.kind() else {
            return None;
        };
        let mut parts = arguments.types();
        let sorted = match kind {
            CollectionKind::BTreeMap => {
                let (key, value) = parts.next().zip(parts.next())?;
                Ty::new_tup(tcx, &[key, value])
            }
            CollectionKind::BTreeSet => parts.next()?,
            // A hash map reads the size of its entries, to grow as Rust's does.
            CollectionKind::HashMap => {
                let (key, value) = parts.next().zip(parts.next())?;
                return Some(self.resolver.growth_layout_site(
                    self.owner,
                    span,
                    Ty::new_tup(tcx, &[key, value]),
                ));
            }
            CollectionKind::HashSet => {
                return Some(
                    self.resolver
                        .growth_layout_site(self.owner, span, parts.next()?),
                );
            }
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => return None,
        };
        Some(
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(vec![sorted])),
        )
    }

    /// A standard impl of `FromIterator` into a collection, or into an `Option` or a `Result`
    /// of one, is handed what the collection is built with in place of what the impl is bound
    /// by: the proofs that build it and the layouts it reads, as `collect` is.
    pub(super) fn collected(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<(Vec<Proof>, Option<LayoutSite>)> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::FromIterator) != Some(selected.def_id) {
            return None;
        }
        let collection = match selected.self_ty().kind() {
            TyKind::Adt(adt, arguments)
                if [sym::Option, sym::Result]
                    .into_iter()
                    .any(|item| tcx.is_diagnostic_item(item, adt.did())) =>
            {
                arguments.types().next()?
            }
            _ => selected.self_ty(),
        };
        // Any other collection is built with nothing beside its values.
        let (Some(kind), TyKind::Adt(_, arguments)) = (
            CollectionKind::of(&self.ty(collection, span)),
            collection.kind(),
        ) else {
            return Some((Vec::new(), None));
        };
        let Some(element) = arguments.types().next() else {
            return Some((Vec::new(), None));
        };
        Some((
            self.building_proofs(kind, element, span),
            self.building_layouts(kind, collection, span),
        ))
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(in crate::resolve) fn construction_proofs(
        &self,
        kind: CollectionKind,
        element: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .construction_proofs(kind, element, span)
    }

    pub(in crate::resolve) fn building_proofs(
        &self,
        kind: CollectionKind,
        element: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner).building_proofs(kind, element, span)
    }

    pub(in crate::resolve) fn building_layouts(
        &self,
        kind: CollectionKind,
        collection: Ty<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .building_layouts(kind, collection, span)
    }
}
