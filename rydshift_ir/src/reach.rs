//! The parts of the IR's items that are reached, generated and failed on their own.

pub mod instances;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use crate::backend::Items;
use crate::call::CallItem;
use crate::held::HeldItems;
use crate::host::web::workers::{ClosureInstances, ValueInstances};
use crate::island::home::SharedObject;
use crate::item::{Code, Item, Trait};
use crate::references::bounds::generics_symbols;
use crate::references::calls::call_symbols;
use crate::references::shapes::type_symbols;
use crate::references::{References, expression_symbols, function_symbols, item_symbols};
use crate::symbol::SymbolId;
use crate::{Crate, CrateKey, Module, Origin};

/// A part of an item that is reached, generated and failed on its own: a free item, a function or
/// an associated constant of an inherent impl, which the impl's other members do not need, or a
/// method of a trait that stands for a protocol of the platform's, which its other methods do not
/// need. A trait impl is one, since its record needs every member.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ReachUnit {
    pub symbol: SymbolId,
    /// The symbols declared in it, each of which names it.
    pub declared: Vec<SymbolId>,
    /// What it names, and so needs: a member of an inherent impl needs the impl, and a type
    /// with a destructor needs the destructor.
    pub uses: BTreeSet<SymbolId>,
}

/// What a part of an item needs: what it names, and the methods of traits it calls.
#[derive(Default)]
struct Uses(BTreeSet<SymbolId>);

impl References for Uses {
    fn symbol(&mut self, symbol: SymbolId) {
        self.0.insert(symbol);
    }

    fn trait_method(&mut self, method: SymbolId) {
        self.0.insert(method);
    }
}

impl Uses {
    /// What a member of the item `symbol` needs beside what it names.
    fn of_member(symbol: SymbolId) -> Uses {
        Uses(BTreeSet::from([symbol]))
    }
}

/// What `item` needs.
pub fn item_uses(item: &Item) -> BTreeSet<SymbolId> {
    let mut uses = Uses::default();
    item_symbols(item, &mut uses);
    uses.0
}

/// The units of `trait_item`, which stands for a protocol of the platform's: the trait, and each
/// of its methods, which names types of the platform's nothing else of the trait needs.
fn host_trait_units(trait_item: &Trait) -> Vec<ReachUnit> {
    let mut own = Uses::default();
    for supertrait in &trait_item.supertraits {
        type_symbols(&supertrait.self_ty, &mut own);
        for argument in supertrait.types() {
            type_symbols(argument, &mut own);
        }
    }
    let mut units = vec![ReachUnit {
        symbol: trait_item.symbol,
        declared: vec![trait_item.symbol],
        uses: own.0,
    }];
    for method in &trait_item.methods {
        let mut uses = Uses::of_member(trait_item.symbol);
        for ty in method.params.iter().chain([&method.output]) {
            type_symbols(ty, &mut uses);
        }
        if let Some(default) = &method.default {
            function_symbols(default, &mut uses);
        }
        units.push(ReachUnit {
            symbol: method.symbol,
            declared: vec![method.symbol],
            uses: uses.0,
        });
    }
    units
}

/// The units `item` is reached and failed by.
pub fn reach_units(item: &Item) -> Vec<ReachUnit> {
    if let Item::Trait(trait_item) = item
        && trait_item.host.is_some()
    {
        return host_trait_units(trait_item);
    }
    let implementation = match item {
        Item::Impl(implementation) if implementation.trait_ref.is_none() => implementation,
        Item::Impl(_)
        | Item::Trait(_)
        | Item::Adt(_)
        | Item::TypeAlias(_)
        | Item::Constant(_)
        | Item::Function(_) => {
            let mut uses = item_uses(item);
            if let Item::Adt(adt) = item {
                uses.extend(adt.destructor);
            }
            return vec![ReachUnit {
                symbol: item.symbol(),
                declared: item.declared_symbols(),
                uses,
            }];
        }
    };
    let mut own = Uses::default();
    type_symbols(&implementation.self_ty, &mut own);
    // A function of it is declared with the records of its bounds.
    generics_symbols(&implementation.generics, &mut own);
    let mut units = vec![ReachUnit {
        symbol: implementation.symbol,
        declared: vec![implementation.symbol],
        uses: own.0,
    }];
    for function in &implementation.functions {
        let mut uses = Uses::of_member(implementation.symbol);
        function_symbols(function, &mut uses);
        units.push(ReachUnit {
            symbol: function.symbol,
            declared: vec![function.symbol],
            uses: uses.0,
        });
    }
    for constant in &implementation.associated_constants {
        let mut uses = Uses::of_member(implementation.symbol);
        type_symbols(&constant.ty, &mut uses);
        expression_symbols(&constant.body.value, &mut uses);
        units.push(ReachUnit {
            symbol: constant.symbol,
            declared: vec![constant.symbol],
            uses: uses.0,
        });
    }
    units
}

