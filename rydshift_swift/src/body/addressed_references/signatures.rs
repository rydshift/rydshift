//! Which slots of a function's signature take or give an addressed reference as its `MutRef`:
//! those of a function that keeps them (`addressed_parameter`), and those a trait declares of a
//! type parameter or a projection, which generic code holds as what it is instantiated at. Any
//! other slot takes and gives the value, as a trait's requirement declares it.

use rydshift_ir::item::{Function, TraitMethod};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::index::Owner;
use crate::swift::Type as SwiftType;

/// A parameter of a function, by position, or its result.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Slot {
    Parameter(usize),
    Output,
}

impl<'ir> SwiftCodegen<'ir> {
    /// Whether `ty` is a shared reference held as the `MutRef` of its place wherever its type is
    /// written: one to a value Swift holds by value whose address the crate reads.
    pub(crate) fn held_reference(&self, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Reference { mutable: false, pointee }
                if !matches!(**pointee, Type::Str | Type::Slice(_) | Type::TraitObject(_))
                    && self.addressed_pointee(pointee)
        )
    }

    /// Whether `function` takes or gives the addressed reference `ty` at `slot` as its `MutRef`.
    pub(crate) fn signature_ref(&self, function: &Function, slot: Slot, ty: &Type) -> bool {
        if !self.held_reference(ty) {
            return false;
        }
        if self.addressed_parameter(function, ty) {
            return true;
        }
        self.trait_requirement_of(function.symbol)
            .and_then(|method| declared_at(method, slot))
            .is_some_and(names_parameter)
    }

    /// Whether a call of the trait's method `method` hands or takes the addressed reference `ty`
    /// at `slot` as its `MutRef`: where the trait declares it of a type parameter or a projection.
    pub(crate) fn requirement_ref(&self, method: SymbolId, slot: Slot, ty: &Type) -> bool {
        self.held_reference(ty)
            && self
                .context
                .index
                .trait_method(method)
                .and_then(|declared| declared_at(declared, slot))
                .is_some_and(names_parameter)
    }

    /// The method of a trait that `function` is an impl's of, or the default of.
    pub(crate) fn trait_requirement_of(&self, function: SymbolId) -> Option<&'ir TraitMethod> {
        let index = &self.context.index;
        match index.function(function)?.0 {
            Owner::TraitImpl(implementation) => {
                let trait_ref = implementation.trait_ref.as_ref()?;
                let rydshift_ir::call::TraitId::User(trait_symbol) = trait_ref.trait_id else {
                    return None;
                };
                let trait_item = index.trait_item(trait_symbol)?;
                let symbols = &self.context.krate.symbols;
                let name = symbols.get(function).map(|symbol| &symbol.name);
                trait_item.methods.iter().find(|method| {
                    symbols.get(method.symbol).map(|symbol| &symbol.name) == name
                })
            }
            Owner::Trait(trait_item) => trait_item.methods.iter().find(|method| {
                method
                    .default
                    .as_ref()
                    .is_some_and(|default| default.symbol == function)
            }),
            Owner::Module | Owner::Inherent(_) => None,
        }
    }

    /// The Swift type of the slot `slot` of `function`, of type `ty`: an addressed reference it
    /// takes or gives as the value is written as that value's type.
    pub(crate) fn slot_type(
        &self,
        function: &Function,
        slot: Slot,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        match ty {
            Type::Reference { pointee, .. }
                if self.held_reference(ty) && !self.signature_ref(function, slot, ty) =>
            {
                self.swift_type(pointee, Some(span))
            }
            _ => self.swift_type(ty, Some(span)),
        }
    }

    /// The Swift type of what a trait's requirement declares at a slot, `ty`: an addressed
    /// reference of a concrete type is the value, which every impl takes and gives.
    pub(crate) fn requirement_slot_type(&self, ty: &Type, span: Option<SpanId>) -> Option<SwiftType> {
        match ty {
            Type::Reference { pointee, .. } if self.held_reference(ty) => {
                self.swift_type(pointee, span)
            }
            _ => self.swift_type(ty, span),
        }
    }
}

/// What `method` declares at `slot`.
fn declared_at(method: &TraitMethod, slot: Slot) -> Option<&Type> {
    match slot {
        Slot::Parameter(position) => method.params.get(position),
        Slot::Output => Some(&method.output),
    }
}

/// Whether `declared` is a type parameter, `Self` among them, or a projection.
fn names_parameter(declared: &Type) -> bool {
    matches!(declared, Type::Parameter(_) | Type::Projection { .. })
}
