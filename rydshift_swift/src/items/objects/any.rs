//! `dyn Any`, the runtime's `DynAny`: the value it was made of, told apart by the identity of its
//! type, which a trait with `Any` as a supertrait holds too. Each function that tells a value
//! apart by its type through one, and the identity it gives.

use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::any::AnyFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::made::{Made, Pointer};
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// The `DynAny` of the value `made` is over, whose `Any` `proof` proves: made of its place
    /// where the object may lend it mutably, and of the value where it is a shared borrow or an
    /// object of the runtime's that changes in place.
    pub(super) fn any_value(
        &mut self,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let held = made.held.clone();
        let in_place = mutable_reference_is_object(made.concrete);
        let (label, value) = match made.pointer {
            Pointer::Shared => ("shared", held),
            Pointer::Boxed if in_place => ("shared", held.member("value")),
            Pointer::Boxed => {
                let written = self.fresh("written");
                let ty = self.ty(made.concrete, span)?;
                ("place", mut_ref(held.member("value"), ty, written))
            }
            Pointer::Mutable => (if in_place { "shared" } else { "place" }, held),
        };
        Some(Runtime::DynAny.value().call_with(vec![
            Argument::unlabelled(self.any_identity(proof, span)?),
            Argument {
                label: Some(label.to_owned()),
                value,
            },
            Argument::unlabelled(made.glue.clone()),
            Argument::unlabelled(self.made_layout(made, span)?),
        ]))
    }

    /// The `DynAny` of a `Box<dyn Any>` made of a box of `value`, whose `Any` `proof` proves: it
    /// owns the value, which it drops unless a downcast moves it out, as a panic's payload does.
    pub(crate) fn owned_any(
        &mut self,
        proof: &Proof,
        value: SwiftExpression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let owned = &proof.trait_ref.self_ty;
        let boxed = Runtime::Box.ty(vec![self.ty(owned, span)?]);
        let held = self.spill(SwiftExpression::TypeName(boxed).call(vec![value]), out);
        let glue = self.object_glue(Some(owned), held.clone().member("value"), span)?;
        // The layout of the payload, which the proof carries and the object keeps.
        let layout = match proof.layouts {
            Some(site) => SwiftExpression::TypeName(self.module.handed_layout_kind(site, span)?)
                .member("rust"),
            None => {
                self.module.error(
                    span,
                    "rydshift: a payload boxed as `dyn Any` without its layout",
                );
                return None;
            }
        };
        let made = Made {
            concrete: owned,
            pointer: Pointer::Boxed,
            held,
            layout: Some(layout),
            glue,
        };
        self.any_value(proof, &made, span)
    }

    /// The identity of the type `proof` proves `Any` of, which its witness gives.
    fn any_identity(&self, proof: &Proof, span: SpanId) -> Option<SwiftExpression> {
        Some(self.witness(proof, span)?.member("typeId").call(Vec::new()))
    }

    /// A function of `Any`: `TypeId::of`, and what tells a `dyn Any` apart by the type its call
    /// names, whose `Any` the call proves. A `downcast_mut` of a type that changes in place gives
    /// the object, which is its own `&mut`.
    pub(crate) fn any_function(
        &mut self,
        function: AnyFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = call.proofs.first() else {
            self.module.error(
                span,
                "rydshift: a function of `Any` without the `Any` of its type",
            );
            return None;
        };
        let identity = self.any_identity(proof, span)?;
        if function == AnyFunction::TypeOf {
            return Some(identity);
        }
        let named = &proof.trait_ref.self_ty;
        let held = SwiftExpression::Metatype(self.ty(named, span)?);
        let receiver = arguments.first().map(|first| &first.ty);
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(value) = values.next() else {
            self.module
                .error(span, "rydshift: a downcast without its trait object");
            return None;
        };
        let (method, object) = match function {
            AnyFunction::TypeOf => return Some(identity),
            AnyFunction::Is => ("holds", self.object_base(receiver, value, span)?),
            AnyFunction::DowncastRef => ("downcastRef", self.object_base(receiver, value, span)?),
            AnyFunction::DowncastMut if mutable_reference_is_object(named) => {
                ("downcastRef", self.object_base(receiver, value, span)?)
            }
            AnyFunction::DowncastMut => ("downcastMut", self.object_base(receiver, value, span)?),
            // The box itself, which the runtime gives back where the value is of another type.
            AnyFunction::BoxDowncast => ("downcast", value),
        };
        let mut handed = vec![identity];
        if function != AnyFunction::Is {
            handed.push(held);
        }
        Some(object.member(method).call(handed))
    }

    /// `Any::type_id` through a trait object, which `proof` proves by its vtable: the identity
    /// the `DynAny` it is, or holds for its trait's supertrait, gives, once what is borrowed is
    /// evaluated.
    pub(crate) fn object_type_id(
        &mut self,
        proof: &Proof,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (ProofSource::Vtable { supertraits }, Type::TraitObject(object)) =
            (&proof.source, &proof.trait_ref.self_ty)
        else {
            self.module.error(
                span,
                "rydshift: the identity of a trait object's type of an impl other than its vtable",
            );
            return None;
        };
        let receiver = arguments.first().map(|first| &first.ty);
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(value) = values.next() else {
            self.module.error(
                span,
                "rydshift: a call of a method of a trait object without its receiver",
            );
            return None;
        };
        let base = self.object_base(receiver, value, span)?;
        let any = match object.trait_id {
            TraitId::Std(StdTrait::Any) if supertraits.is_empty() => base,
            TraitId::User(_) => self.supertrait_object(base, object, supertraits, None, span)?,
            TraitId::Std(_) => {
                self.module.error(
                    span,
                    "rydshift: `Any::type_id` dispatched through another standard trait's vtable",
                );
                return None;
            }
        };
        Some(any.member("typeId").call(Vec::new()))
    }
}
