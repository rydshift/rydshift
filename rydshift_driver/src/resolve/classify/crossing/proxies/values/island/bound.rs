//! The types a call that gives the program island values binds, for the methods of no value the
//! program calls on them: of the family's island values, and of each sibling's, whose values
//! reach the program inside the family's, as a serializer's keys in the pairs it collects. How an
//! adapter gives the program one, and what the island's types of one meet.

use rustc_middle::ty::print::PrintTraitRefExt;
use rydshift_ir::island::shim::values::{table, wire_path};

use super::super::super::bound_lifetimes_named;
use super::super::super::slots::lifetime_name;
use super::super::{Associated, key_of, mention_name};
use super::{VALUE, Writer};

impl<'tcx> Writer<'_, 'tcx> {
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

    /// The function of the table of the island value at `place` that gives the program a value of
    /// the island's whole, for what an adapter gives: where nothing but the value and the types of
    /// the program's it names say what its functions are. Each of those is a proxy of the call
    /// that gives it, whose slot's implementations the table keeps.
    pub(super) fn given_whole(&self, place: usize, sized: bool) -> String {
        let family = self.family;
        if place != 0 || !sized || !family.siblings.is_empty() {
            return String::new();
        }
        let name = self.name(place);
        let wire = wire_path();
        let mentioned: Vec<String> = (0..family.mentioned.len()).map(mention_name).collect();
        let declared: Vec<String> = (0..family.lifetimes.len())
            .map(lifetime_name)
            .chain(mentioned.iter().cloned())
            .collect();
        let generics = if declared.is_empty() {
            String::new()
        } else {
            format!("<{}>", declared.join(", "))
        };
        let phantom = if declared.is_empty() {
            ""
        } else {
            ", crate::__rydshift_extern_core::marker::PhantomData"
        };
        let types = if mentioned.is_empty() {
            String::new()
        } else {
            let entries: Vec<String> = mentioned
                .iter()
                .map(|mention| format!("<{mention} as {wire}::proxy::Proxy>::types()"))
                .collect();
            format!("[{}]", entries.join(", "))
        };
        let bounds: Vec<String> = self
            .bounds(place)
            .into_iter()
            .chain(
                mentioned
                    .iter()
                    .map(|mention| format!("{mention}: {wire}::proxy::Proxy")),
            )
            .collect();
        let made_at: String = mentioned
            .iter()
            .map(|mention| format!(", {mention}"))
            .collect();
        format!(
            "pub fn given<{VALUE}{made_at}>(value: {VALUE}) -> {name}{generics} where {bounds} {{ {name}({wire}::island_values::give(value, Self::of::<{VALUE}{made_at}>({types})){phantom}) }} ",
            bounds = bounds.join(", "),
        )
    }

    /// The bounds the island's type meets as the island value at `place` and each island value
    /// of its associated types, each as a `where` clause writes it.
    pub(super) fn bounds(&self, place: usize) -> Vec<String> {
        let tcx = self.tcx;
        let Some(at) = self.family.nodes.get(place) else {
            return Vec::new();
        };
        // The nodes the table writes the bounds of: its own and those below it, and each one an
        // associated type its bounds fix is, with those below it, as `Iterator::Item` is
        // `IntoIterator::Item`, whose bounds a value the table makes of an item needs.
        let roots: Vec<&[Associated<'tcx>]> = std::iter::once(at.path.as_slice())
            .chain(self.family.nodes.iter().filter_map(|node| {
                let fixed = at.fixed.values().any(|fixed| {
                    key_of(tcx, *fixed).is_some() && key_of(tcx, *fixed) == key_of(tcx, node.ty)
                });
                (fixed && !node.path.starts_with(&at.path) && self.names(place, node.ty))
                    .then_some(node.path.as_slice())
            }))
            .collect();
        let mut bounds = Vec::new();
        for node in &self.family.nodes {
            if !roots.iter().any(|root| node.path.starts_with(root)) {
                continue;
            }
            let subject = self.relative(place, node.ty);
            let mut traits: Vec<String> = Vec::new();
            for bounded in &node.traits {
                // A bound for every lifetime names each, as the program's impl does.
                let (bound, trait_ref) =
                    bound_lifetimes_named(tcx, *bounded).unwrap_or_else(|| {
                        (
                            Vec::new(),
                            tcx.instantiate_bound_regions_with_erased(*bounded),
                        )
                    });
                let mut written = self.relative(place, trait_ref.print_only_trait_path());
                for (associated, fixed) in &node.fixed {
                    // What an associated type is fixed to through a type the family does not
                    // hold, as `Serializer::SerializeSeq`'s `Error` is `Self::Error`, has no name
                    // in its tables, which name it from the island's type alone.
                    if associated.of(tcx, trait_ref)
                        && self.names(place, *fixed)
                        && !self.is_own(place, associated, *fixed)
                    {
                        let constraint = format!(
                            "{} = {}",
                            tcx.item_name(associated.item),
                            self.relative(place, *fixed)
                        );
                        written = match written.strip_suffix('>') {
                            Some(open) => format!("{open}, {constraint}>"),
                            None => format!("{written}<{constraint}>"),
                        };
                    }
                }
                traits.push(if bound.is_empty() {
                    written
                } else {
                    format!("for<{}> {written}", bound.join(", "))
                });
            }
            if node.ty == at.ty && !at.sized {
                traits.push("?Sized".to_owned());
            }
            if !traits.is_empty() {
                bounds.push(format!("{subject}: {}", traits.join(" + ")));
            }
        }
        // Each slot type's proxy meets what the function whose call gave the island value asks
        // of it.
        for (index, asked) in self.family.mention_bounds.iter().enumerate() {
            let traits: Vec<String> = asked
                .iter()
                .map(|trait_ref| self.relative(place, trait_ref.print_only_trait_path()))
                .collect();
            if let (Some(name), false) = (self.naming.mentioned.get(index), traits.is_empty()) {
                bounds.push(format!("{name}: {}", traits.join(" + ")));
            }
        }
        // Each sibling's island type meets what its family's bounds ask of it.
        for index in 0..self.family.siblings.len() {
            if let Some(sibling) = self.sibling(index) {
                bounds.extend(sibling.bounds(0));
            }
        }
        bounds
    }
}
