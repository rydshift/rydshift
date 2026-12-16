//! The sides a slot of a crossed conformer is written at, and the witness and the glue of a
//! slot at a side that holds a type the bound names otherwise than the caller: of a bound of the
//! view, the view's, which crosses what the bound names beside it as the view's forwarder does;
//! of a bound of the impl's own iterator, its form's; and of what a bound gives of either, the
//! glue of what that side holds the item as.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericArgument, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

use super::super::super::super::crossed::{Held as StandHeld, Instantiation};
use super::super::converted::ImplForm;
use super::super::witnessed::Handing;
use super::OTHERWISE;
use crate::SwiftCodegen;
use crate::generics::proofs::Taken;
use crate::items::traits::forwarder::converted::FormMember;
use crate::swift::Type as SwiftType;
use crate::types::iterators::yielded;
use crate::witnesses::Witnessed;

/// A side a slot's witness is written at: the original's object, of the terms of the side's
/// code, and how that code holds its types.
pub(super) struct SlotSide<'side> {
    pub(super) object: TraitObject,
    pub(super) held: Held<'side>,
}

/// How the code a slot's witness is written for holds its types.
pub(super) enum Held<'side> {
    /// As the caller does.
    Alike,
    /// As the callee of the code handing the view does.
    Callee(Handing<'side>),
    /// As an impl that takes some of its parameters as functions holds them.
    Impl(Box<ImplHeld>),
}

/// How an impl that takes some of its parameters as functions holds its types: as `within`
/// does, its own type, `self_ty`, as `form`.
pub(super) struct ImplHeld {
    pub(super) within: Instantiation,
    pub(super) self_ty: Type,
    pub(super) form: ImplForm,
}

/// Whether the side `held` says writes the witness of `on`, which names a type it holds otherwise
/// beside the type it bounds, itself: a bound of the view, whose forwarder crosses what the bound
/// hands the trait's parameters; `AsRef<[T]>` of the impl's own iterator, of the elements its
/// form views; and a bound of the crate's of that iterator, each type it hands the trait held
/// otherwise a form the code handing the view registered the crossing of each way
/// (`object_bound_members`).
fn argued(on: &TraitRef, held: &Held<'_>) -> bool {
    match held {
        Held::Alike => false,
        Held::Callee(handing) => on.self_ty == handing.forwarded.bound.self_ty,
        Held::Impl(held) if on.self_ty != held.self_ty => false,
        Held::Impl(_) => match on.trait_id {
            TraitId::Std(trait_id) => {
                trait_id == StdTrait::View(ViewTrait::AsRef)
                    && matches!(on.types().next(), Some(Type::Slice(_)))
            }
            TraitId::User(_) => true,
        },
    }
}

/// What `self_ty`, an impl's own type, yields, as `within` holds the impl's types: a standard
/// iterator's item, or the item of the iterator a parameter the impl's witness is instantiated at
/// a view for is bound as.
pub(super) fn impl_item(self_ty: &Type, within: &Instantiation) -> Option<Type> {
    if let Some(item) = yielded(self_ty) {
        return Some(item);
    }
    match within.stand_in(self_ty).map(|stand_in| &stand_in.held) {
        Some(StandHeld::Iterator { item, .. }) => Some(item.clone()),
        Some(StandHeld::Impl { .. }) | None => None,
    }
}

/// What `self_ty`, an iterator, yields, as `within` holds it, where `projection` is its item.
fn item_of(projection: &Type, self_ty: &Type, within: &Instantiation) -> Option<Type> {
    let Type::Projection {
        trait_ref,
        associated: AssociatedTypeId::Std(StdAssociatedType::Item),
    } = projection
    else {
        return None;
    };
    let iterated = matches!(
        trait_ref.trait_id,
        TraitId::Std(
            StdTrait::Iterator
                | StdTrait::DoubleEndedIterator
                | StdTrait::ExactSizeIterator
                | StdTrait::IntoIterator
        )
    );
    if !iterated || trait_ref.self_ty != *self_ty {
        return None;
    }
    impl_item(self_ty, within)
}

