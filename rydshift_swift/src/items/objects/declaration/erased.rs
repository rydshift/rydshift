//! A parameter of a trait that a bound of it by a trait a closure meets erases: the trait's
//! protocol takes it as the runtime's `Owning` or the function the bound spells out, and so does
//! the protocol of its objects, whatever the object fixes it at. A call through the object is a
//! call of its witness, handed what a call through a bound hands (`calls/functions`).

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::own_bound;
use crate::items::objects::shape::{ObjectShape, fixing};
use crate::runtime::Runtime;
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
        (method, ty): (SymbolId, &Type),
        object: &TraitObject,
        inout: bool,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let fixed = self.object_fixed(shape, ty, object);
        self.in_trait_scope(shape, || {
            if inout {
                self.swift_inout_type(&fixed, span)
            } else {
                self.object_slot_type(method, ty, &fixed, span)
            }
        })
    }

    /// The Swift type of what the trait's method `method` declares as `declared`, `fixed` at an
    /// object of it: a shared reference is its `MutRef` or `MutSlice` where the method's
    /// requirement keeps it, whatever the object fixes, and the value otherwise.
    fn object_slot_type(
        &self,
        method: SymbolId,
        declared: &Type,
        fixed: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let (
            Type::Reference { mutable: false, .. },
            Type::Reference {
                mutable: false,
                pointee,
            },
        ) = (declared, fixed)
        else {
            return self.swift_type(fixed, span);
        };
        let kept = self
            .context
            .index
            .declared_method(method)
            .is_some_and(|(trait_item, _)| self.kept_requirement(trait_item, declared));
        if !kept {
            return self.swift_type(
                if self.held_reference(fixed) {
                    pointee
                } else {
                    fixed
                },
                span,
            );
        }
        Some(match &**pointee {
            Type::Slice(element) => Runtime::MutSlice.ty(vec![self.swift_type(element, span)?]),
            _ => Runtime::MutRef.ty(vec![self.swift_type(pointee, span)?]),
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
            return fixing(ty, shape, object);
        }
        ty.replaced(&|part| {
            if let Type::Parameter(parameter) = part
                && erased_parameters.contains(parameter)
            {
                return Some(part.clone());
            }
            if matches!(part, Type::Parameter(_) | Type::Projection { .. }) {
                let replaced = fixing(part, shape, object);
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
