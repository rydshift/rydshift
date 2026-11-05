//! The layouts a call of a trait's method hands the member or the default that meets it
//! (`Layouts::requirements`), after the witnesses of the method's bounds: those of the types its
//! own type parameters build that what meets it sorts by.

use rydshift_ir::symbol::SymbolId;

use super::Wanted;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Generic, Param, Type};

/// The parameter of the layout at `index` among those a call of a trait's method hands the
/// member or the default that meets it.
pub(super) fn required_parameter(index: usize) -> String {
    format!("required{index}")
}

/// The type parameter of the same.
pub(super) fn required_kind_parameter(index: usize) -> Type {
    Type::Named {
        path: vec![required_kind_generic(index).name],
        arguments: Vec::new(),
    }
}

/// The declaration of the type parameter of the same.
fn required_kind_generic(index: usize) -> Generic {
    Generic {
        name: format!("Required{index}"),
        conforms: Some(Runtime::TypeLayoutKind.ty(Vec::new())),
    }
}

impl SwiftCodegen<'_> {
    /// The layouts each call of the trait method `method` hands it: whether each must be.
    pub(crate) fn required_layouts(&self, method: SymbolId) -> Vec<bool> {
        self.context
            .krate
            .layouts_of(method.krate)
            .map(|layouts| layouts.requirement(method).to_vec())
            .unwrap_or_default()
    }

    /// The layouts each call hands the trait method that `function`, a method of an impl of the
    /// trait `trait_symbol` or a default of it, meets.
    pub(crate) fn met_required(&self, trait_symbol: SymbolId, function: SymbolId) -> Vec<bool> {
        let name = self.symbol_name(function);
        self.context
            .index
            .trait_item(trait_symbol)
            .and_then(|trait_item| {
                trait_item.methods.iter().find(|method| {
                    method
                        .default
                        .as_ref()
                        .is_some_and(|default| default.symbol == function)
                        || self.symbol_name(method.symbol) == name
                })
            })
            .map(|method| self.required_layouts(method.symbol))
            .unwrap_or_default()
    }

    /// The generics and the parameters of the layouts `required` names, which a call of a trait's
    /// method hands what meets it, after the witnesses of its bounds.
    pub(crate) fn required_params(required: &[bool]) -> (Vec<Generic>, Vec<Param>) {
        let mut generics = Vec::new();
        let mut params = Vec::new();
        for (index, must) in required.iter().enumerate() {
            let ty = match Wanted::from(*must) {
                Wanted::Always => {
                    generics.push(required_kind_generic(index));
                    Type::Metatype(Box::new(required_kind_parameter(index)))
                }
                Wanted::Possibly => Type::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![Runtime::SortLayout.ty(Vec::new())],
                },
            };
            params.push(Param {
                label: None,
                name: required_parameter(index),
                ty,
                inout: false,
            });
        }
        (generics, params)
    }
}
