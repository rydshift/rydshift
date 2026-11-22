//! A parameter of a trait that a bound of it by a trait a closure meets erases: the trait's
//! protocol takes it as the runtime's `Owning` or the function the bound spells out, and so does
//! the protocol of its objects, whatever the object fixes it at. A call through the object is a
//! call of its witness, handed what a call through a bound hands (`calls/functions`).

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::own_bound;
use crate::items::objects::shape::{ObjectShape, fixing};
use crate::swift::Type as SwiftType;

impl<'ir> SwiftCodegen<'ir> {
    /// The parameters of `shape`'s trait its own bounds erase.
    pub(crate) fn erased_trait_parameters(&self, shape: &ObjectShape<'_>) -> Vec<GenericParamId> {
        self.context
            .index
            .trait_item(shape.symbol)
            .map(|trait_item| {
                erased(&trait_item.generics, ErasedOf::Parent)
                    .into_iter()
                    .map(|erased| erased.param)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// `ty`, a type a method of `shape`'s trait takes or gives, as its object's protocol writes
    /// it at `object`: each member fixed, but a parameter the trait erases as the trait's protocol
    /// writes it.
    pub(crate) fn object_member_type(
        &self,
        shape: &ObjectShape<'_>,
        ty: &Type,
        object: &TraitObject,
        inout: bool,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let fixed = self.object_fixed(shape, ty, object);
        self.in_trait_scope(shape, || {
            if inout {
                self.swift_inout_type(&fixed, span)
            } else {
                self.swift_type(&fixed, span)
            }
        })
    }

    /// `ty`, of `shape`'s trait, with each member fixed at `object` but the parameters the trait
    /// erases, which `in_trait_scope` writes as its protocol does.
    pub(crate) fn object_fixed(
        &self,
        shape: &ObjectShape<'_>,
        ty: &Type,
        object: &TraitObject,
    ) -> Type {
        let erased_parameters = self.erased_trait_parameters(shape);
        if erased_parameters.is_empty() {
            return fixing(ty, shape.symbol, &shape.associated, object);
        }
        ty.replaced(&|part| {
            if let Type::Parameter(parameter) = part
                && erased_parameters.contains(parameter)
            {
                return Some(part.clone());
            }
            if matches!(part, Type::Parameter(_) | Type::Projection { .. }) {
                let replaced = fixing(part, shape.symbol, &shape.associated, object);
                return (replaced != *part).then_some(replaced);
            }
            None
        })
    }

    /// What `make` writes where the parameters `shape`'s trait erases are written as its
    /// protocol writes them, where it erases any.
    pub(crate) fn in_trait_scope<Made>(
        &self,
        shape: &ObjectShape<'_>,
        make: impl FnOnce() -> Option<Made>,
    ) -> Option<Made> {
        if self.erased_trait_parameters(shape).is_empty() {
            return make();
        }
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let own = own_bound(trait_item)?;
        self.trait_scoped(trait_item, own, make)
    }
}
