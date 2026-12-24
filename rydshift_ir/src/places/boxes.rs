//! The types whose boxes one piece of the crate's code or another holds as the same box: generic
//! code's `Box<T>` and the `Box<u32>` of the code that calls it at `u32`. A back end that holds
//! some boxes otherwise than others holds all of those alike, whether or not the crate knows every
//! type the parameter may stand for.

use std::collections::{HashMap, HashSet};

use crate::Crate;
use crate::call::{Call, CallItem, Proof, TraitId, TraitMethodId};
use crate::generics::{GenericParamId, Generics};
use crate::item::{Function, Impl, Item, Trait};
use crate::references::shapes::type_symbols;
use crate::references::{References, item_symbols};
use crate::std_item::StdType;
use crate::symbol::SymbolId;
use crate::types::Type;

use super::instances::{MOST_INSTANCES, Targets, type_parameters};
use super::meets;

/// What each box the crate names holds, those held alike together.
#[derive(Default)]
pub struct BoxedAlike {
    groups: Vec<Vec<Type>>,
    /// What the boxes hold that another crate may take, give or let go of: those its reachable
    /// items name, and those the fields of its types are.
    exposed: HashSet<Type>,
}

impl BoxedAlike {
    /// Those of `krate`, with the boxes the crates it is generated with and links hold as cells.
    pub fn of(krate: &Crate) -> Result<Self, String> {
        let items = || krate.modules.iter().flat_map(|module| module.items.iter());
        let mut walk = Walk::default();
        for item in items() {
            item_symbols(item, &mut walk);
        }
        for held in krate
            .linked
            .iter()
            .flat_map(|linked| linked.addressed.cells())
            .chain(krate.addressed.cells())
        {
            walk.boxed.insert(held.clone());
        }
        let mut exposed = Walk::default();
        for item in items() {
            exposed_types(item, &mut |ty| type_symbols(ty, &mut exposed));
        }
        let mut parameters: HashMap<SymbolId, Vec<GenericParamId>> = HashMap::new();
        for item in items() {
            declared(item, &mut parameters);
        }
        // A linked crate's item is read once, for every parameter list it declares.
        for (symbol, _) in &walk.instanced.ordered {
            if parameters.contains_key(symbol) {
                continue;
            }
            let linked = krate
                .linked
                .iter()
                .find(|linked| linked.key == symbol.krate);
            if let Some(linked) = linked
                && let Some(item) = linked.items.item(*symbol)?
            {
                declared(item, &mut parameters);
            }
        }
        let mut instances: HashMap<GenericParamId, Vec<Type>> = HashMap::new();
        for (symbol, arguments) in &walk.instanced.ordered {
            let Some(params) = parameters.get(symbol) else {
                continue;
            };
            for (param, argument) in params.iter().zip(arguments) {
                instance(&mut instances, param, argument);
            }
        }
        for (required, written) in met_methods(krate)? {
            for (param, argument) in required.iter().zip(written) {
                instance(&mut instances, param, &Type::Parameter(argument));
            }
        }
        Ok(Self::grouped(
            walk.boxed.ordered,
            &instances,
            &Targets::of(krate),
            exposed.boxed.met,
        ))
    }

    /// Whether a box of `held` is one another crate may take, give or let go of. A crate is
    /// generated before those that link it, so a back end holds such a box as a cell whether or
    /// not the crate reads its address, or the crates would hold one box in two ways.
    pub fn exposes(&self, held: &Type) -> bool {
        self.exposed.contains(held)
    }

    /// `boxed` in groups: two types are in one where some instance makes them the same.
    fn grouped(
        boxed: Vec<Type>,
        instances: &HashMap<GenericParamId, Vec<Type>>,
        targets: &Targets,
        exposed: HashSet<Type>,
    ) -> Self {
        let mut groups: Vec<(Vec<Type>, Forms)> = Vec::new();
        for held in boxed {
            let mut forms = Forms::of(&held, instances, targets);
            let mut group = vec![held];
            let mut apart = Vec::new();
            for (others, other_forms) in groups {
                if forms.meet(&other_forms) {
                    group.extend(others);
                    forms.join(other_forms);
                } else {
                    apart.push((others, other_forms));
                }
            }
            apart.push((group, forms));
            groups = apart;
        }
        Self {
            groups: groups.into_iter().map(|(group, _)| group).collect(),
            exposed,
        }
    }

