//! What a standard collection built from values is handed beside its values: the proofs its
//! keys or elements hash and compare by, those of what makes a hash map's hashers, and the
//! layouts it sorts them or grows by. A call that builds one and the record of its
//! `FromIterator` both carry them.

use rustc_middle::ty::{TraitRef as RustTraitRef, Ty, TyKind};
use rustc_span::{Span, sym};
use rydshift_ir::call::Proof;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::ProofCx;
use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;
use crate::resolve::paths::std_path;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// Extra evidence an operator on borrowed sets needs to build its owned output.
    pub(super) fn set_operation(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<(Vec<Proof>, Option<LayoutSite>)> {
        if !matches!(
            StdTrait::parse(&std_path(self.resolver.tcx, selected.def_id)),
            Some(StdTrait::Binary(
                BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor | BinaryOp::Sub
            ))
        ) {
            return None;
        }
        let collection = match selected.self_ty().kind() {
            TyKind::Ref(_, collection, _) => *collection,
            _ => return None,
        };
        let TyKind::Adt(adt, arguments) = collection.kind() else {
            return None;
        };
        let kind = match StdType::parse(&std_path(self.resolver.tcx, adt.did())) {
            Some(StdType::HashSet) => CollectionKind::HashSet,
            Some(StdType::BTreeSet) => CollectionKind::BTreeSet,
            Some(_) | None => return None,
        };
        let element = arguments.types().next()?;
        let mut proofs = self.building_proofs(kind, element, span);
        proofs.extend(self.gathered_hasher_proofs(collection, span));
        Some((proofs, self.building_layouts(kind, collection, span)))
    }

    /// The records a collection is built with: how its keys or elements hash and compare.
    fn construction_proofs(
        &self,
        kind: CollectionKind,
        element: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let outer = self.resolver.constructing.replace(true);
        let proofs = self.construction_records(kind, element, span);
        self.resolver.constructing.set(outer);
        proofs
    }

    fn construction_records(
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
            CollectionKind::VecDeque | CollectionKind::LinkedList => Vec::new(),
        }
    }

    /// Proofs of `traits` for what makes the hashers of `collection`, a hash map or set: the
    /// state it keeps, its `S`.
    pub(super) fn hasher_proofs(
        &self,
        collection: Ty<'tcx>,
        traits: &[StdTrait],
        span: Span,
    ) -> Vec<Proof> {
        let TyKind::Adt(adt, arguments) = collection.kind() else {
            return Vec::new();
        };
        let position = match StdType::parse(&std_path(self.resolver.tcx, adt.did())) {
            Some(StdType::HashMap) => 2,
            Some(StdType::HashSet) => 1,
            Some(_) | None => return Vec::new(),
        };
        let Some(state) = arguments.types().nth(position) else {
            return Vec::new();
        };
        traits
            .iter()
            .map(|trait_id| self.prove(*trait_id, state, &[], span))
            .collect()
    }

    /// What a hash map or set gathered from values is built with beside its keys' records: its
    /// state, `S::default()`, and what makes hashers of it.
    pub(super) fn gathered_hasher_proofs(&self, collection: Ty<'tcx>, span: Span) -> Vec<Proof> {
        self.hasher_proofs(
            collection,
            &[StdTrait::Default, StdTrait::BuildHasher],
            span,
        )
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
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => {}
        }
        proofs
    }

    /// What a collection built from values reads the layout of: a map of a tree sorts its
    /// entries, and a set its elements, before it builds its tree; a hash map grows by the size
    /// of its entries, and a deque and a heap by the layout of their elements.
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
            // A list allocates a node for each element, and has no room to grow.
            CollectionKind::LinkedList => return None,
            // A deque and a heap grow as a vector does, by the layout of their elements.
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => {
                return Some(
                    self.resolver
                        .growth_layout_site(self.owner, span, parts.next()?),
                );
            }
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
        // A vector, a boxed or shared slice and a cow of a slice grow the vector that owns their
        // elements.
        if let TyKind::Adt(adt, arguments) = collection.kind()
            && matches!(
                StdType::parse(&std_path(tcx, adt.did())),
                Some(StdType::Vec | StdType::Box | StdType::Rc | StdType::Cow)
            )
        {
            let held = arguments.types().next()?;
            let element = match held.kind() {
                TyKind::Slice(element) => *element,
                _ if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Vec) => held,
                _ => return None,
            };
            return Some((
                Vec::new(),
                Some(self.resolver.growth_layout_site(self.owner, span, element)),
            ));
        }
        // Other standard impls keep their own bounds, such as every field's `Default` and
        // `Extend` for a tuple.
        let (Some(kind), TyKind::Adt(_, arguments)) = (
            CollectionKind::of(&self.ty(collection, span)),
            collection.kind(),
        ) else {
            return None;
        };
        let Some(element) = arguments.types().next() else {
            return Some((Vec::new(), None));
        };
        let mut proofs = self.building_proofs(kind, element, span);
        proofs.extend(self.gathered_hasher_proofs(collection, span));
        Some((proofs, self.building_layouts(kind, collection, span)))
    }
}

impl<'tcx> ProofCx<'_, 'tcx> {
    /// A standard impl of `From` that makes a collection of values, or a vector, is handed what
    /// the collection is built with beside what the impl is bound by: the proofs that build it,
    /// as gathering it builds it, and the layout it reads, as a call of `from` is.
    pub(super) fn converted(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<(Vec<Proof>, Option<LayoutSite>)> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::From) != Some(selected.def_id) {
            return None;
        }
        let collection = selected.self_ty();
        let TyKind::Adt(adt, arguments) = collection.kind() else {
            return None;
        };
        let element = arguments.types().next()?;
        if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Vec) {
            return Some((
                Vec::new(),
                Some(self.resolver.growth_layout_site(self.owner, span, element)),
            ));
        }
        let kind = CollectionKind::of(&self.ty(collection, span))?;
        let mut proofs = self.building_proofs(kind, element, span);
        proofs.extend(self.gathered_hasher_proofs(collection, span));
        Some((proofs, self.building_layouts(kind, collection, span)))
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

    pub(in crate::resolve) fn hasher_proofs(
        &self,
        collection: Ty<'tcx>,
        traits: &[StdTrait],
        span: Span,
    ) -> Vec<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .hasher_proofs(collection, traits, span)
    }

    pub(in crate::resolve) fn gathered_hasher_proofs(
        &self,
        collection: Ty<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .gathered_hasher_proofs(collection, span)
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
