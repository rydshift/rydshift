//! A call through a bound of a provided method of an iterator trait, which hands an impl of the
//! program's that writes its own of the method what the trait declares the method to take.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TraitRef as RustTraitRef, TypeFlags, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::call::{MethodArguments, ProvidedCall, ProvidedLink};
use rydshift_ir::generics::{
    GenericParam, GenericParamId, GenericParamKind, Generics, ParamOwner, ProjectionEquality,
};
use rydshift_ir::types::{ArrayLength, Type};

use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What a call of `def_id` at `generic_args` hands an impl's own of it, where it is a provided
    /// method of an iterator trait whose `Self` only a bound knows: a receiver of a known type
    /// reaches the impl it has, which the call names itself.
    pub(super) fn provided_call(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<Box<ProvidedCall>> {
        let method = self.resolver.provided_method(def_id)?;
        let receiver = generic_args.types().next()?;
        // An opaque type is its hidden type's, whose impl the call reaches by name.
        if !receiver.has_param() && !receiver.has_type_flags(TypeFlags::HAS_TY_PROJECTION) {
            return None;
        }
        let trait_def = self.resolver.tcx.trait_of_assoc(def_id)?;
        // What the trait declares the method to take and give, of its own parameters.
        let signature = self.resolver.tcx.instantiate_bound_regions_with_erased(
            self.resolver
                .tcx
                .fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let receiver = self.selected_proof(
            RustTraitRef::from_assoc(self.resolver.tcx, trait_def, generic_args),
            span,
        );
        let mut arguments = MethodArguments {
            type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
            const_arguments: self
                .resolver
                .own_const_arguments(def_id, generic_args, span),
            proofs: self.provided_proofs(def_id, generic_args, span),
            // What the method's own type parameters build, which the impl that meets it may sort
            // by.
            layouts: Some(self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Requirement {
                    method: def_id,
                    arguments: generic_args,
                },
            )),
        };
        // The method's declaration names its own parameters, which only its own bounds say
        // anything of: it is resolved as the method, not as the body that calls it, and each of
        // them is the method's, apart from the body's own of the same index and name.
        let _declaration = self.resolver.enter(def_id);
        let declared = self.resolver.generics(def_id);
        let owner = ParamOwner::Provided(method);
        let own = own_params(&declared);
        for proof in &mut arguments.proofs {
            if let Some(declared_trait_ref) = &mut proof.declared_trait_ref {
                **declared_trait_ref =
                    declared_trait_ref.map_types(|ty| owned_type(ty, &own, owner));
            }
        }
        Some(Box::new(ProvidedCall {
            method,
            receiver,
            arguments,
            declared: owned_generics(&declared, owner),
            params: signature
                .inputs()
                .iter()
                .map(|input| owned_type(&self.ty(*input, span), &own, owner))
                .collect(),
            output: owned_type(&self.ty(signature.output(), span), &own, owner),
            links: self
                .resolver
                .provided_links(method)
                .into_iter()
                .map(|link| ProvidedLink {
                    declared: owned_generics(&link.declared, ParamOwner::Provided(link.method)),
                    method: link.method,
                })
                .collect(),
        }))
    }
}

/// The parameters `declared`, a provided method's generics, declares of its own, apart from its
/// trait's `Self`.
fn own_params(declared: &Generics) -> Vec<GenericParamId> {
    declared
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .map(|param| param.id.clone())
        .collect()
}

/// `id`, owned by `owner` where it is one of `own`.
fn owned_id(id: &GenericParamId, own: &[GenericParamId], owner: ParamOwner) -> GenericParamId {
    if own.contains(id) {
        GenericParamId {
            owner: Some(owner),
            ..id.clone()
        }
    } else {
        id.clone()
    }
}

/// `ty`, of a provided method's declaration, each of `own` in it, a type or a length, owned by
/// `owner`.
fn owned_type(ty: &Type, own: &[GenericParamId], owner: ParamOwner) -> Type {
    ty.replaced(&|part| match part {
        Type::Parameter(id) => Some(Type::Parameter(owned_id(id, own, owner))),
        Type::Array {
            element,
            length: ArrayLength::Parameter(id),
        } => Some(Type::Array {
            element: Box::new(owned_type(element, own, owner)),
            length: ArrayLength::Parameter(owned_id(id, own, owner)),
        }),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Projection { .. }
        | Type::TraitObject(_)
        | Type::Host(_) => None,
    })
}

/// `declared`, a provided method's generics, each parameter of its own owned by `owner`.
fn owned_generics(declared: &Generics, owner: ParamOwner) -> Generics {
    let own = own_params(declared);
    let owned = |ty: &Type| owned_type(ty, &own, owner);
    Generics {
        params: declared
            .params
            .iter()
            .map(|param| GenericParam {
                id: owned_id(&param.id, &own, owner),
                kind: match &param.kind {
                    GenericParamKind::Type => GenericParamKind::Type,
                    GenericParamKind::Const(ty) => GenericParamKind::Const(owned(ty)),
                },
                ..param.clone()
            })
            .collect(),
        bounds: declared
            .bounds
            .iter()
            .map(|bound| bound.map_types(owned))
            .collect(),
        projections: declared
            .projections
            .iter()
            .map(|equality| ProjectionEquality {
                projection: owned(&equality.projection),
                value: owned(&equality.value),
            })
            .collect(),
    }
}