    /// Every type whose box is held as one that `asked` says is asked for its address, where a box
    /// held as that one is of a type `by_value` says the back end holds by value. A group of
    /// objects alone needs nothing, as each has an address itself, unless another crate may add to
    /// it: one of a type parameter it `exposes`.
    pub fn held_as(
        &self,
        asked: impl Fn(&Type) -> bool,
        by_value: impl Fn(&Type) -> bool,
    ) -> Vec<Type> {
        let open = |held: &Type| {
            matches!(held, Type::Parameter(_) | Type::Projection { .. }) && self.exposes(held)
        };
        self.groups
            .iter()
            .filter(|group| {
                group.iter().any(&asked) && group.iter().any(|held| by_value(held) || open(held))
            })
            .flatten()
            .cloned()
            .collect()
    }
}

/// What a boxed type stands for: itself, and what each step of instancing its parameters makes.
struct Forms {
    exact: HashSet<Type>,
    /// Those that may be types the crate does not name: a projection no impl settles, or a type
    /// that instances without end.
    open: Vec<Type>,
}

impl Forms {
    fn of(held: &Type, instances: &HashMap<GenericParamId, Vec<Type>>, targets: &Targets) -> Self {
        let mut forms = Forms {
            exact: HashSet::new(),
            open: Vec::new(),
        };
        let mut pending = vec![targets.resolved(held)];
        while let Some(ty) = pending.pop() {
            if !forms.exact.insert(ty.clone()) {
                continue;
            }
            if forms.exact.len() > MOST_INSTANCES {
                forms.open.push(held.clone());
                return forms;
            }
            let mut params = Vec::new();
            ty.collect_parameters(&mut params);
            if params.is_empty() && matches!(ty, Type::Projection { .. }) {
                forms.open.push(ty);
                continue;
            }
            for param in &params {
                for argument in instances.get(param).into_iter().flatten() {
                    let made = ty.with_parameters(&|id| (id == param).then(|| argument.clone()));
                    pending.push(targets.resolved(&made));
                }
            }
        }
        forms
    }

    fn meet(&self, other: &Forms) -> bool {
        let opened = |open: &[Type], exact: &HashSet<Type>| {
            open.iter()
                .any(|open| exact.iter().any(|form| meets(open, form)))
        };
        !self.exact.is_disjoint(&other.exact)
            || opened(&self.open, &other.exact)
            || opened(&other.open, &self.exact)
    }

    fn join(&mut self, other: Forms) {
        self.exact.extend(other.exact);
        self.open.extend(other.open);
    }
}

/// `argument` is an instance of `param`, unless it is the parameter itself.
fn instance(
    instances: &mut HashMap<GenericParamId, Vec<Type>>,
    param: &GenericParamId,
    argument: &Type,
) {
    if *argument == Type::Parameter(param.clone()) {
        return;
    }
    let known = instances.entry(param.clone()).or_default();
    if !known.contains(argument) {
        known.push(argument.clone());
    }
}

/// Hands `each` the types `item` lets another crate hold a value of: those a reachable function's
/// signature, a reachable trait's or an impl's names, and those of a type's fields, which another
/// crate's drop glue of the type lets go of.
fn exposed_types(item: &Item, each: &mut dyn FnMut(&Type)) {
    let mut signature = |function: &Function| {
        if function.reachable {
            for ty in function.parameter_types() {
                each(&ty);
            }
            each(&function.output);
        }
    };
    match item {
        Item::Function(function) => signature(function),
        Item::Impl(implementation) => {
            for function in &implementation.functions {
                signature(function);
            }
            for associated in &implementation.associated_types {
                each(&associated.ty);
            }
        }
        Item::Trait(trait_item) => {
            if trait_item.reachable {
                for method in &trait_item.methods {
                    for ty in method.params.iter().chain([&method.output]) {
                        each(ty);
                    }
                }
            }
        }
        Item::Adt(adt) => {
            for variant in adt.fields().into_iter().flat_map(|fields| &fields.variants) {
                for field in &variant.fields {
                    each(&field.ty);
                }
            }
        }
        Item::Constant(constant) => {
            if constant.reachable {
                each(&constant.ty);
            }
        }
        Item::TypeAlias(_) => {}
    }
}

