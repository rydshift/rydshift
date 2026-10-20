//! The parts of the IR's items that are reached, generated and failed on their own.

use std::collections::{BTreeMap, BTreeSet};

use crate::ir::Module;
use crate::ir::item::Item;
use crate::ir::references::shapes::type_symbols;
use crate::ir::references::{expression_symbols, function_symbols, item_symbols};
use crate::ir::symbol::SymbolId;

/// A part of an item that is reached, generated and failed on its own: a free item, or a
/// function or an associated constant of an inherent impl, which the impl's other members do
/// not need. A trait impl is one, since its record needs every member.
pub struct ReachUnit {
    pub symbol: SymbolId,
    /// The symbols declared in it, each of which names it.
    pub declared: Vec<SymbolId>,
    /// What it names, and so needs: a member of an inherent impl needs the impl, and a type
    /// with a destructor needs the destructor.
    pub uses: BTreeSet<SymbolId>,
}

/// The units `item` is reached and failed by.
pub fn reach_units(item: &Item) -> Vec<ReachUnit> {
    let Item::Impl(implementation) = item else {
        let mut uses = BTreeSet::new();
        item_symbols(item, &mut uses);
        if let Item::Adt(adt) = item {
            uses.extend(adt.destructor);
        }
        return vec![ReachUnit {
            symbol: item.symbol(),
            declared: item.declared_symbols(),
            uses,
        }];
    };
    if implementation.trait_ref.is_some() {
        let mut uses = BTreeSet::new();
        item_symbols(item, &mut uses);
        return vec![ReachUnit {
            symbol: item.symbol(),
            declared: item.declared_symbols(),
            uses,
        }];
    }
    let mut own = BTreeSet::new();
    type_symbols(&implementation.self_ty, &mut own);
    let mut units = vec![ReachUnit {
        symbol: implementation.symbol,
        declared: vec![implementation.symbol],
        uses: own,
    }];
    for function in &implementation.functions {
        let mut uses = BTreeSet::from([implementation.symbol]);
        function_symbols(function, &mut uses);
        units.push(ReachUnit {
            symbol: function.symbol,
            declared: vec![function.symbol],
            uses,
        });
    }
    for constant in &implementation.associated_constants {
        let mut uses = BTreeSet::from([implementation.symbol]);
        type_symbols(&constant.ty, &mut uses);
        expression_symbols(&constant.value, &mut uses);
        units.push(ReachUnit {
            symbol: constant.symbol,
            declared: vec![constant.symbol],
            uses,
        });
    }
    units
}

/// The units of a crate's modules, found by any symbol declared in each.
pub struct UnitIndex {
    units: Vec<ReachUnit>,
    declaring: BTreeMap<SymbolId, usize>,
}

impl UnitIndex {
    pub fn new(modules: &[Module]) -> UnitIndex {
        let units: Vec<ReachUnit> = modules
            .iter()
            .flat_map(|module| &module.items)
            .flat_map(reach_units)
            .collect();
        let declaring = units
            .iter()
            .enumerate()
            .flat_map(|(index, unit)| unit.declared.iter().map(move |symbol| (*symbol, index)))
            .collect();
        UnitIndex { units, declaring }
    }

    /// The unit `symbol` is declared in.
    pub fn unit(&self, symbol: SymbolId) -> Option<&ReachUnit> {
        self.units.get(*self.declaring.get(&symbol)?)
    }
}

/// The units `roots` reach, and whatever those reach in turn. `unit_of` gives the unit a symbol
/// is declared in and what it uses, or none for a symbol that is not followed.
pub fn reach_from<Error>(
    roots: impl IntoIterator<Item = SymbolId>,
    mut unit_of: impl FnMut(SymbolId) -> Result<Option<(SymbolId, Vec<SymbolId>)>, Error>,
) -> Result<BTreeSet<SymbolId>, Error> {
    let mut reached = BTreeSet::new();
    let mut pending: Vec<SymbolId> = roots.into_iter().collect();
    let mut seen = BTreeSet::new();
    while let Some(symbol) = pending.pop() {
        if !seen.insert(symbol) {
            continue;
        }
        let Some((unit, uses)) = unit_of(symbol)? else {
            continue;
        };
        if reached.insert(unit) {
            pending.extend(uses);
        }
    }
    Ok(reached)
}
