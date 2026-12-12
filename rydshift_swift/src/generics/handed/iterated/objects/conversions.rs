//! What a converted forwarder crosses, through what the caller holds it as, between the form the
//! impl giving a crossed object holds a type as and the form of it the witness the forwarder is
//! handed holds (`forwarder/converted.rs`):
//! the impl's own type, the forwarder's `Value`, and each type the bound of the object's method
//! hands its trait that the giving impl holds otherwise. That witness is the caller's, by the impl
//! proving the bound, which holds each as the caller does, or, where it takes some of its
//! parameters as functions, as its own form, which may be neither the caller's nor the giving
//! impl's: an impl over every iterator holds the iterator as its view, one over the standard
//! library's iterator as that iterator.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericArgument, GenericParamId, TraitRef};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::super::crossed::Instantiation;
use super::sides::ImplHeld;
use super::{UNGATHERED, at_impl, object_at};
use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

/// A type, of the giving impl's terms, a converted forwarder crosses between the giving impl's
/// form and what the impl proving the bound holds it as.
pub(crate) struct Converted {
    pub(crate) ty: Type,
    pub(crate) proved: Proved,
}

/// What the impl proving a bound a converted forwarder meets holds a type as.
pub(crate) enum Proved {
    /// As the caller holds `ty`, of the caller's terms: the impl holds it so, or the caller was
    /// handed the bound.
    Caller { ty: Type },
    /// As the impl's form of `ty`, of its terms, as `within` holds them.
    Impl {
        ty: Type,
        within: Box<Instantiation>,
    },
}