/// The type parameters each thing `item` declares is instanced at, in the order its uses hand
/// them: an impl's or a trait's before those of its method's own.
fn declared(item: &Item, parameters: &mut HashMap<SymbolId, Vec<GenericParamId>>) {
    let within = |outer: &Generics, own: &Generics| -> Vec<GenericParamId> {
        type_parameters(outer)
            .into_iter()
            .chain(type_parameters(own))
            .collect()
    };
    match item {
        Item::Function(function) => {
            parameters.insert(function.symbol, type_parameters(&function.generics));
        }
        Item::Adt(adt) => {
            parameters.insert(adt.symbol, type_parameters(&adt.generics));
        }
        Item::Impl(implementation) => {
            parameters.insert(
                implementation.symbol,
                type_parameters(&implementation.generics),
            );
            for function in &implementation.functions {
                parameters.insert(
                    function.symbol,
                    within(&implementation.generics, &function.generics),
                );
            }
        }
        Item::Trait(trait_item) => {
            parameters.insert(trait_item.symbol, type_parameters(&trait_item.generics));
            for method in &trait_item.methods {
                parameters.insert(
                    method.symbol,
                    within(&trait_item.generics, &method.generics),
                );
            }
        }
        Item::Constant(_) | Item::TypeAlias(_) => {}
    }
}

/// The type parameters of its own that each method of a trait declares, with those the method of
/// each of the crate's impls declares in their place: a call through the trait hands the one what
/// the other takes.
fn met_methods(krate: &Crate) -> Result<Vec<(Vec<GenericParamId>, Vec<GenericParamId>)>, String> {
    let name = |symbol: SymbolId| krate.symbols.get(symbol).map(|symbol| &symbol.name);
    let mut met = Vec::new();
    let mut meet = |trait_item: &Trait, implementation: &Impl| {
        for method in &trait_item.methods {
            let written = implementation
                .functions
                .iter()
                .find(|function| name(function.symbol) == name(method.symbol));
            if let Some(written) = written {
                met.push((
                    type_parameters(&method.generics),
                    type_parameters(&written.generics),
                ));
            }
        }
    };
    let items = || krate.modules.iter().flat_map(|module| module.items.iter());
    for item in items() {
        let Item::Impl(implementation) = item else {
            continue;
        };
        let Some(TraitId::User(symbol)) = implementation
            .trait_ref
            .as_ref()
            .map(|trait_ref| trait_ref.trait_id)
        else {
            continue;
        };
        let own = items().find_map(|item| match item {
            Item::Trait(trait_item) if trait_item.symbol == symbol => Some(trait_item),
            Item::Trait(_)
            | Item::Function(_)
            | Item::Adt(_)
            | Item::Impl(_)
            | Item::Constant(_)
            | Item::TypeAlias(_) => None,
        });
        if let Some(trait_item) = own {
            meet(trait_item, implementation);
            continue;
        }
        let linked = krate
            .linked
            .iter()
            .find(|linked| linked.key == symbol.krate);
        if let Some(linked) = linked
            && let Some(Item::Trait(trait_item)) = linked.items.item(symbol)?
        {
            meet(trait_item, implementation);
        }
    }
    Ok(met)
}

/// What a walk of the crate finds: what its boxes hold, and the types each item is used at, each
/// once, in the order the crate names them.
#[derive(Default)]
struct Walk {
    boxed: Once<Type>,
    instanced: Once<(SymbolId, Vec<Type>)>,
}

/// Values in the order each was first met.
struct Once<Value> {
    ordered: Vec<Value>,
    met: HashSet<Value>,
}

impl<Value> Default for Once<Value> {
    fn default() -> Self {
        Self {
            ordered: Vec::new(),
            met: HashSet::new(),
        }
    }
}

impl<Value: Clone + Eq + std::hash::Hash> Once<Value> {
    fn insert(&mut self, value: Value) {
        if self.met.insert(value.clone()) {
            self.ordered.push(value);
        }
    }
}

impl Walk {
    fn used(&mut self, symbol: SymbolId, arguments: Vec<Type>) {
        if !arguments.is_empty() {
            self.instanced.insert((symbol, arguments));
        }
    }
}

