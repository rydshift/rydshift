//! Proofs of standard traits whose records carry what the trait itself does not ask for: the
//! name `PhantomData`'s `Debug` writes, the proofs and layout an empty collection is built with,
//! how what `into_iter` makes is stepped, and the layout of the cause a `TryLockError` gives.

use rustc_attr_ir::LangItem;
use rustc_middle::ty::{IsRigid, TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt};
use rustc_span::{Span, sym};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::{Lender, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::StdAssociatedType;

use super::super::super::paths::std_path;
use super::super::super::selection::std_trait_def;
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

    /// The proof of `Clone` of `T`, of a standard impl of `Extend<&T>`, where `T` has one and the
    /// impl's bounds do not already prove it: the `cloned` the impl steps what it is handed through
    /// clones each item by it.
    pub(super) fn cloned_item_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        nested: &[Proof],
        span: Span,
    ) -> Option<Proof> {
        let tcx = self.resolver.tcx;
        if std_trait_def(tcx, StdTrait::Extend) != Some(selected.def_id) {
            return None;
        }
        let TyKind::Ref(_, pointee, _) = selected.args.types().nth(1)?.kind() else {
            return None;
        };
        let clone = std_trait_def(tcx, StdTrait::Clone)?;
        let cloned = RustTraitRef::new(tcx, clone, [*pointee]);
        self.resolver.select_impl(self.typing_env, cloned)?;
        let proof = self.selected_proof(cloned, span);
        let proved = nested.iter().any(|bound| {
            bound.trait_ref.trait_id == proof.trait_ref.trait_id
                && bound.trait_ref.self_ty == proof.trait_ref.self_ty
        });
        (!proved).then_some(proof)
    }

    /// The proof of `Iterator` of what a standard impl of `IntoIterator` makes, which its record
    /// steps, where the impl's bounds do not already prove it as the impl every iterator has
    /// does; and of an iterator of the crate's, the proofs of its own extensions.
    pub(super) fn made_iterator_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        nested: &[Proof],
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::IntoIterator) != Some(selected.def_id) {
            return Vec::new();
        }
        let into_iter = tcx
            .associated_item_def_ids(selected.def_id)
            .iter()
            .copied()
            .find(|associated| {
                StdAssociatedType::parse(tcx.item_name(*associated).as_str())
                    == Some(StdAssociatedType::IntoIter)
            });
        let (Some(into_iter), Some(iterator)) = (into_iter, tcx.get_diagnostic_item(sym::Iterator))
        else {
            return Vec::new();
        };
        let made = self.normalize(Ty::new_projection(
            tcx,
            IsRigid::No,
            into_iter,
            selected.args,
        ));
        let proof = self.selected_proof(RustTraitRef::new(tcx, iterator, [made]), span);
        let proved = nested.iter().any(|bound| {
            bound.trait_ref.trait_id == proof.trait_ref.trait_id
                && bound.trait_ref.self_ty == proof.trait_ref.self_ty
        });
        let mut made_proofs: Vec<Proof> = (!proved).then_some(proof).into_iter().collect();
        // An iterator of the crate's is stepped from the back and asked its length by what wraps
        // it through its own impls of these, where it has them.
        if let TyKind::Adt(adt, _) = made.kind()
            && self.resolver.is_user(adt.did())
        {
            for extension in [StdTrait::DoubleEndedIterator, StdTrait::ExactSizeIterator] {
                if let Some(definition) = std_trait_def(tcx, extension)
                    && self
                        .resolver
                        .select_impl(self.typing_env, RustTraitRef::new(tcx, definition, [made]))
                        .is_some()
                {
                    made_proofs.push(
                        self.selected_proof(RustTraitRef::new(tcx, definition, [made]), span),
                    );
                }
            }
        }
        made_proofs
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

    /// What the error `From<E> for Box<dyn Error>` boxes is laid out as, which the object keeps
    /// for `size_of_val`: of text, the standard library's error of a `String`, which is laid out
    /// as the `String` it holds.
    pub(super) fn boxed_error_layout(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::From) != Some(selected.def_id) {
            return None;
        }
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return None;
        };
        if !adt.is_box() {
            return None;
        }
        let TyKind::Dynamic(predicates, ..) = arguments.types().next()?.kind() else {
            return None;
        };
        if predicates.principal_def_id().is_none()
            || predicates.principal_def_id() != std_trait_def(tcx, StdTrait::Error)
        {
            return None;
        }
        let source = selected.args.types().nth(1)?;
        let string = tcx.lang_items().get(LangItem::String);
        let text = |ty: Ty<'tcx>| match ty.kind() {
            TyKind::Str => true,
            TyKind::Adt(adt, _) => string == Some(adt.did()),
            _ => false,
        };
        let textual = match source.kind() {
            TyKind::Ref(_, pointee, _) => text(*pointee),
            TyKind::Adt(adt, held) if tcx.is_diagnostic_item(sym::Cow, adt.did()) => {
                held.types().next().is_some_and(text)
            }
            _ => text(source),
        };
        // The error of text is a type no program names, whose identity the runtime keeps none
        // of; any other keeps its identity, which a downcast reads.
        Some(if textual {
            let string = tcx
                .type_of(string?)
                .instantiate_identity()
                .skip_normalization();
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(vec![string]))
        } else {
            self.resolver.identity_site(self.owner, span, source)
        })
    }

    /// The layout of a slice's elements, where `selected` writes, compares or hashes the address
    /// of a part of the slice: a pointer to the slice, a box of it, and the `Debug` of its mutable
    /// chunks, which names the type of the elements too.
    pub(super) fn addressed_elements_layout(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        let implemented = StdTrait::parse(&std_path(tcx, selected.def_id))?;
        let formatted = |formatting: FmtTrait| implemented == StdTrait::Fmt(formatting);
        let sliced = |ty: Ty<'tcx>| match ty.kind() {
            TyKind::Slice(element) => Some(*element),
            _ => None,
        };
        let element = match selected.self_ty().kind() {
            TyKind::RawPtr(pointee, _)
                if matches!(
                    implemented,
                    StdTrait::PartialEq | StdTrait::PartialOrd | StdTrait::Ord | StdTrait::Hash
                ) || formatted(FmtTrait::Debug)
                    || formatted(FmtTrait::Pointer) =>
            {
                sliced(*pointee)
            }
            TyKind::Ref(_, pointee, _) if formatted(FmtTrait::Pointer) => sliced(*pointee),
            TyKind::Adt(adt, arguments) => match StdType::parse(&std_path(tcx, adt.did()))
                .or_else(|| StdIterator::parse(&std_path(tcx, adt.did())).map(StdType::Iterated))
            {
                Some(StdType::Box) if formatted(FmtTrait::Pointer) => {
                    sliced(arguments.types().next()?)
                }
                Some(StdType::Iterated(StdIterator::Borrowing(Lender::ChunksMut)))
                    if formatted(FmtTrait::Debug) =>
                {
                    arguments.types().next()
                }
                _ => None,
            },
            _ => None,
        }?;
        Some(
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(vec![element])),
        )
    }

    /// The layout of the error a standard error holds and gives as a trait object: the
    /// `PoisonError` a `TryLockError`'s deprecated `cause` gives, and the `Utf8Error` an
    /// `IntoStringError`'s `source` gives.
    pub(super) fn held_error_layout(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        if std_trait_def(tcx, StdTrait::Error) != Some(selected.def_id) {
            return None;
        }
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return None;
        };
        let parsed = StdType::parse(&std_path(tcx, adt.did()));
        let held = if parsed == Some(StdType::TryLockError) {
            // `Poisoned` is the variant that holds one.
            adt.all_fields().next()?
        } else if parsed == Some(StdType::CStr(CStrType::IntoStringError)) {
            adt.all_fields()
                .find(|field| field.name.as_str() == "error")?
        } else {
            return None;
        };
        let held = held.ty(tcx, arguments).skip_normalization();
        Some(self.resolver.identity_site(self.owner, span, held))
    }
}
