//! What the code handing a view instantiates a view's forwarder at for each trait object it, or
//! the forwarder of one of its supertraits, crosses whose methods have bounds of their own
//! (`forwarder/viewed/objects.rs`): the methods vacant in the vtable of the object at the caller's
//! types, which the proof of the bound carries of each object its trait's methods name
//! (`Proof::objects`), and the witness of each slot of the conformer at the original's form,
//! toward the impl at the callee's and toward generic code at the impl's, each from the proofs of
//! the method's bounds there. Where the impl holds the type a bound bounds otherwise than the
//! caller, its witness is the caller's reached through the crossing the code handing the view
//! registered of the two forms (`iter/ConvertedWitnesses.swift`).

use rydshift_ir::body::ObjectProofs;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericArgument, GenericParamId, TraitRef};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{ObjectBinding, TraitObject, Type};

use super::super::super::crossed::Instantiation;
use super::converted::ImplForm;
use super::forwarded::at_callee;
use super::witnessed::Handing;
use crate::SwiftCodegen;
use crate::items::objects::{Bounded, Slot, SlotKind};
use crate::items::traits::forwarder::viewed::{
    ForwardedInstances, ObjectInstance, supertrait_terms,
};
use crate::swift::Type as SwiftType;
use sides::{Held, ImplHeld, SlotSide, impl_item};

pub(crate) mod conversions;
mod sides;

/// What the code handing a view meets where the driver proved nothing of an object a requirement
/// of a callee's bound names at the caller's types.
const UNGATHERED: &str = "rydshift: a view of an iterator handed without the proofs of the methods of an object a requirement of the bound takes or gives";

/// What a slot of a crossed conformer is written at a side whose forms are other than the
/// caller's.
const OTHERWISE: &str = "a trait object a requirement of a trait of the crate's takes or gives whose method has a bound of its own on a type holding a closure or an iterator of closures inside another, or by a trait of the crate's, as the bound of a type parameter generic code takes an iterator of a closure for";

/// `object` with each type it holds `at` gives it.
fn object_at(object: &TraitObject, at: &dyn Fn(&Type) -> Type) -> TraitObject {
    TraitObject {
        trait_id: object.trait_id,
        arguments: object
            .arguments
            .iter()
            .map(|argument| argument.map_type(at))
            .collect(),
        associated: object
            .associated
            .iter()
            .map(|binding| ObjectBinding {
                trait_id: binding.trait_id,
                arguments: binding
                    .arguments
                    .iter()
                    .map(|argument| argument.map_type(at))
                    .collect(),
                associated: binding.associated.clone(),
                ty: at(&binding.ty),
            })
            .collect(),
    }
}

/// `ty`, of `trait_item`'s terms, at `implementation`'s: its `Self` the impl's type, each type
/// parameter what the impl hands it, and each associated type of `Self` the impl's.
fn at_impl(ty: &Type, trait_item: &Trait, implementation: &Impl) -> Type {
    let params: Vec<&GenericParamId> = trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .map(|param| &param.id)
        .collect();
    let handed = implementation
        .trait_ref
        .as_ref()
        .map_or(&[][..], |trait_ref| trait_ref.arguments.as_slice());
    let projected = ty.replaced(&|part| match part {
        Type::Projection {
            trait_ref,
            associated,
        } if matches!(&trait_ref.self_ty, Type::Parameter(parameter) if parameter.is_self) => {
            implementation
                .associated_types
                .iter()
                .find(|declared| declared.id == *associated)
                .map(|declared| declared.ty.clone())
        }
        Type::Projection { .. }
        | Type::Parameter(_)
        | Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    });
    // The impl's types name its own parameters, which no parameter of the trait's is.
    projected.with_arguments(&|parameter| {
        if parameter.is_self {
            return Some(GenericArgument::Type(implementation.self_ty.clone()));
        }
        params
            .iter()
            .position(|param| *param == parameter)
            .and_then(|position| handed.get(position))
            .cloned()
    })
}