impl References for Walk {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn ty(&mut self, ty: &Type) {
        match ty {
            Type::Std(StdType::Box, held) => {
                if let Some(held) = held.first() {
                    self.boxed.insert(held.clone());
                }
            }
            Type::Adt(symbol, arguments, _) => {
                self.used(*symbol, arguments.iter().cloned().collect());
            }
            Type::Projection { trait_ref, .. } => {
                if let TraitId::User(symbol) = trait_ref.trait_id {
                    let handed = std::iter::once(&trait_ref.self_ty).chain(trait_ref.types());
                    self.used(symbol, handed.cloned().collect());
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Std(..)
            | Type::TraitObject(_)
            | Type::Host(_) => {}
        }
    }

    fn call(&mut self, call: &Call) {
        match &call.item {
            CallItem::Function(symbol)
            | CallItem::TraitMethod {
                method: TraitMethodId::User(symbol),
                ..
            } => self.used(*symbol, call.type_arguments.clone()),
            CallItem::TraitMethod {
                method: TraitMethodId::Std(_),
                ..
            }
            | CallItem::Std(_)
            | CallItem::Host(_) => {}
        }
    }

    fn selected(&mut self, proof: &Proof, implementation: SymbolId) {
        self.used(implementation, proof.type_arguments.clone());
        if let TraitId::User(symbol) = proof.trait_ref.trait_id {
            let handed = std::iter::once(&proof.trait_ref.self_ty).chain(proof.trait_ref.types());
            self.used(symbol, handed.cloned().collect());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::BoxedAlike;
    use crate::generics::{GenericParamId, ParamOwner};
    use crate::places::instances::Targets;
    use crate::std_item::StdType;
    use crate::symbol::{CrateKey, SymbolId};
    use crate::types::{IntType, Type, Tys};

    fn parameter(index: u32) -> GenericParamId {
        GenericParamId {
            index,
            name: format!("P{index}"),
            is_self: false,
            owner: ParamOwner::Item(SymbolId {
                krate: CrateKey(1),
                index: 7,
            }),
        }
    }

    fn vector_of(element: Type) -> Type {
        Type::Std(StdType::Vec, Tys::new(vec![element]))
    }

    /// What is held as `needs` is, where every type but a parameter is one held by value.
    fn held_as(
        boxed: Vec<Type>,
        instances: Vec<(GenericParamId, Vec<Type>)>,
        needs: &Type,
    ) -> Vec<Type> {
        let instances: HashMap<_, _> = instances.into_iter().collect();
        BoxedAlike::grouped(boxed, &instances, &Targets::default(), HashSet::new()).held_as(
            |held| held == needs,
            |held| !matches!(held, Type::Parameter(_)),
        )
    }

    #[test]
    fn every_box_a_value_passes_through_is_held_alike() {
        let (reader, taker) = (parameter(0), parameter(1));
        let byte = Type::Int(IntType::U8);
        let held = held_as(
            vec![
                Type::Parameter(reader.clone()),
                Type::Parameter(taker.clone()),
                byte.clone(),
                Type::Bool,
            ],
            vec![
                (reader.clone(), vec![byte.clone()]),
                (taker.clone(), vec![byte.clone()]),
            ],
            &Type::Parameter(reader.clone()),
        );
        assert_eq!(held.len(), 3);
        assert!(held.contains(&byte));
        assert!(held.contains(&Type::Parameter(taker)));
        assert!(!held.contains(&Type::Bool));
    }

    #[test]
    fn a_group_of_objects_alone_is_held_as_the_objects() {
        let reader = Type::Parameter(parameter(0));
        let instances = HashMap::from([(parameter(0), vec![Type::Bool])]);
        let group = || vec![reader.clone(), Type::Bool];
        let held = |exposed: HashSet<Type>| {
            BoxedAlike::grouped(group(), &instances, &Targets::default(), exposed)
                .held_as(|held| *held == reader, |_| false)
        };
        assert!(held(HashSet::new()).is_empty());
        // Another crate may instance a parameter it is handed at a type held by value.
        assert_eq!(held(HashSet::from([reader.clone()])).len(), 2);
    }

    #[test]
    fn a_parameter_handed_on_inside_a_type_is_held_as_what_it_is_handed_on_as() {
        let (caller, callee) = (parameter(0), parameter(1));
        let handed = vector_of(Type::Parameter(caller.clone()));
        let held = held_as(
            vec![handed.clone(), Type::Parameter(callee.clone())],
            vec![(callee.clone(), vec![handed.clone()])],
            &Type::Parameter(callee),
        );
        assert!(held.contains(&handed));
    }

    #[test]
    fn a_type_that_instances_without_end_is_held_as_what_it_may_be() {
        let own = parameter(0);
        let growing = vector_of(Type::Parameter(own.clone()));
        let made = vector_of(Type::Bool);
        let held = held_as(
            vec![growing.clone(), made.clone()],
            vec![(own, vec![growing.clone()])],
            &growing,
        );
        assert!(held.contains(&made));
    }
}
