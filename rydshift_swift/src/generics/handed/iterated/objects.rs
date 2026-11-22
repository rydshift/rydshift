//! What the code handing a view instantiates a view's forwarder at for each trait object it
//! crosses whose methods have bounds of their own (`forwarder/viewed/objects.rs`): the methods
//! vacant in the vtable of the object at the caller's types, which the driver proves of each
//! object a requirement of a callee's bound names (`Body::objects`), and the witness of each
//! slot of the conformer at the original's form, toward the impl at the callee's and toward
//! generic code at the impl's, each from the proofs of the method's bounds there.

use rydshift_ir::body::ObjectProofs;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::super::super::crossed::Instantiation;
use super::forwarded::{Forwarded, at_callee};
use super::{Seen, View};
use crate::SwiftCodegen;
use crate::generics::proofs::Taken;
use crate::items::objects::{Slot, SlotKind};
use crate::items::traits::forwarder::viewed::ObjectInstance;
use crate::swift::Type as SwiftType;
use crate::witnesses::Witnessed;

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
        arguments: object.arguments.iter().map(at).collect(),
        associated: object
            .associated
            .iter()
            .map(|(id, ty)| (id.clone(), at(ty)))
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
        .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        .map(|param| &param.id)
        .collect();
    let handed = implementation
        .trait_ref
        .as_ref()
        .map_or(&[][..], |trait_ref| trait_ref.arguments.as_slice());
    ty.replaced(&|part| match part {
        Type::Parameter(parameter) if parameter.is_self => Some(implementation.self_ty.clone()),
        Type::Parameter(parameter) => params
            .iter()
            .position(|param| *param == parameter)
            .and_then(|position| handed.get(position))
            .cloned(),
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
        | Type::Unit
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
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    })
}

/// A side a slot's witness is written at: the original's object, of the terms of the side's
/// code, and how that code holds its types.
struct SlotSide<'side> {
    object: TraitObject,
    held: Held<'side>,
}

/// How the code a slot's witness is written for holds its types.
enum Held<'side> {
    /// As the caller does.
    Alike,
    /// As the callee of the code handing the view, which holds `view` as the view.
    Callee {
        forwarded: &'side Forwarded,
        view: &'side View,
    },
    /// As an impl that takes some of its parameters as functions holds them.
    Impl(Instantiation),
}

