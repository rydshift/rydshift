//! Coercions to trait objects.

use crate::resolve::layouts::DemandKind;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{self, TraitRef as RustTraitRef, Ty, TyKind};
use rustc_span::Span;
use rustc_span::sym;
use rustc_type_ir::Interner;
use rydshift_ir::coercion::{CoercionKind, ObjectCopy};
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::body::BodyResolver;
use super::super::host::web::messages::{Handed, Messages};
use super::super::paths::std_path;
use super::super::selection::std_trait_def;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Whether `id` is an element of an array: a macro that hands objects of a standard trait
    /// as a slice of them, as the derived `Debug` of more than five fields does, keeps them.
    pub(super) fn array_element(&self, id: ExprId) -> bool {
        self.thir.exprs.iter().any(|expr| {
            let ExprKind::Array { fields } = &expr.kind else {
                return false;
            };
            fields.iter().any(|field| {
                let mut element = *field;
                while let ExprKind::Scope { value, .. } = &self.thir[element].kind {
                    element = *value;
                }
                element == id
            })
        })
    }

    pub(super) fn standard_trait_object_target(&self, ty: Ty<'tcx>) -> bool {
        match ty.kind() {
            TyKind::Dynamic(predicates, ..) => predicates
                .principal_def_id()
                .is_some_and(|trait_id| !self.resolver.is_user(trait_id)),
            TyKind::Ref(_, pointee, _) => self.standard_trait_object_target(*pointee),
            TyKind::Adt(_, arguments) => arguments
                .types()
                .any(|argument| self.standard_trait_object_target(argument)),
            _ => false,
        }
    }

    /// The type that is unsized, the trait object it becomes, and whether the object is one that
    /// drops it: the pointer that is coerced owns it, or an `Rc` that does can be made of the
    /// pointer, as of a `Weak` and of what `into_raw` gave. The two types name the same pointers and wrappers down to that point.
    fn unsized_pair(
        &self,
        source: Ty<'tcx>,
        target: Ty<'tcx>,
    ) -> Result<(Ty<'tcx>, Ty<'tcx>, bool), Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let (mut source, mut target) = (source, target);
        // The outermost pointer decides: a reference borrows, anything else owns. A value in a
        // `ManuallyDrop` is never dropped, whatever holds it.
        let mut owning = None;
        let mut undropped = false;
        loop {
            if matches!(target.kind(), TyKind::Dynamic(..)) {
                return Ok((source, target, owning == Some(true) && !undropped));
            }
            match (source.kind(), target.kind()) {
                (TyKind::Adt(source_adt, source_args), TyKind::Adt(target_adt, target_args))
                    if source_adt.did() == target_adt.did()
                        && StdType::parse(&std_path(tcx, target_adt.did()))
                            == Some(StdType::ManuallyDrop) =>
                {
                    undropped = true;
                    let (Some(inner_source), Some(inner_target)) =
                        (source_args.types().next(), target_args.types().next())
                    else {
                        return Err(target);
                    };
                    (source, target) = (inner_source, inner_target);
                }
                (TyKind::Ref(_, inner_source, _), TyKind::Ref(_, inner_target, _)) => {
                    owning.get_or_insert(false);
                    (source, target) = (*inner_source, *inner_target);
                }
                (TyKind::Adt(source_adt, source_args), TyKind::Adt(target_adt, target_args))
                    if source_adt.did() == target_adt.did()
                        && matches!(
                            StdType::parse(&std_path(tcx, target_adt.did())),
                            Some(
                                StdType::Box
                                    | StdType::Pin
                                    | StdType::UnsafeCell
                                    | StdType::Rc
                                    | StdType::Weak
                                    | StdType::Cell
                                    | StdType::RefCell
                                    | StdType::Ref
                                    | StdType::RefMut
                                    | StdType::Mutex
                                    | StdType::RwLock
                            )
                        ) =>
                {
                    // A borrow of a cell owns nothing.
                    let borrows = matches!(
                        StdType::parse(&std_path(tcx, target_adt.did())),
                        Some(StdType::Ref | StdType::RefMut)
                    );
                    owning.get_or_insert(!borrows);
                    let (Some(inner_source), Some(inner_target)) =
                        (source_args.types().next(), target_args.types().next())
                    else {
                        return Err(target);
                    };
                    (source, target) = (inner_source, inner_target);
                }
                (TyKind::RawPtr(inner_source, _), TyKind::RawPtr(inner_target, _)) => {
                    owning.get_or_insert(true);
                    (source, target) = (*inner_source, *inner_target);
                }
                // Any other struct whose last field is unsized, the crate's or the standard
                // library's, is unsized through the one type argument its source differs in,
                // which that field holds, as rustc unsizes it. Where the two differ only in the
                // lifetime a trait object is bounded by, which is erased here, it is the one
                // argument that holds the trait object.
                (TyKind::Adt(source_adt, source_args), TyKind::Adt(target_adt, target_args))
                    if source_adt.did() == target_adt.did() && source_adt.is_struct() =>
                {
                    let pairs: Vec<(Ty<'tcx>, Ty<'tcx>)> =
                        source_args.types().zip(target_args.types()).collect();
                    let differing = |(inner_source, inner_target): &(Ty<'tcx>, Ty<'tcx>)| {
                        inner_source != inner_target
                    };
                    let objects = |(_, inner_target): &(Ty<'tcx>, Ty<'tcx>)| {
                        inner_target
                            .walk()
                            .filter_map(|part| part.as_type())
                            .any(|part| matches!(part.kind(), TyKind::Dynamic(..)))
                    };
                    let chosen: Vec<&(Ty<'tcx>, Ty<'tcx>)> = if pairs.iter().any(differing) {
                        pairs.iter().filter(|pair| differing(pair)).collect()
                    } else {
                        pairs.iter().filter(|pair| objects(pair)).collect()
                    };
                    let [(inner_source, inner_target)] = chosen.as_slice() else {
                        return Err(target);
                    };
                    (source, target) = (*inner_source, *inner_target);
                }
                _ => return Err(target),
            }
        }
    }

    pub(in crate::resolve) fn trait_object_coercion(
        &self,
        source: Ty<'tcx>,
        target: Ty<'tcx>,
        span: Span,
    ) -> CoercionKind {
        let (concrete, dynamic, boxed) = match self.unsized_pair(source, target) {
            Ok(pair) => pair,
            Err(holder) => {
                self.resolver.error(
                    span,
                    format!(
                        "rydshift: a coercion to a trait object through `{holder}`, which rustc unsizes through no pointer or struct"
                    ),
                );
                return CoercionKind::Unsize;
            }
        };
        let TyKind::Dynamic(predicates, ..) = dynamic.kind() else {
            self.resolver.error(
                span,
                "rydshift: trait object coercion has no dynamic target",
            );
            return CoercionKind::Unsize;
        };
        // An object of `Error`, or of a trait that stands on it, keeps the identity of its value
        // with its layout, which a downcast of the error reads.
        let error = std_trait_def(self.resolver.tcx, StdTrait::Error);
        let layout = if predicates.principal_def_id().is_some_and(|principal| {
            self.resolver
                .tcx
                .supertrait_def_ids(principal)
                .any(|supertrait| Some(supertrait) == error)
        }) {
            self.resolver.identity_site(self.owner, span, concrete)
        } else {
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(vec![concrete]))
        };
        // An object of auto traits alone is only dropped: its vtable holds the drop glue.
        let Some(principal) = predicates.principal() else {
            let Some(auto) = predicates.auto_traits().next() else {
                self.resolver
                    .error(span, "rydshift: trait object has no principal trait");
                return CoercionKind::Unsize;
            };
            let proof =
                self.selected_proof(RustTraitRef::new(self.resolver.tcx, auto, [concrete]), span);
            return CoercionKind::TraitObject {
                trait_id: proof.trait_ref.trait_id,
                proof: Box::new(proof),
                layout,
                owned: boxed.then(|| self.ty(concrete, span)),
                copy: self.object_copy(predicates, concrete, span),
            };
        };
        let principal = self
            .resolver
            .tcx
            .instantiate_bound_regions_with_erased(principal);
        if self
            .resolver
            .tcx
            .fn_trait_kind_from_def_id(principal.def_id)
            .is_some()
        {
            // An object of a trait with a callable supertrait made the function it is: an upcast
            // through its vtable, which holds the function.
            if let TyKind::Dynamic(source_predicates, ..) = concrete.kind()
                && source_predicates.principal_def_id().is_some_and(|source| {
                    self.resolver
                        .tcx
                        .fn_trait_kind_from_def_id(source)
                        .is_none()
                })
            {
                let selected = principal.with_self_ty(self.resolver.tcx, concrete);
                return CoercionKind::TraitObjectUpcast {
                    proof: Box::new(self.selected_proof(selected, span)),
                };
            }
            let Some(trait_id) = StdTrait::parse(&std_path(self.resolver.tcx, principal.def_id))
            else {
                self.resolver.error(
                    span,
                    "rydshift: function trait object has no function trait",
                );
                return CoercionKind::Unsize;
            };
            return CoercionKind::FunctionTraitObject { trait_id };
        }
        let iterating = |trait_id| {
            matches!(
                StdTrait::parse(&std_path(self.resolver.tcx, trait_id)),
                Some(
                    StdTrait::Iterator
                        | StdTrait::DoubleEndedIterator
                        | StdTrait::ExactSizeIterator
                        | StdTrait::FusedIterator
                        | StdTrait::TrustedLen
                )
            )
        };
        if let TyKind::Dynamic(source_predicates, ..) = concrete.kind() {
            // An object of an iterator trait is an iterator of the runtime's, whichever it is.
            if source_predicates.principal_def_id() == Some(principal.def_id)
                || source_predicates.principal_def_id().is_some_and(iterating)
                    && iterating(principal.def_id)
            {
                return CoercionKind::Unsize;
            }
            if !self.resolver.is_user(principal.def_id)
                && !iterating(principal.def_id)
                && !StdTrait::parse(&std_path(self.resolver.tcx, principal.def_id))
                    .is_some_and(standard_object)
            {
                self.resolver.error(
                    span,
                    format!(
                        "rydshift: standard trait object `dyn {}` is not supported",
                        self.resolver.tcx.item_name(principal.def_id)
                    ),
                );
                return CoercionKind::Unsize;
            }
            let selected = principal.with_self_ty(self.resolver.tcx, concrete);
            return CoercionKind::TraitObjectUpcast {
                proof: Box::new(self.selected_proof(selected, span)),
            };
        }
        if !self.resolver.is_user(principal.def_id) {
            if iterating(principal.def_id)
                || StdTrait::parse(&std_path(self.resolver.tcx, principal.def_id))
                    .is_some_and(standard_object)
            {
                // An object of an iterator trait no record stands for is made of the iterator.
                let marker = matches!(
                    StdTrait::parse(&std_path(self.resolver.tcx, principal.def_id)),
                    Some(StdTrait::FusedIterator | StdTrait::TrustedLen)
                );
                let selected = match self.resolver.tcx.get_diagnostic_item(sym::Iterator) {
                    Some(iterator) if marker => {
                        RustTraitRef::new(self.resolver.tcx, iterator, [concrete])
                    }
                    Some(_) | None => principal.with_self_ty(self.resolver.tcx, concrete),
                };
                let proof = self.object_proof(selected, span);
                return CoercionKind::TraitObject {
                    trait_id: proof.trait_ref.trait_id,
                    proof: Box::new(proof),
                    layout,
                    owned: boxed.then(|| self.ty(concrete, span)),
                    copy: self.object_copy(predicates, concrete, span),
                };
            }
            self.resolver.error(
                span,
                format!(
                    "rydshift: standard trait object `dyn {}` is not supported",
                    self.resolver.tcx.item_name(principal.def_id)
                ),
            );
            return CoercionKind::Unsize;
        }
        let selected = principal.with_self_ty(self.resolver.tcx, concrete);
        let proof = self.object_proof(selected, span);
        CoercionKind::TraitObject {
            trait_id: proof.trait_ref.trait_id,
            proof: Box::new(proof),
            layout,
            owned: boxed.then(|| self.ty(concrete, span)),
            copy: self.object_copy(predicates, concrete, span),
        }
    }

    /// What a worker's message keeps to copy `concrete` made an object of the auto traits
    /// `predicates` name: an object that may be sent to another thread is copied as the value
    /// it was made of, where every part of that crosses.
    fn object_copy(
        &self,
        predicates: &'tcx ty::List<ty::PolyExistentialPredicate<'tcx>>,
        concrete: Ty<'tcx>,
        span: Span,
    ) -> Option<Box<ObjectCopy>> {
        let send = self.resolver.tcx.get_diagnostic_item(sym::Send)?;
        if !predicates.auto_traits().any(|auto| auto == send) {
            return None;
        }
        let mut walk = Messages::new();
        if self
            .message_cx(Handed::No)
            .uncopied(concrete, &mut walk, span)
            .is_some()
        {
            return None;
        }
        Some(Box::new(ObjectCopy {
            proofs: walk.proofs,
        }))
    }
}

/// Whether the runtimes have a trait object of `trait_id`, a trait of the standard library's.
fn standard_object(trait_id: StdTrait) -> bool {
    matches!(
        trait_id,
        StdTrait::Error
            | StdTrait::Fmt(_)
            | StdTrait::Future
            | StdTrait::Any
            | StdTrait::Hasher
            | StdTrait::IoWrite
            | StdTrait::IoRead
            | StdTrait::BufRead
            | StdTrait::Seek
            | StdTrait::FmtWrite
            | StdTrait::View(_)
            | StdTrait::ToString
            | StdTrait::PartialEq
            | StdTrait::PartialOrd
            | StdTrait::Deref
            | StdTrait::DerefMut
            | StdTrait::Index
            | StdTrait::IndexMut
            | StdTrait::Binary(_)
            | StdTrait::Assign(_)
            | StdTrait::Unary(_)
            | StdTrait::Termination
            | StdTrait::BuildHasher
            | StdTrait::IntoIterator
            | StdTrait::SliceIndex
    )
}