impl SwiftCodegen<'_> {
    /// What a converted forwarder of `on`, a bound of the crate's of the giving impl's own type at
    /// its terms, crosses, where `within` is how the giving impl holds its types and `proof` the
    /// proof of the bound at the caller's.
    pub(crate) fn converted_crossings(
        &self,
        on: &TraitRef,
        proof: &Proof,
        within: &Instantiation,
        span: SpanId,
    ) -> Option<Vec<Converted>> {
        let TraitId::User(symbol) = on.trait_id else {
            return Some(Vec::new());
        };
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(span, "rydshift: a trait the crate does not have");
            return None;
        };
        let proving = match proof.source {
            ProofSource::Local(symbol) => {
                let Some(implementation) = self.context.index.implementation(symbol) else {
                    self.error(span, "rydshift: a trait impl the crate does not have");
                    return None;
                };
                self.impl_instantiation(
                    implementation,
                    (&proof.type_arguments, &proof.nested),
                    span,
                )?
                .map(|(proving, _)| (implementation, proving))
            }
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip => None,
        };
        let proved = |at_caller: &Type, at_impl: &dyn Fn(&Impl) -> Option<Type>| match &proving {
            Some((implementation, proving)) => {
                let Some(ty) = at_impl(implementation) else {
                    self.error(
                        span,
                        "rydshift: a trait impl without the type its trait's parameter is at",
                    );
                    return None;
                };
                Some(Proved::Impl {
                    ty,
                    within: Box::new(proving.clone()),
                })
            }
            None => Some(Proved::Caller {
                ty: at_caller.clone(),
            }),
        };
        let mut found = vec![Converted {
            ty: on.self_ty.clone(),
            proved: proved(&proof.trait_ref.self_ty, &|implementation| {
                Some(implementation.self_ty.clone())
            })?,
        }];
        // Each parameter of the trait the giving impl holds otherwise, as `form_members` names
        // them, at the same place among what each side hands the trait.
        let params = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self);
        for (position, (_, argument)) in params.zip(&on.arguments).enumerate() {
            let GenericArgument::Type(argument) = argument else {
                continue;
            };
            if *argument == on.self_ty || !self.held_otherwise(argument, within) {
                continue;
            }
            let Some(GenericArgument::Type(at_caller)) = proof.trait_ref.arguments.get(position)
            else {
                self.error(
                    span,
                    "rydshift: the proof of a bound without the type its trait's parameter is at",
                );
                return None;
            };
            let at_impl = |implementation: &Impl| match implementation
                .trait_ref
                .as_ref()
                .and_then(|trait_ref| trait_ref.arguments.get(position))
            {
                Some(GenericArgument::Type(ty)) => Some(ty.clone()),
                Some(GenericArgument::Const(_)) | None => None,
            };
            found.push(Converted {
                ty: argument.clone(),
                proved: proved(at_caller, &at_impl)?,
            });
        }
        Some(found)
    }

    /// Whether a converted forwarder of `on`, a bound of the crate's of the impl's own type at the
    /// side `held` says, by `proof`, crosses only what the code handing the view registered the
    /// crossing of, each way, reported at `span` otherwise.
    pub(super) fn converted_proved(
        &self,
        on: &TraitRef,
        proof: &Proof,
        held: &ImplHeld,
        span: SpanId,
    ) -> Option<()> {
        for converted in self.converted_crossings(on, proof, &held.within, span)? {
            let form = self.callee_type(&converted.ty, &held.within, span)?;
            let other = self.proved_form(&converted.proved, span)?;
            // The forwarder crosses through what the caller holds the type as.
            if form != other {
                let caller =
                    self.swift_type(&held.within.instantiated(&converted.ty), Some(span))?;
                self.crossing_proved((&form, &caller), span)?;
                self.crossing_proved((&caller, &other), span)?;
            }
        }
        Some(())
    }

    /// The Swift type of what the impl proving a bound holds a type as, as `proved` says.
    pub(crate) fn proved_form(&self, proved: &Proved, span: SpanId) -> Option<SwiftType> {
        match proved {
            Proved::Caller { ty } => self.swift_type(ty, Some(span)),
            Proved::Impl { ty, within } => self.callee_type(ty, within, span),
        }
    }

    /// What a converted forwarder crosses for each bound of the crate's on the impl's own type of
    /// a method of an object `trait_item`'s methods give, as `implementation`, holding its types
    /// as `within` does, gives it, by the proofs of the method's bounds `proof`, the bound's proof
    /// at the caller's types, carries of the object at the caller's (`Proof::objects`).
    pub(crate) fn object_conversions(
        &self,
        trait_item: &Trait,
        (implementation, within): (&Impl, &Instantiation),
        proof: &Proof,
        span: SpanId,
    ) -> Option<Vec<Converted>> {
        let mut found = Vec::new();
        for object in self.forwarded_objects(trait_item) {
            let TraitId::User(symbol) = object.trait_id else {
                continue;
            };
            if !self.object_bounded(object.trait_id) {
                continue;
            }
            let given = object_at(&object, &|ty| at_impl(ty, trait_item, implementation));
            let at_caller = object_at(&given, &|ty| within.instantiated(ty));
            // An object the proof carries nothing of has its slots report it, as one the slots
            // reach by another way has each converted forwarder prove what it crosses.
            let Some(entry) = self.proved_object(&proof.objects, &at_caller) else {
                continue;
            };
            let Some(object_trait) = self.context.index.trait_item(symbol) else {
                self.error(span, "rydshift: a trait the crate does not have");
                return None;
            };
            let params: Vec<&GenericParamId> = object_trait
                .generics
                .params
                .iter()
                .filter(|param| !param.id.is_self)
                .map(|param| &param.id)
                .collect();
            let at_object = |ty: &Type| {
                ty.with_arguments(&|parameter| {
                    params
                        .iter()
                        .position(|param| *param == parameter)
                        .and_then(|position| given.arguments.get(position))
                        .cloned()
                })
            };
            for method in &object_trait.methods {
                // A method vacant in the vtable is called by nothing.
                let Some(proofs) = entry
                    .methods
                    .iter()
                    .find(|proved| proved.method == method.symbol)
                    .and_then(|proved| proved.proofs.as_ref())
                else {
                    continue;
                };
                let mut proved = proofs.iter();
                for bound in &method.generics.bounds {
                    if !self.proof_bearing(bound) {
                        continue;
                    }
                    let Some(method_proof) = proved.next() else {
                        self.error(span, UNGATHERED);
                        return None;
                    };
                    let on = bound.map_types(at_object);
                    if !matches!(on.trait_id, TraitId::User(_))
                        || on.self_ty != implementation.self_ty
                    {
                        continue;
                    }
                    found.extend(self.converted_crossings(&on, method_proof, within, span)?);
                }
            }
        }
        Some(found)
    }
}