impl SwiftCodegen<'_> {
    /// What the forwarder of views of `trait_item` is instantiated at for each object it
    /// crosses, of `forwarded`'s bound, a bound of a parameter handed `view`, proved by `proof` at
    /// the caller's types, from `objects`, the proofs of the methods of the objects the body
    /// handing the view holds, where it knows them.
    pub(super) fn object_instances(
        &self,
        trait_item: &Trait,
        (forwarded, view): (&Forwarded, &View),
        (proof, objects): (Option<&Proof>, Option<&[ObjectProofs]>),
        span: SpanId,
    ) -> Option<Vec<ObjectInstance>> {
        let callee = &forwarded.callee;
        let fixed: Vec<_> = callee.fixed.iter().map(|(id, ty)| (id, ty)).collect();
        let mut instances = Vec::new();
        for object in self.forwarded_objects(trait_item) {
            let TraitId::User(symbol) = object.trait_id else {
                instances.push(ObjectInstance::default());
                continue;
            };
            if !self.object_bounded(object.trait_id) {
                instances.push(ObjectInstance::default());
                continue;
            }
            let Some(objects) = objects else {
                return self.unsupported(
                    Some(span),
                    "a bound of an impl's parameter by a trait of the crate's whose requirement takes or gives a trait object whose methods have bounds of their own, as the bound of a type parameter generic code takes an iterator of a closure for",
                );
            };
            let at_callee_object = object_at(&object, &|ty| {
                at_callee(ty, trait_item, &forwarded.bound, &fixed)
            });
            let at_caller = object_at(&at_callee_object, &|ty| {
                callee.instantiation.instantiated(ty)
            });
            let Some(entry) = objects.iter().find(|held| held.object == at_caller) else {
                self.error(span, UNGATHERED);
                return None;
            };
            let vacant: Vec<SymbolId> = entry
                .methods
                .iter()
                .filter(|method| method.proofs.is_none())
                .map(|method| method.method)
                .collect();
            let crossing = self.crossed_object(symbol, vacant.clone(), span)?;
            let toward_impl = SlotSide {
                object: at_callee_object,
                held: Held::Callee { forwarded, view },
            };
            let toward_generic = self.impl_side(trait_item, &object, proof, span)?;
            let mut slots = [Vec::new(), Vec::new()];
            for slot in &crossing.slots {
                for (side, written) in [&toward_impl, &toward_generic].into_iter().zip(&mut slots) {
                    written.push(self.slot_witness(slot, entry, side, span)?);
                }
            }
            instances.push(ObjectInstance { vacant, slots });
        }
        Some(instances)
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
        Some(
            match self.impl_instantiation(implementation, types, span)? {
                Some((within, _)) => SlotSide {
                    object: object_at(object, &|ty| at_impl(ty, trait_item, implementation)),
                    held: Held::Impl(within),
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
                    arguments: bound.arguments.iter().map(named).collect(),
                };
                self.side_witness(&on, proof, &side.held, span)
            }
            SlotKind::Glue { index, projection } => {
                if self.held_at(&named(projection), &side.held) {
                    return self.unsupported(Some(span), OTHERWISE);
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

    /// Whether the code `held` says holds `ty` otherwise than the caller.
    fn held_at(&self, ty: &Type, held: &Held<'_>) -> bool {
        match held {
            Held::Alike => false,
            Held::Callee { forwarded, .. } => {
                let mut named = Vec::new();
                ty.collect_parameters(&mut named);
                named
                    .iter()
                    .any(|parameter| Type::Parameter(parameter.clone()) == forwarded.bound.self_ty)
                    || self.held_otherwise(ty, &forwarded.callee.instantiation)
            }
            Held::Impl(within) => self.held_otherwise(ty, within),
        }
    }

    /// The witness of `on`, a bound at the types of the code `held` says holds them, by `proof`,
    /// its proof at the caller's: as it is where that code holds them as the caller does, the
    /// view's of a bound of the view, and a function's `Clone` or `Copy` as a call hands it.
    fn side_witness(
        &self,
        on: &TraitRef,
        proof: &Proof,
        held: &Held<'_>,
        span: SpanId,
    ) -> Option<SwiftType> {
        if on
            .arguments
            .iter()
            .any(|argument| self.held_at(argument, held))
        {
            return self.unsupported(Some(span), OTHERWISE);
        }
        if !self.held_at(&on.self_ty, held) {
            return self.witness_type(proof, span);
        }
        let functional = matches!(
            Witnessed::of(on.trait_id),
            Some(Witnessed::Clone | Witnessed::Copy)
        );
        match held {
            Held::Alike => self.witness_type(proof, span),
            Held::Callee { forwarded, view } => {
                let callee = &forwarded.callee;
                if on.self_ty == forwarded.bound.self_ty
                    && matches!(on.trait_id, TraitId::Std(_))
                    && on.trait_id != TraitId::Std(StdTrait::View(ViewTrait::AsRef))
                {
                    let caller = self.witness_type(proof, span)?;
                    return self.crossed_view_witness(view, on, &caller, Seen::default(), span);
                }
                if let Type::Parameter(param) = &on.self_ty
                    && functional
                    && callee
                        .instantiation
                        .erased
                        .iter()
                        .any(|erased| erased.param == *param)
                {
                    let owning = if callee.instantiation.owning.contains(param) {
                        vec![param.clone()]
                    } else {
                        Vec::new()
                    };
                    let taken = Taken {
                        located: callee.located.contains(param),
                        callables: callee.callables,
                        owning: &owning,
                        programs: &[],
                    };
                    return self.proof_witness(on, proof, &taken, span);
                }
                self.unsupported(Some(span), OTHERWISE)
            }
            Held::Impl(within) => {
                if let Type::Parameter(param) = &on.self_ty
                    && functional
                    && within.erased.iter().any(|erased| erased.param == *param)
                {
                    let taken = Taken {
                        located: true,
                        callables: true,
                        owning: &within.owning,
                        programs: &[],
                    };
                    return self.proof_witness(on, proof, &taken, span);
                }
                self.unsupported(Some(span), OTHERWISE)
            }
        }
    }
}
