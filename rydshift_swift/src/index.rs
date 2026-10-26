//! What a crate's items are, by their ids: what code that names one needs of it.

use std::collections::BTreeMap;

use rydshift_ir::symbol::{CrateKey, ModuleId, SymbolId};
use rydshift_ir::{Crate, Module};

use crate::paths;

pub(crate) struct CrateIndex<'ir> {
    own: CrateKey,
    modules: BTreeMap<ModuleId, &'ir Module>,
    /// The Swift module of each crate the crate links, by its key.
    crates: BTreeMap<CrateKey, &'ir str>,
}

impl<'ir> CrateIndex<'ir> {
    pub(crate) fn of(krate: &'ir Crate) -> Self {
        CrateIndex {
            own: krate.key,
            modules: krate
                .all_modules()
                .map(|module| (module.id, module))
                .collect(),
            crates: krate
                .linked
                .iter()
                .map(|linked| (linked.key, linked.name.as_str()))
                .collect(),
        }
    }

    /// The Swift path of the item `symbol` names, from the module `krate` is generated in: its
    /// namespace and its name, and for another crate's, that crate's Swift module first.
    pub(crate) fn path(&self, krate: &Crate, symbol: SymbolId) -> Option<Vec<String>> {
        let declared = krate.symbols.get(symbol)?;
        let module = self.modules.get(&declared.module)?;
        let mut path = Vec::new();
        if symbol.krate != self.own {
            path.push((*self.crates.get(&symbol.krate)?).to_owned());
        }
        path.extend(paths::namespace(module));
        path.push(declared.name.clone());
        Some(path)
    }
}
