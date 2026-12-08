//! Declarations addressed by their IR identities.

use std::collections::HashMap;

use rydshift_ir::Module;
use rydshift_ir::adt::Adt;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::{Function, Impl, Item, Trait};
use rydshift_ir::symbol::{ModuleId, SymbolId};
use rydshift_ir::types::Type;

pub(super) struct FunctionDeclaration<'ir> {
    pub function: &'ir Function,
    pub parent_generics: Option<&'ir Generics>,
}

pub(super) struct CrateIndex<'ir> {
    items: HashMap<SymbolId, &'ir Item>,
    modules: HashMap<ModuleId, &'ir Module>,
    implementations: HashMap<(TraitId, SymbolId), &'ir Impl>,
    trait_implementations: HashMap<TraitId, Vec<&'ir Impl>>,
}

impl<'ir> CrateIndex<'ir> {
    /// The index of `modules`, the crate's and those of the crates it links.
    pub fn of(modules: &[&'ir Module]) -> Self {
        let mut index = Self {
            items: HashMap::new(),
            modules: HashMap::new(),
            implementations: HashMap::new(),
            trait_implementations: HashMap::new(),
        };
        for module in modules.iter().copied() {
            index.modules.insert(module.id, module);
            for item in &module.items {
                index.insert_item(item);
            }
        }
        index
    }

    pub fn adt(&self, symbol: SymbolId) -> Option<&'ir Adt> {
        match self.items.get(&symbol).copied() {
            Some(Item::Adt(adt)) => Some(adt),
            Some(
                Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Function(_)
                | Item::Trait(_)
                | Item::Impl(_),
            )
            | None => None,
        }
    }

    /// Every trait of the crate's and of the crates it links.
    pub fn traits(&self) -> impl Iterator<Item = &'ir Trait> + '_ {
        self.items.values().filter_map(|item| match *item {
            Item::Trait(trait_item) => Some(trait_item),
            Item::Adt(_)
            | Item::TypeAlias(_)
            | Item::Constant(_)
            | Item::Function(_)
            | Item::Impl(_) => None,
        })
    }

    pub fn user_trait(&self, trait_id: TraitId) -> Option<&'ir Trait> {
        let TraitId::User(symbol) = trait_id else {
            return None;
        };
        match self.items.get(&symbol).copied() {
            Some(Item::Trait(trait_item)) => Some(trait_item),
            Some(
                Item::Adt(_)
                | Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Function(_)
                | Item::Impl(_),
            )
            | None => None,
        }
    }

    pub fn function(&self, symbol: SymbolId) -> Option<FunctionDeclaration<'ir>> {
        let item = self.items.get(&symbol).copied()?;
        let function = item.function(symbol)?;
        let parent_generics = match item {
            Item::Impl(implementation) => Some(&implementation.generics),
            Item::Trait(trait_item) => Some(&trait_item.generics),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Function(_) => None,
        };
        Some(FunctionDeclaration {
            function,
            parent_generics,
        })
    }

    /// The item that declares `symbol`: the item itself, or the impl or the trait of one of its
    /// members.
    pub fn item_of(&self, symbol: SymbolId) -> Option<&'ir Item> {
        self.items.get(&symbol).copied()
    }

    /// The impl that declares `symbol`: the impl itself, or one of its functions.
    pub fn implementation_of(&self, symbol: SymbolId) -> Option<&'ir Impl> {
        match self.items.get(&symbol).copied() {
            Some(Item::Impl(implementation)) => Some(implementation),
            Some(
                Item::Adt(_)
                | Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Function(_)
                | Item::Trait(_),
            )
            | None => None,
        }
    }

    pub fn module(&self, id: ModuleId) -> Option<&'ir Module> {
        self.modules.get(&id).copied()
    }

    pub fn implementation(&self, trait_id: TraitId, host: SymbolId) -> Option<&'ir Impl> {
        self.implementations.get(&(trait_id, host)).copied()
    }

    /// Every impl of `trait_id` the crate and the crates it links declare, blanket ones too.
    pub fn implementations_of(&self, trait_id: TraitId) -> &[&'ir Impl] {
        self.trait_implementations
            .get(&trait_id)
            .map_or(&[], Vec::as_slice)
    }

    fn insert_item(&mut self, item: &'ir Item) {
        match item {
            Item::Adt(adt) => {
                self.items.insert(adt.symbol, item);
            }
            Item::TypeAlias(alias) => {
                self.items.insert(alias.symbol, item);
            }
            Item::Constant(constant) => {
                self.items.insert(constant.symbol, item);
            }
            Item::Function(function) => {
                self.items.insert(function.symbol, item);
            }
            Item::Trait(trait_item) => {
                self.items.insert(trait_item.symbol, item);
                for method in &trait_item.methods {
                    self.items.insert(method.symbol, item);
                    if let Some(default) = &method.default {
                        self.items.insert(default.symbol, item);
                    }
                }
                for constant in &trait_item.associated_constants {
                    self.items.insert(constant.symbol, item);
                    if let Some(default) = &constant.default {
                        self.items.insert(default.symbol, item);
                    }
                }
            }
            Item::Impl(implementation) => {
                self.items.insert(implementation.symbol, item);
                for function in &implementation.functions {
                    self.items.insert(function.symbol, item);
                }
                for constant in &implementation.associated_constants {
                    self.items.insert(constant.symbol, item);
                }
                if let Some(trait_ref) = &implementation.trait_ref {
                    self.trait_implementations
                        .entry(trait_ref.trait_id)
                        .or_default()
                        .push(implementation);
                }
                if let (Some(trait_ref), Type::Adt(host, _, _)) = (
                    implementation.trait_ref.as_ref(),
                    implementation.self_ty.peel_references(),
                ) {
                    self.implementations
                        .entry((trait_ref.trait_id, *host))
                        .or_insert(implementation);
                }
            }
        }
    }
}