/// The units of `modules`, which a crate that links theirs reads in place of their bodies, as
/// `held` kept them of the bodies written out. An island function's codecs make the trait objects
/// whose allocations cross, `objects`, by their functions.
pub fn units(modules: &[Module], held: &HeldItems, objects: &[SharedObject]) -> Vec<ReachUnit> {
    modules
        .iter()
        .flat_map(|module| &module.items)
        .flat_map(|item| {
            let mut units = held.units_of(item);
            if let Item::Function(function) = item
                && matches!(function.code, Code::Island(_))
            {
                for unit in &mut units {
                    unit.uses.extend(
                        objects
                            .iter()
                            .flat_map(|object| [object.shares, object.registers, object.holds]),
                    );
                }
            }
            units
        })
        .collect()
}

/// The units of a crate's modules, found by any symbol declared in each.
pub struct UnitIndex<'units> {
    units: Cow<'units, [ReachUnit]>,
    declaring: BTreeMap<SymbolId, usize>,
}

impl<'units> UnitIndex<'units> {
    /// The index of `units`, as `units` gives them of a crate's modules.
    pub fn of(units: Cow<'units, [ReachUnit]>) -> Self {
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

/// The units of the dependencies generated in the build that `roots`, what `krate` uses of
/// them, reach through one another.
pub fn reached_dependency_units(
    krate: &Crate,
    roots: impl IntoIterator<Item = SymbolId>,
) -> BTreeSet<SymbolId> {
    let generated: BTreeMap<CrateKey, UnitIndex> = krate
        .linked
        .iter()
        .filter(|linked| matches!(linked.origin, Origin::Dependency { .. }))
        .map(|linked| (linked.key, UnitIndex::of(Cow::Borrowed(&linked.units))))
        .collect();
    let Ok(reached) = reach_from::<std::convert::Infallible>(roots, |symbol| {
        Ok(generated
            .get(&symbol.krate)
            .and_then(|units| units.unit(symbol))
            .map(|unit| (unit.symbol, unit.uses.iter().copied().collect())))
    });
    reached
}

/// What the registrations of `krate` name of the crates it links: each generic function of theirs
/// it registers instances of a closure or a value of, and what each instance's call is at.
pub fn registration_uses(krate: &Crate) -> BTreeSet<SymbolId> {
    let mut uses = Uses::default();
    for instances in &krate.linked_closure_instances {
        for instance in &instances.instances {
            call_symbols(&instance.enclosing, &mut uses);
        }
    }
    for instances in &krate.linked_value_instances {
        uses.symbol(instances.function);
        for instance in &instances.instances {
            call_symbols(&instance.enclosing, &mut uses);
        }
    }
    uses.0
}

/// What a crate's registrations of the instances of the functions `declared`, a unit's own, name:
/// what each instance's call is at, of the closures written in them and of the values they make,
/// which may be of the linked crates' types and impls.
pub fn instance_uses(
    closures: &[ClosureInstances],
    values: &[ValueInstances],
    declared: &[SymbolId],
) -> BTreeSet<SymbolId> {
    let mut uses = Uses::default();
    let of_closures = closures
        .iter()
        .flat_map(|instances| &instances.instances)
        .filter(|instance| {
            matches!(instance.enclosing.item, CallItem::Function(called) if declared.contains(&called))
        });
    let of_values = values
        .iter()
        .filter(|instances| declared.contains(&instances.function))
        .flat_map(|instances| &instances.instances);
    for instance in of_closures.chain(of_values) {
        call_symbols(&instance.enclosing, &mut uses);
    }
    uses.0
}

/// The dependencies generated in the build that `items`, what `krate` generates of itself, and
/// its registrations reach through one another: the only ones the build generates code of that it
/// can name.
pub fn reached_dependencies(krate: &Crate, items: &Items) -> BTreeSet<CrateKey> {
    let roots = krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .flat_map(reach_units)
        .filter(|unit| items.includes(unit.symbol))
        .flat_map(|unit| {
            let registered = instance_uses(
                &krate.closure_instances,
                &krate.value_instances,
                &unit.declared,
            );
            unit.uses.into_iter().chain(registered)
        })
        .chain(registration_uses(krate));
    reached_dependency_units(krate, roots)
        .into_iter()
        .map(|unit| unit.krate)
        .collect()
}
