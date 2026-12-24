//! What a crate is read for: its modules with those of the crates it links, its island
//! instances, its computed constants and layouts, and the crates it links taken out and put back.

use crate::call::{ComputedKey, TypeIdentity};
use crate::island::home::{Island, Reached};
use crate::item::{Code, Item};
use crate::layout::{self, Layouts};
use crate::link;
use crate::symbol::{CrateKey, SymbolId};
use crate::{ComputedConst, Crate, Linked, LinkedLocations, Module};

impl Crate {
    /// The modules of the crates the crate links, then its own, each linked crate read whole
    /// the first time (`link::LinkedItems::load`).
    pub fn all_modules(&self) -> Result<impl Iterator<Item = &Module>, String> {
        let linked = self
            .linked
            .iter()
            .map(|linked| linked.items.load())
            .collect::<Result<Vec<_>, _>>()?;
        Ok(linked.into_iter().flatten().chain(&self.modules))
    }

    /// Its generic island functions reached through an export for each instance it makes, with
    /// those.
    pub fn island_instances(&self) -> Vec<(SymbolId, Vec<TypeIdentity>)> {
        self.modules
            .iter()
            .flat_map(|module| &module.items)
            .flat_map(Item::functions)
            .filter_map(|function| match &function.code {
                Code::Island(Island {
                    reached: Reached::Instances(instances),
                    ..
                }) => Some((
                    function.symbol,
                    instances
                        .each
                        .iter()
                        .map(|instance| instance.identity)
                        .collect(),
                )),
                Code::Island(_) | Code::Body { .. } | Code::Declared { .. } => None,
            })
            .collect()
    }

    /// The computed constant with this key: the crate's own, or one of a crate it links, which is
    /// read only where the crate has none.
    pub fn computed_constant(&self, key: &ComputedKey) -> Result<Option<&ComputedConst>, String> {
        let own = self
            .modules
            .iter()
            .flat_map(|module| &module.computed)
            .find(|computed| computed.key == *key);
        if own.is_some() {
            return Ok(own);
        }
        Ok(self
            .all_modules()?
            .flat_map(|module| &module.computed)
            .find(|computed| computed.key == *key))
    }

    /// The crate `key` links, when it is not the crate itself.
    pub fn linked_crate(&self, key: CrateKey) -> Option<&Linked> {
        self.linked.iter().find(|linked| linked.key == key)
    }

    /// The layouts the items of the crate `key`, this one or one it links, need and hand on.
    pub fn layouts_of(&self, key: CrateKey) -> Option<&Layouts> {
        if key == self.key {
            return Some(&self.layouts);
        }
        self.linked_crate(key).map(|linked| &linked.layouts)
    }

    /// The layout the site `site` hands first, where it is known where the code is generated.
    pub fn known_layout(&self, site: layout::LayoutSite) -> Option<&layout::TypeLayout> {
        match self.layouts_of(site.krate)?.site(site.index)?.first()? {
            layout::ArgumentLayout::Known(known) => Some(known),
            layout::ArgumentLayout::Need(_)
            | layout::ArgumentLayout::Requirement(_)
            | layout::ArgumentLayout::Composed(_)
            | layout::ArgumentLayout::Tabled(_)
            | layout::ArgumentLayout::Framed { .. }
            | layout::ArgumentLayout::Unknown
            | layout::ArgumentLayout::Unread => None,
        }
    }

    /// Takes the crates it links out of the crate, with their items, and gives their keys in the
    /// order it links them: what crosses to a back end in another process, which reads them from
    /// where each was kept (`relink`).
    pub fn unlink(&mut self) -> Vec<CrateKey> {
        self.symbols.retain_own();
        std::mem::take(&mut self.linked)
            .into_iter()
            .map(|linked| linked.key)
            .collect()
    }

    /// Links the crates `keys`, in their order, from where each was kept in `links`, as the
    /// session that resolved the crate linked them.
    pub fn relink(&mut self, links: &std::path::Path, keys: &[CrateKey]) -> Result<(), String> {
        for key in keys {
            let library = link::read_library(links, *key)?.ok_or_else(|| {
                format!(
                    "rydshift: the IR of the crate {:016x}, which a crate links, was not kept",
                    key.0
                )
            })?;
            let parts = library.into_linked()?;
            // A back end names the items of a crate it links by all of them.
            parts.linked.items.load()?;
            self.symbols.link(parts.linked.key, parts.symbols);
            self.linked.push(parts.linked);
        }
        Ok(())
    }

    /// Takes where the spans of the crates it links are out of the crate, before a back end
    /// generates it: a back end reports a `SpanId`, and the driver says where it is.
    pub fn take_linked_locations(&mut self) -> LinkedLocations {
        LinkedLocations(
            self.linked
                .iter_mut()
                .map(|linked| (linked.key, std::mem::take(&mut linked.spans)))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::capacity::{CapacityReads, StringCapacity};
    use crate::decisions::{Chosen, Decided, Decisions};
    use crate::operator::Overflow;
    use crate::places::Addressed;
    use crate::symbol::{CrateKey, SymbolTable};
    use crate::translation::{Bounds, Panics};
    use crate::types::Type;
    use crate::{Crate, CrateKind, Origin, Program, TableGroup, TargetFamily};

    fn empty(addressed: Addressed) -> Crate {
        let key = CrateKey(1);
        Crate {
            name: "empty".to_owned(),
            key,
            source_files: Vec::new(),
            std_source: None,
            payload_identities: None,
            composed_identities: Vec::new(),
            origin: Origin::Package { published: None },
            island: crate::island::home::IslandHome::None,
            island_payloads: Vec::new(),
            island_proofs: Vec::new(),
            island_objects: Vec::new(),
            kind: CrateKind::Library,
            decisions: Decisions::new(
                Decided {
                    overflow: Overflow::Checked,
                    bounds: Bounds::Checked,
                    chosen: Chosen::default(),
                },
                Vec::new(),
            ),
            program: Program {
                panics: Panics::Throw,
                chosen: Chosen::default(),
                string_capacity: StringCapacity::Unobserved,
            },
            integer_sites: Vec::new(),
            target_family: TargetFamily::Other,
            table_group: TableGroup::Generic,
            modules: Vec::new(),
            capacity: CapacityReads::default(),
            held: crate::held::HeldItems::default(),
            linked: Vec::new(),
            addressed,
            symbols: SymbolTable::new(key),
            layouts: crate::layout::Layouts::default(),
            crossing_closures: Vec::new(),
            plain_values: Vec::new(),
            closure_instances: Vec::new(),
            value_instances: Vec::new(),
            linked_closure_instances: Vec::new(),
            linked_value_instances: Vec::new(),
        }
    }

    #[test]
    fn a_crate_crosses_to_a_back_end_with_what_the_program_addresses() -> Result<(), String> {
        let addressed = Addressed::default()
            .grown(vec![Type::Str], vec![Type::Bool])
            .unwrap_or_default()
            .with_cells(vec![Type::Char]);
        let bytes =
            crate::wire::to_vec(&empty(addressed.clone())).map_err(|error| error.to_string())?;
        let crossed: Crate = crate::wire::from_slice(&bytes).map_err(|error| error.to_string())?;
        assert_eq!(crossed.addressed, addressed);
        Ok(())
    }
}
