use super::reach_units;
use crate::call::TraitId;
use crate::generics::{Generics, TraitRef};
use crate::item::{Impl, Item};
use crate::symbol::{CrateKey, SymbolId};
use crate::types::Type;

fn symbol(index: usize) -> SymbolId {
    SymbolId {
        krate: CrateKey(11),
        index,
    }
}

/// Nothing but the bound names the trait, which has no member a function could call.
#[test]
fn an_inherent_impl_needs_the_traits_it_is_bound_by() {
    let implementation = Impl {
        symbol: symbol(1),
        trait_ref: None,
        self_ty: Type::Unit,
        generics: Generics {
            bounds: vec![TraitRef {
                trait_id: TraitId::User(symbol(5)),
                self_ty: Type::Unit,
                arguments: Vec::new(),
            }],
            ..Generics::default()
        },
        functions: Vec::new(),
        given: Vec::new(),
        associated_types: Vec::new(),
        associated_constants: Vec::new(),
        copy_parts: Vec::new(),
        trait_bounds: Vec::new(),
        fixed: Vec::new(),
    };
    let units = reach_units(&Item::Impl(implementation));
    assert!(
        units
            .iter()
            .any(|unit| unit.symbol == symbol(1) && unit.uses.contains(&symbol(5)))
    );
}