impl SwiftCodegen<'_> {
    /// What the forwarder of views of `trait_item` is instantiated at for each object it and the
    /// forwarders of its supertraits cross, of `forwarded`'s bound, a bound of a parameter handed
    /// `view`, proved by `proof` at the caller's types.
    pub(super) fn object_instances(
        &self,
        trait_item: &Trait,
        handing: Handing<'_>,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> Option<ForwardedInstances> {
        let forwarded = handing.forwarded;
        let fixed: Vec<_> = forwarded
            .callee
            .fixed
            .iter()
            .map(|(id, ty)| (id, ty))
            .collect();
        let to_callee = |ty: &Type| at_callee(ty, trait_item, &forwarded.bound, &fixed);
        self.instances_at(trait_item, handing, proof, &to_callee, span)
    }

    /// The same of `trait_item`, a trait whose terms `to_callee` writes at the callee's, proved by
    /// `proof`.
    fn instances_at(
        &self,
        trait_item: &Trait,
        handing: Handing<'_>,
        proof: Option<&Proof>,
        to_callee: &dyn Fn(&Type) -> Type,
        span: SpanId,
    ) -> Option<ForwardedInstances> {
        let callee = &handing.forwarded.callee;
        let mut own = Vec::new();
        for object in self.forwarded_objects(trait_item) {
            let TraitId::User(symbol) = object.trait_id else {
                own.push(ObjectInstance::default());
                continue;
            };
            if !self.object_bounded(object.trait_id) {
                own.push(ObjectInstance::default());
                continue;
            }
            let at_callee_object = object_at(&object, to_callee);
            let at_caller = object_at(&at_callee_object, &|ty| {
                callee.instantiation.instantiated(ty)
            });
            let Some(entry) =
                proof.and_then(|proof| self.proved_object(&proof.objects, &at_caller))
            else {
                self.error(span, UNGATHERED);
                return None;
            };
            let vacant: Vec<SymbolId> = entry
                .methods
                .iter()
                .filter(|method| method.proofs.is_none())
                .map(|method| method.method)
                .collect();
            let crossing = self.crossed_object(symbol, Bounded::Slotted(vacant.clone()), span)?;
            let toward_impl = SlotSide {
                object: at_callee_object,
                held: Held::Callee(handing),
            };
            let toward_generic = self.impl_side(trait_item, &object, proof, span)?;
            let mut slots = [Vec::new(), Vec::new()];
            for slot in &crossing.slots {
                for (side, written) in [&toward_impl, &toward_generic].into_iter().zip(&mut slots) {
                    written.push(self.slot_witness(slot, entry, side, span)?);
                }
            }
            own.push(ObjectInstance { vacant, slots });
        }
        let mut supertraits = Vec::new();
        for (_, bound) in self.forwarded_supertraits(trait_item) {
            let TraitId::User(symbol) = bound.trait_id else {
                continue;
            };
            let Some(supertrait) = self.context.index.trait_item(symbol) else {
                self.error(span, "rydshift: a trait the crate does not have");
                return None;
            };
            let inherited = proof.and_then(|proof| {
                proof
                    .supertraits
                    .iter()
                    .find(|held| held.trait_ref.trait_id == bound.trait_id)
            });
            let at_callee =
                |ty: &Type| to_callee(&supertrait_terms(ty, (trait_item, supertrait), bound));
            supertraits.push(self.instances_at(supertrait, handing, inherited, &at_callee, span)?);
        }
        Some(ForwardedInstances { own, supertraits })
    }

    /// Each type, of `implementation`'s terms, that the bound by a trait of the crate's of a
    /// method of an object `trait_item`'s methods give, as the impl gives it, hands that trait
    /// beside the type it bounds and that `within`, how the impl holds its types, holds
    /// otherwise: the forms of the trait's parameters a converted forwarder crosses
    /// (`forwarder/converted.rs`), whose crossing the code handing the view registers.
    pub(crate) fn object_bound_members(
        &self,
        trait_item: &Trait,
        implementation: &Impl,
        within: &Instantiation,
    ) -> Vec<Type> {
        let mut found: Vec<Type> = Vec::new();
        for object in self.forwarded_objects(trait_item) {
            let object = object_at(&object, &|ty| at_impl(ty, trait_item, implementation));
            let TraitId::User(symbol) = object.trait_id else {
                continue;
            };
            let Some(object_trait) = self.context.index.trait_item(symbol) else {
                continue;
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
                        .and_then(|position| object.arguments.get(position))
                        .cloned()
                })
            };
            let bounds = object_trait
                .methods
                .iter()
                .flat_map(|method| &method.generics.bounds)
                .filter(|bound| matches!(bound.trait_id, TraitId::User(_)));
            for bound in bounds {
                let bounded = at_object(&bound.self_ty);
                for argument in bound.types() {
                    let argument = at_object(argument);
                    if argument != bounded
                        && self.held_otherwise(&argument, within)
                        && !found.contains(&argument)
                    {
                        found.push(argument);
                    }
                }
            }
        }
        found
    }

    /// The side the original of an object the impl that `proof` selects gives is of: at the
    /// impl's types where it takes some of its parameters as functions, and otherwise as the
    /// caller holds them, as the caller's own witness of a bound does.
    fn impl_side(
        &self,
        trait_item: &Trait,
        object: &TraitObject,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> Option<SlotSide<'static>> {
        let alike = || SlotSide {
            object: object.clone(),
            held: Held::Alike,
        };
        let Some(ProofSource::Local(symbol)) = proof.map(|proof| &proof.source) else {
            return Some(alike());
        };
        let Some(implementation) = self.context.index.implementation(*symbol) else {
            self.error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let types = proof.map_or(&[][..], |proof| proof.type_arguments.as_slice());
        let proofs = proof.map_or(&[][..], |proof| &*proof.nested);
        Some(
            match self.impl_instantiation(implementation, (types, proofs), span)? {
                Some((within, _)) => SlotSide {
                    object: object_at(object, &|ty| at_impl(ty, trait_item, implementation)),
                    held: Held::Impl(Box::new(ImplHeld {
                        form: ImplForm {
                            form: self.callee_type(&implementation.self_ty, &within, span)?,
                            item: match impl_item(&implementation.self_ty, &within) {
                                Some(item) => Some(self.callee_type(&item, &within, span)?),
                                None => None,
                            },
                            caller: self.swift_type(
                                &within.instantiated(&implementation.self_ty),
                                Some(span),
                            )?,
                        },
                        self_ty: implementation.self_ty.clone(),
                        within,
                    })),
                },
                None => alike(),
            },
        )
    }

    /// The witness at `side` of `slot` of a crossed conformer of the object `entry` proves the
    /// methods of at the caller's types.
    fn slot_witness(
        &self,
        slot: &Slot,
        entry: &ObjectProofs,
        side: &SlotSide<'_>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let proofs = entry
            .methods
            .iter()
            .find(|method| method.method == slot.method)
            .and_then(|method| method.proofs.as_ref());
        let (Some(proofs), Some(method)) = (proofs, self.context.index.trait_method(slot.method))
        else {
            self.error(span, UNGATHERED);
            return None;
        };
        let TraitId::User(symbol) = side.object.trait_id else {
            self.error(span, UNGATHERED);
            return None;
        };
        let shape = self.object_shape_at(symbol, Some(span))?;
        let members: Vec<(String, Type)> = shape
            .associated
            .iter()
            .filter_map(|associated| {
                associated
                    .fixed(&side.object)
                    .map(|fixed| (associated.name.clone(), fixed.clone()))
            })
            .collect();
        let named = |ty: &Type| {
            ty.with_parameters(&|parameter| {
                members
                    .iter()
                    .find(|(name, _)| *name == parameter.name)
                    .map(|(_, member)| member.clone())
            })
        };
        let own = &method.generics.bounds;
        match &slot.kind {
            SlotKind::Witness { position, bound } => {
                let index = own
                    .iter()
                    .take(*position)
                    .filter(|held| self.proof_bearing(held))
                    .count();
                let Some(proof) = proofs.get(index) else {
                    self.error(span, UNGATHERED);
                    return None;
                };
                let on = TraitRef {
                    trait_id: bound.trait_id,
                    self_ty: named(&bound.self_ty),
                    arguments: bound
                        .arguments
                        .iter()
                        .map(|argument| argument.map_type(named))
                        .collect(),
                };
                self.side_witness(&on, proof, &side.held, span)
            }
            SlotKind::Glue { index, projection } => {
                let projected = named(projection);
                if self.held_at(&projected, &side.held)
                    || self.item_held_otherwise(&projected, &side.held)
                {
                    return self.side_glue(&projected, &side.held, span);
                }
                let glues = self.projected_glue_types(
                    own.iter(),
                    &method.generics.projections,
                    proofs,
                    span,
                )?;
                let Some(glue) = glues.get(*index) else {
                    self.error(span, UNGATHERED);
                    return None;
                };
                Some(glue.clone())
            }
        }
    }
}
