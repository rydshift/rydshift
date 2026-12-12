//! A linked crate's items, each read where a session names it, as rustc reads a dependency's
//! metadata: the library's file says where each item's record is and which symbols it declares,
//! and the record is decoded the first time one of them is named, with the types and proofs it
//! holds taken from the library's pool as they are met (`crate::shared`). A back end, which names
//! the items of the crates it links by all of them, reads them all at once (`LinkedItems::load`).

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use rustc_hash::FxHashMap;

use crate::item::Item;
use crate::link::{PortableNeed, PortableType};
use crate::reexport::Reexports;
use crate::shared::{PoolReader, RecordPlace};
use crate::symbol::{ModuleId, SymbolId};
use crate::{ComputedConst, Module};

/// A module of a library as its file holds it: its items, and the constants its generic code
/// computes, by where their records are.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct ModuleEntry {
    pub id: ModuleId,
    pub path: Vec<String>,
    pub items: Vec<ItemEntry>,
    pub computed: RecordPlace,
    pub reexports: Reexports,
}

/// An item of a library: where its record is, and the symbols it declares, its own and its
/// members', by which a session names it.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct ItemEntry {
    pub symbols: Vec<SymbolId>,
    pub place: RecordPlace,
}

/// What the crates that call an item of a library read of it beside the item: the types it needs
/// the layouts of, those each call of it hands the layouts of where it is a trait's method, and
/// those it is handed the message codecs of.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default)]
pub struct Extras {
    pub needs: Vec<PortableNeed>,
    pub requirements: Vec<PortableNeed>,
    pub codec_needs: Vec<PortableType>,
}

/// A linked crate's items.
pub struct LinkedItems {
    reader: Rc<PoolReader>,
    modules: Vec<ModuleEntry>,
    /// The module and the place among its items of the item each symbol is declared by.
    declared: FxHashMap<SymbolId, (usize, usize)>,
    /// Each item read so far, by its module and its place among the module's items.
    read: Vec<Vec<OnceCell<Box<Item>>>>,
    extras: FxHashMap<SymbolId, RecordPlace>,
    read_extras: RefCell<FxHashMap<SymbolId, Rc<Extras>>>,
    /// Every module with every item, once a back end reads them all.
    loaded: OnceCell<Vec<Module>>,
}

impl std::fmt::Debug for LinkedItems {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LinkedItems")
            .field("modules", &self.modules.len())
            .finish_non_exhaustive()
    }
}

impl LinkedItems {
    pub(crate) fn new(
        reader: Rc<PoolReader>,
        modules: Vec<ModuleEntry>,
        extras: Vec<(SymbolId, RecordPlace)>,
    ) -> Self {
        let mut declared = FxHashMap::default();
        for (module_index, module) in modules.iter().enumerate() {
            for (item_index, item) in module.items.iter().enumerate() {
                for symbol in &item.symbols {
                    declared
                        .entry(*symbol)
                        .or_insert((module_index, item_index));
                }
            }
        }
        let read = modules
            .iter()
            .map(|module| module.items.iter().map(|_| OnceCell::new()).collect())
            .collect();
        Self {
            reader,
            modules,
            declared,
            read,
            extras: extras.into_iter().collect(),
            read_extras: RefCell::new(FxHashMap::default()),
            loaded: OnceCell::new(),
        }
    }

    /// The item that declares `symbol`: the item itself, or the impl or the trait of one of its
    /// members. None where the crate declares no such item.
    pub fn item(&self, symbol: SymbolId) -> Result<Option<&Item>, String> {
        let Some((module, place)) = self.declared.get(&symbol).copied() else {
            return Ok(None);
        };
        let (Some(cell), Some(entry)) = (
            self.read.get(module).and_then(|items| items.get(place)),
            self.modules
                .get(module)
                .and_then(|entries| entries.items.get(place)),
        ) else {
            return Ok(None);
        };
        if cell.get().is_none() {
            let item: Box<Item> = PoolReader::read(&self.reader, entry.place)?;
            if cell.set(item).is_err() {
                return Err("an item of a linked crate was read inside its own reading".to_string());
            }
        }
        Ok(cell.get().map(Box::as_ref))
    }

    /// What the crates that call `symbol` read of it beside the item.
    pub fn extras(&self, symbol: SymbolId) -> Result<Option<Rc<Extras>>, String> {
        if let Some(read) = self.read_extras.borrow().get(&symbol) {
            return Ok(Some(Rc::clone(read)));
        }
        let Some(place) = self.extras.get(&symbol).copied() else {
            return Ok(None);
        };
        let extras: Rc<Extras> = Rc::new(PoolReader::read(&self.reader, place)?);
        self.read_extras
            .borrow_mut()
            .insert(symbol, Rc::clone(&extras));
        Ok(Some(extras))
    }

    /// Every module of the crate, with every item: read the first time it is asked for.
    pub fn load(&self) -> Result<&[Module], String> {
        if let Some(loaded) = self.loaded.get() {
            return Ok(loaded);
        }
        let mut modules = Vec::with_capacity(self.modules.len());
        for entry in &self.modules {
            let mut items = Vec::with_capacity(entry.items.len());
            for item in &entry.items {
                items.push(PoolReader::read::<Item>(&self.reader, item.place)?);
            }
            let computed: Vec<ComputedConst> = PoolReader::read(&self.reader, entry.computed)?;
            modules.push(Module {
                id: entry.id,
                path: entry.path.clone(),
                items,
                computed,
                reexports: entry.reexports.clone(),
            });
        }
        if self.loaded.set(modules).is_err() {
            return Err("a linked crate was read whole inside its own reading".to_string());
        }
        self.loaded
            .get()
            .map(Vec::as_slice)
            .ok_or_else(|| "a linked crate read whole was lost".to_string())
    }

    /// Every module of the crate, with every item, to change them: read first where they were
    /// not.
    pub fn load_mut(&mut self) -> Result<&mut [Module], String> {
        self.load()?;
        self.loaded
            .get_mut()
            .map(Vec::as_mut_slice)
            .ok_or_else(|| "a linked crate read whole was lost".to_string())
    }

    /// Every module of the crate, with every item, taken out of it.
    pub fn into_modules(mut self) -> Result<Vec<Module>, String> {
        self.load()?;
        self.loaded
            .take()
            .ok_or_else(|| "a linked crate read whole was lost".to_string())
    }

    /// The modules of the crate, without their items.
    pub fn module_ids(&self) -> impl Iterator<Item = ModuleId> + '_ {
        self.modules.iter().map(|module| module.id)
    }
}