impl SwiftCodegen<'_> {
    /// Whether the code `held` says holds `ty` otherwise than the caller.
    pub(super) fn held_at(&self, ty: &Type, held: &Held<'_>) -> bool {
        match held {
            Held::Alike => false,
            Held::Callee(Handing { forwarded, .. }) => {
                let mut named = Vec::new();
                ty.collect_parameters(&mut named);
                named
                    .iter()
                    .any(|parameter| Type::Parameter(parameter.clone()) == forwarded.bound.self_ty)
                    || self.held_otherwise(ty, &forwarded.callee.instantiation)
            }
            Held::Impl(held) => self.held_otherwise(ty, &held.within),
        }
    }

    /// Whether `projection` is the item of the impl's own iterator, which the impl `held` says
    /// holds otherwise than the caller.
    pub(super) fn item_held_otherwise(&self, projection: &Type, held: &Held<'_>) -> bool {
        match held {
            Held::Impl(held) => item_of(projection, &held.self_ty, &held.within)
                .is_some_and(|item| self.held_otherwise(&item, &held.within)),
            Held::Alike | Held::Callee(_) => false,
        }
    }

    /// The witness of `on`, a bound at the types of the code `held` says holds them, by `proof`,
    /// its proof at the caller's: as it is where that code holds them as the caller does, the
    /// view's of a bound of the view, the impl's form's of a bound of the impl's own type, and a
    /// function's `Clone` or `Copy` as a call hands it.
    pub(super) fn side_witness(
        &self,
        on: &TraitRef,
        proof: &Proof,
        held: &Held<'_>,
        span: SpanId,
    ) -> Option<SwiftType> {
        // A bound may name the type it bounds again, as a conversion of a type into itself does.
        if on
            .types()
            .any(|argument| *argument != on.self_ty && self.held_at(argument, held))
            && !argued(on, held)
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
        let erased_param = |instantiation: &Instantiation| match &on.self_ty {
            Type::Parameter(param)
                if functional
                    && instantiation
                        .erased
                        .iter()
                        .any(|erased| erased.param == *param) =>
            {
                Some(param.clone())
            }
            Type::Parameter(_)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => None,
        };
        match held {
            Held::Alike => self.witness_type(proof, span),
            Held::Callee(handing) => {
                let callee = &handing.forwarded.callee;
                if on.self_ty == handing.forwarded.bound.self_ty {
                    return self.view_bound_witness(*handing, on, proof, span);
                }
                if let Some(param) = erased_param(&callee.instantiation) {
                    let owning = if callee.instantiation.owning.contains(&param) {
                        vec![param.clone()]
                    } else {
                        Vec::new()
                    };
                    let taken = Taken {
                        located: callee.located.contains(&param),
                        callables: callee.callables,
                        owning: &owning,
                        programs: &[],
                        instantiation: None,
                    };
                    return self.proof_witness(on, proof, &taken, span);
                }
                self.unsupported(Some(span), OTHERWISE)
            }
            Held::Impl(held) => {
                // The impl's own type, which the code handing the view registered the crossing
                // of each way, at the impl's form.
                if on.self_ty == held.self_ty {
                    let caller = self.witness_type(proof, span)?;
                    let element = if let Some(Type::Slice(element)) = on.types().next() {
                        Some(self.callee_type(element, &held.within, span)?)
                    } else {
                        None
                    };
                    let members = self.form_members(on, held, span)?;
                    self.converted_proved(on, proof, held, span)?;
                    return self.form_witness(
                        &held.form,
                        (on, &caller),
                        element.as_ref(),
                        &members,
                        span,
                    );
                }
                if erased_param(&held.within).is_some() {
                    let taken = Taken {
                        located: true,
                        callables: true,
                        owning: &held.within.owning,
                        programs: &[],
                        instantiation: None,
                    };
                    return self.proof_witness(on, proof, &taken, span);
                }
                self.unsupported(Some(span), OTHERWISE)
            }
        }
    }

    /// The impl's form of each parameter of the trait of `on`, a bound of the crate's of the
    /// impl's own iterator, that the impl holds otherwise than the caller, and the caller's.
    fn form_members(
        &self,
        on: &TraitRef,
        held: &ImplHeld,
        span: SpanId,
    ) -> Option<Vec<FormMember>> {
        let TraitId::User(symbol) = on.trait_id else {
            return Some(Vec::new());
        };
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(span, "rydshift: a trait the crate does not have");
            return None;
        };
        let params = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self);
        let mut members = Vec::new();
        for (param, argument) in params.zip(&on.arguments) {
            let GenericArgument::Type(argument) = argument else {
                continue;
            };
            if *argument == on.self_ty || !self.held_otherwise(argument, &held.within) {
                continue;
            }
            members.push(FormMember {
                name: param.id.name.clone(),
                held: self.callee_type(argument, &held.within, span)?,
                caller: self.swift_type(&held.within.instantiated(argument), Some(span))?,
            });
        }
        Some(members)
    }

    /// The glue at the side `held` says of `projection`, what a bound of a method's own gives of
    /// a type that side holds otherwise than the caller: of the item of the view, or of the
    /// impl's own iterator, what that side holds the item as.
    pub(super) fn side_glue(
        &self,
        projection: &Type,
        held: &Held<'_>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (item, within) = match held {
            Held::Alike => return self.unsupported(Some(span), OTHERWISE),
            Held::Callee(handing) => {
                let callee = &handing.forwarded.callee;
                let fixed = callee
                    .projections
                    .iter()
                    .find(|equality| equality.projection == *projection)
                    .map(|equality| equality.value.clone());
                (fixed, &callee.instantiation)
            }
            Held::Impl(held) => (
                item_of(projection, &held.self_ty, &held.within),
                &held.within,
            ),
        };
        let Some(Type::Parameter(param)) = item else {
            return self.unsupported(Some(span), OTHERWISE);
        };
        Some(self.parameter_held(&param, within, span)?.1)
    }
}
