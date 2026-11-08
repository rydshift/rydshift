//! Coercions to trait objects.

use crate::resolve::layouts::DemandKind;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{TraitRef as RustTraitRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::body::BodyResolver;
use super::super::paths::std_path;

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

    /// The type that is unsized, the trait object it becomes, and whether the pointer that is
    /// coerced owns it. The two types name the same pointers and wrappers down to that point.
    fn unsized_pair(
        &self,
        source: Ty<'tcx>,
        target: Ty<'tcx>,
    ) -> Result<(Ty<'tcx>, Ty<'tcx>, bool), Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let (mut source, mut target) = (source, target);
        // The outermost pointer decides: a reference borrows, anything else owns.
        let mut owning = None;
        loop {
            if matches!(target.kind(), TyKind::Dynamic(..)) {
                return Ok((source, target, owning == Some(true)));
            }
            match (source.kind(), target.kind()) {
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
                                    | StdType::Rc
                                    | StdType::Weak
                                    | StdType::Cell
                                    | StdType::RefCell
                                    | StdType::Mutex
                                    | StdType::RwLock
                            )
                        ) =>
                {
                    let weak = matches!(
                        StdType::parse(&std_path(tcx, target_adt.did())),
                        Some(StdType::Weak)
                    );
                    owning.get_or_insert(!weak);
                    let (Some(inner_source), Some(inner_target)) =
                        (source_args.types().next(), target_args.types().next())
                    else {
                        return Err(target);
                    };
                    (source, target) = (inner_source, inner_target);
                }
                // A struct of the crate whose last field is unsized is unsized through the one
                // type argument its source differs in, which that field holds. Its destructor
                // would be handed the pair of the struct and the vtable in place of the struct.
                (TyKind::Adt(source_adt, source_args), TyKind::Adt(target_adt, target_args))
                    if source_adt.did() == target_adt.did()
                        && source_adt.is_struct()
                        && self.resolver.is_user(target_adt.did())
                        && source_adt.destructor(tcx).is_none() =>
                {
                    let mut differing = source_args
                        .types()
                        .zip(target_args.types())
                        .filter(|(inner_source, inner_target)| inner_source != inner_target);
                    let (Some((inner_source, inner_target)), None) =
                        (differing.next(), differing.next())
                    else {
                        return Err(target);
                    };
                    (source, target) = (inner_source, inner_target);
                }
                _ => return Err(target),
            }
        }
    }

    /// Whether an iterator object in `ty` is behind a holder the Swift runtime preserves as its
    /// iterator: boxes, pins, references, an `Rc`, or an `Rc` of a `RefCell`.
    fn iterator_holder(&self, ty: Ty<'tcx>) -> bool {
        match ty.kind() {
            TyKind::Dynamic(..) => true,
            TyKind::Ref(_, pointee, _) => self.iterator_holder(*pointee),
            TyKind::Adt(adt, arguments)
                if matches!(
                    StdType::parse(&std_path(self.resolver.tcx, adt.did())),
                    Some(StdType::Box | StdType::Pin | StdType::Weak)
                ) =>
            {
                arguments
                    .types()
                    .next()
                    .is_some_and(|inner| self.iterator_holder(inner))
            }
            TyKind::Adt(adt, arguments)
                if matches!(
                    StdType::parse(&std_path(self.resolver.tcx, adt.did())),
                    Some(StdType::Rc)
                ) =>
            {
                arguments.types().next().is_some_and(|inner| {
                    if matches!(inner.kind(), TyKind::Dynamic(..)) {
                        return true;
                    }
                    let TyKind::Adt(inner_adt, inner_arguments) = inner.kind() else {
                        return false;
                    };
                    matches!(
                        StdType::parse(&std_path(self.resolver.tcx, inner_adt.did())),
                        Some(StdType::RefCell)
                    ) && inner_arguments
                        .types()
                        .next()
                        .is_some_and(|held| matches!(held.kind(), TyKind::Dynamic(..)))
                })
            }
            _ => false,
        }
    }

    pub(super) fn trait_object_coercion(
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
                    format!("rydshift: a trait object held in `{holder}` is not supported"),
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
        let layout =
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(vec![concrete]));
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
                && !matches!(
                    StdTrait::parse(&std_path(self.resolver.tcx, principal.def_id)),
                    Some(
                        StdTrait::Error
                            | StdTrait::Fmt(_)
                            | StdTrait::Future
                            | StdTrait::Any
                            | StdTrait::Hasher
                            | StdTrait::IoWrite
                    )
                )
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
            // An object of an iterator trait is the iterator, which a wrapper of the runtime's
            // would hold as it is: such a wrapper of one of the program's could not wrap it.
            if iterating(principal.def_id) && !self.iterator_holder(target) {
                self.resolver.error(
                    span,
                    format!("rydshift: a `dyn Iterator` held in `{target}` is not supported"),
                );
                return CoercionKind::Unsize;
            }
            if iterating(principal.def_id)
                || matches!(
                    StdTrait::parse(&std_path(self.resolver.tcx, principal.def_id)),
                    Some(
                        StdTrait::Error
                            | StdTrait::Fmt(_)
                            | StdTrait::Future
                            | StdTrait::Any
                            | StdTrait::Hasher
                            | StdTrait::IoWrite
                    )
                )
            {
                let selected = principal.with_self_ty(self.resolver.tcx, concrete);
                let proof = self.selected_proof(selected, span);
                return CoercionKind::TraitObject {
                    trait_id: proof.trait_ref.trait_id,
                    proof: Box::new(proof),
                    layout,
                    owned: boxed.then(|| self.ty(concrete, span)),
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
        let proof = self.selected_proof(selected, span);
        CoercionKind::TraitObject {
            trait_id: proof.trait_ref.trait_id,
            proof: Box::new(proof),
            layout,
            owned: boxed.then(|| self.ty(concrete, span)),
        }
    }
}
