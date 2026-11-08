//! Collision-free associated-type names for a trait protocol's type parameters.

use std::collections::BTreeSet;

use rydshift_ir::generics::{GenericParamId, GenericParamKind};
use rydshift_ir::item::Trait;

use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::types::parameter;
use crate::witnesses::associated::{associated_bound_member, bound_member};

impl SwiftCodegen<'_> {
    /// Names for trait type parameters that do not hide any generated associated member.
    pub(crate) fn trait_parameter_renames(
        &self,
        trait_item: &Trait,
    ) -> Vec<(GenericParamId, String)> {
        let mut occupied = BTreeSet::from([VALUE.to_owned()]);
        for declaration in &trait_item.associated_types {
            if let Some(name) = self.associated_name(&declaration.id) {
                occupied.insert(name.clone());
                for position in 0..declaration.bounds.len() {
                    occupied.insert(associated_bound_member(&name, position));
                }
            }
        }
        for position in 0..trait_item.generics.bounds.len() {
            occupied.insert(bound_member(position));
        }
        let parameters: Vec<_> = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .collect();
        let mut available = occupied.clone();
        available.extend(parameters.iter().map(|param| parameter(&param.id)));
        let mut renamed = Vec::new();
        for param in parameters {
            let original = parameter(&param.id);
            if !occupied.contains(&original) {
                occupied.insert(original);
                continue;
            }
            let mut suffix = 0usize;
            let name = loop {
                let candidate = format!("_TraitParam{}_{}", param.id.index, suffix);
                if available.insert(candidate.clone()) {
                    break candidate;
                }
                suffix = suffix.saturating_add(1);
            };
            occupied.insert(name.clone());
            renamed.push((param.id.clone(), name));
        }
        renamed
    }

    /// The associated-type name the protocol of `trait_item` gives `param`.
    pub(crate) fn trait_parameter_name(
        &self,
        trait_item: &Trait,
        param: &GenericParamId,
    ) -> String {
        self.trait_parameter_renames(trait_item)
            .into_iter()
            .find(|(known, _)| known == param)
            .map(|(_, name)| name)
            .unwrap_or_else(|| parameter(param))
    }
}
