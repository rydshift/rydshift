//! Proofs of standard traits whose records carry what the trait itself does not ask for: the
//! name `PhantomData`'s `Debug` writes, the proofs and layout an empty collection is built with,
//! and how what `into_iter` makes is stepped.

use rustc_middle::ty::{IsRigid, TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt};
use rustc_span::{Span, sym};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::StdAssociatedType;

use super::super::super::paths::std_path;
use super::ProofCx;
use crate::resolve::layouts::DemandKind;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The proof of `PhantomData<T>: Debug`, which prints the name of `T`. Generic code is not
    /// given the names of its type parameters, so there `T` must name no parameter.
    pub(super) fn phantom_debug(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<ProofSource> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return None;
        };
        if tcx.get_diagnostic_item(sym::Debug) != Some(selected.def_id)
            || tcx.lang_items().phantom_data() != Some(adt.did())
        {
            return None;
        }
        let marked = arguments.type_at(0);
        // Generic code is handed the name with the layout of what it marks.
        if marked.has_param() {
            return Some(ProofSource::HandedTypeName(self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Standard(vec![marked]),
            )));
        }
        Some(ProofSource::TypeName(rustc_const_eval::util::type_name(
            tcx, marked,
        )))
    }

    /// The proof of `Iterator` of what a standard impl of `IntoIterator` makes, which its record
    /// steps. None where the impl's bounds already prove it: the impl every iterator has.
    pub(super) fn made_iterator_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        nested: &[Proof],
        span: Span,
    ) -> Option<Proof> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::IntoIterator) != Some(selected.def_id) {
            return None;
        }
        let into_iter = tcx
            .associated_item_def_ids(selected.def_id)
            .iter()
            .copied()
            .find(|associated| {
                StdAssociatedType::parse(tcx.item_name(*associated).as_str())
                    == Some(StdAssociatedType::IntoIter)
            })?;
        let made = self.normalize(Ty::new_projection(
            tcx,
            IsRigid::No,
            into_iter,
            selected.args,
        ));
        let iterator = tcx.get_diagnostic_item(sym::Iterator)?;
        let proof = self.selected_proof(RustTraitRef::new(tcx, iterator, [made]), span);
        let proved = nested.iter().any(|bound| {
            bound.trait_ref.trait_id == proof.trait_ref.trait_id
                && bound.trait_ref.self_ty == proof.trait_ref.self_ty
        });
        (!proved).then_some(proof)
    }

    /// An empty map, set or heap is built with the proofs its keys are hashed or ordered by,
    /// which `Default` does not ask for, and a hash map or set with what makes hashers of its
    /// state, after the state's own `Default` its impl asks for.
    pub(super) fn default_key_proofs(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::Default) != Some(selected.def_id) {
            return Vec::new();
        }
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return Vec::new();
        };
        let Some(key) = arguments.types().next() else {
            return Vec::new();
        };
        let traits: &[StdTrait] = match StdType::parse(&std_path(tcx, adt.did())) {
            Some(StdType::HashMap | StdType::HashSet) => &[StdTrait::Hash, StdTrait::PartialEq],
            Some(StdType::BTreeMap | StdType::BTreeSet) => &[StdTrait::Ord],
            Some(StdType::BinaryHeap) => &[StdTrait::PartialOrd],
            Some(_) | None => &[],
        };
        let mut proofs: Vec<Proof> = traits
            .iter()
            .map(|trait_id| self.prove(*trait_id, key, &[], span))
            .collect();
        proofs.extend(self.hasher_proofs(selected.self_ty(), &[StdTrait::BuildHasher], span));
        proofs
    }

    /// What an empty hash map, set, vector, deque or heap that `Default` makes reads of its
    /// entries, and the vector a slice's `ToOwned` makes of its elements: their layout, to grow
    /// as Rust's does.
    pub(super) fn default_growth(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        if let TyKind::Slice(element) = selected.self_ty().kind()
            && StdTrait::parse(&std_path(tcx, selected.def_id)) == Some(StdTrait::ToOwned)
        {
            return Some(self.resolver.growth_layout_site(self.owner, span, *element));
        }
        if tcx.get_diagnostic_item(sym::Default) != Some(selected.def_id) {
            return None;
        }
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return None;
        };
        let mut parts = arguments.types();
        let entry = match StdType::parse(&std_path(tcx, adt.did())) {
            Some(StdType::HashMap) => {
                let (key, value) = parts.next().zip(parts.next())?;
                Ty::new_tup(tcx, &[key, value])
            }
            Some(StdType::HashSet | StdType::Vec | StdType::VecDeque | StdType::BinaryHeap) => {
                parts.next()?
            }
            Some(_) | None => return None,
        };
        Some(self.resolver.growth_layout_site(self.owner, span, entry))
    }
}
