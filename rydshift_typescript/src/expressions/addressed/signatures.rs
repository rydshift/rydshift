//! Which slots of a function's signature take or give an addressed reference as its `Ref`: those
//! of a function that keeps them (`addressed_parameter`), and those a trait declares of a type
//! parameter or a projection, which generic code holds as what it is instantiated at.

use rydshift_ir::item::{Function, Item, TraitMethod};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;

/// A parameter of a function, by position, or its result.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Slot {
    Parameter(usize),
    Output,
}

impl<'ir> TsCodegen<'ir, '_> {
    /// Whether `function` takes or gives the addressed reference `ty` at `slot` as its `Ref`.
    pub(crate) fn signature_ref(&self, function: &Function, slot: Slot, ty: &Type) -> bool {
        if !self.addressed_reference(ty) {
            return false;
        }
        if self.addressed_parameter(function, ty) {
            return true;
        }
        self.requirement_of(function.symbol)
            .and_then(|method| declared_at(method, slot))
            .is_some_and(names_parameter)
    }

    /// Whether a call of the trait's method `method` hands or takes the addressed reference `ty`
    /// at `slot` as its `Ref`: where the trait declares it of a type parameter or a projection.
    pub(crate) fn requirement_ref(&self, method: SymbolId, slot: Slot, ty: &Type) -> bool {
        self.addressed_reference(ty)
            && self
                .declared_method(method)
                .and_then(|declared| declared_at(declared, slot))
                .is_some_and(names_parameter)
    }

    /// The method of a trait of the crate's that `function` is an impl's of, or the default of.
    pub(crate) fn requirement_of(&self, function: SymbolId) -> Option<&'ir TraitMethod> {
        match self.index.item_of(function)? {
            Item::Impl(implementation) => {
                let trait_item = self
                    .index
                    .user_trait(implementation.trait_ref.as_ref()?.trait_id)?;
                let name = self.krate.symbols.get(function).map(|symbol| &symbol.name);
                trait_item.methods.iter().find(|method| {
                    self.krate
                        .symbols
                        .get(method.symbol)
                        .map(|symbol| &symbol.name)
                        == name
                })
            }
            Item::Trait(trait_item) => trait_item.methods.iter().find(|method| {
                method
                    .default
                    .as_ref()
                    .is_some_and(|default| default.symbol == function)
            }),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Function(_) => None,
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
