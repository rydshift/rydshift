//! The layouts a call of a trait's method hands the member or the default that meets it
//! (`Layouts::requirements`), after the records of the method's own bounds: those of the types its
//! own type parameters build that what meets it sorts by.

use rydshift_ir::item::Item;
use rydshift_ir::symbol::SymbolId;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::Positional;

impl<'a> TsCodegen<'_, 'a> {
    /// The layouts each call of the trait method `method` hands it: whether each must be.
    pub(crate) fn required_layouts(&self, method: SymbolId) -> Vec<bool> {
        self.krate
            .layouts_of(method.krate)
            .map(|layouts| layouts.requirement(method).to_vec())
            .unwrap_or_default()
    }

    /// The layouts each call hands the trait method that `function` meets: a method of an impl
    /// of a trait of the crate's, or a default of one. None for any other function.
    pub(crate) fn met_required(&self, function: SymbolId) -> Vec<bool> {
        let method = match self.index.item_of(function) {
            Some(Item::Impl(implementation)) => {
                let Some(trait_item) = implementation
                    .trait_ref
                    .as_ref()
                    .and_then(|trait_ref| self.index.user_trait(trait_ref.trait_id))
                else {
                    return Vec::new();
                };
                let name = self.krate.symbols.get(function).map(|symbol| &symbol.name);
                trait_item.methods.iter().find(|method| {
                    self.krate
                        .symbols
                        .get(method.symbol)
                        .map(|symbol| &symbol.name)
                        == name
                })
            }
            Some(Item::Trait(trait_item)) => trait_item.methods.iter().find(|method| {
                method
                    .default
                    .as_ref()
                    .is_some_and(|default| default.symbol == function)
            }),
            Some(Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Function(_))
            | None => None,
        };
        method.map_or_else(Vec::new, |method| self.required_layouts(method.symbol))
    }

    /// The parameters of the layouts `required` names, which a call of a trait's method hands
    /// what meets it.
    pub(crate) fn bind_required(&self, required: &[bool]) -> Vec<JsParam<'a>> {
        required
            .iter()
            .enumerate()
            .map(|(index, hard)| self.layout_param(Positional::Required.name(index), *hard))
            .collect()
    }
}
