//! The types a call that gives the program island values binds, for the methods of no value the
//! program calls on them: of the family's island values, and of each sibling's, whose values
//! reach the program inside the family's, as a serializer's keys in the pairs it collects.

use rydshift_ir::island::shim::values::{table, wire_path};

use super::Writer;

impl Writer<'_, '_> {
    /// Each name and type entry the binding of the island value at `place` binds, written in its
    /// table's `bind`: of each island value below it, and of each sibling's, that `typed` says
    /// has a method of no value, by its family's name and its place.
    pub(super) fn bound(&self, place: usize, typed: &dyn Fn(&str, usize) -> bool) -> Vec<String> {
        let wire = wire_path();
        let Some(node) = self.family.nodes.get(place) else {
            return Vec::new();
        };
        let made_at = self.naming.made_at();
        let types = self.types();
        let mut bound: Vec<String> = self
            .family
            .nodes
            .iter()
            .enumerate()
            .filter(|(at, held)| held.path.starts_with(&node.path) && typed(self.family.root(), *at))
            .map(|(_, held)| {
                let ty = self.relative(place, held.ty);
                let held_table = table(&held.name);
                format!(
                    "(\"{}\", {wire}::island_values::type_entry::<{held_table}{}, {ty}>({held_table}::of::<{ty}{made_at}>({types})))",
                    held.name, self.lifetimes
                )
            })
            .collect();
        for (index, sibling) in self.family.siblings.iter().enumerate() {
            for (at, held) in sibling.family.nodes.iter().enumerate() {
                if !typed(sibling.family.root(), at) {
                    continue;
                }
                if let Some(valued) = self.sibling_valued(index, at) {
                    bound.push(format!(
                        "(\"{}\", {wire}::island_values::type_entry::<{}, {}>({}))",
                        held.name,
                        valued.table,
                        valued.island,
                        valued.of()
                    ));
                }
            }
        }
        bound
    }
}
