//! A proof with the types it names replaced, each proof it shares mapped once.

use std::collections::HashMap;

use super::super::{Proof, ProofNode, ProofSource};
use crate::types::Type;

impl Proof {
    /// The proof with each type it names, and each its nested proofs name, as `replace` makes it.
    pub fn map_types(&self, replace: &impl Fn(&Type) -> Type) -> Self {
        self.mapped(replace, &mut HashMap::new())
    }

    /// `map_types` remembering what each proof it met became: a proof met again inside others is
    /// the same proof, so mapping it each time would grow with the power of how deep it nests.
    fn mapped(&self, replace: &impl Fn(&Type) -> Type, done: &mut HashMap<usize, Proof>) -> Self {
        if let Some(mapped) = done.get(&self.place()) {
            return mapped.clone();
        }
        let source = match &self.source {
            ProofSource::AssociatedTypeBound {
                source,
                associated,
                bound_index,
                supertraits,
                own,
                layouts,
            } => ProofSource::AssociatedTypeBound {
                source: Box::new(source.mapped(replace, done)),
                associated: associated.clone(),
                bound_index: *bound_index,
                supertraits: supertraits.clone(),
                own: own
                    .iter()
                    .map(|proof| proof.as_ref().map(|proof| proof.mapped(replace, done)))
                    .collect(),
                layouts: *layouts,
            },
            other @ (ProofSource::Local(_)
            | ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::Platform
            | ProofSource::EnclosingBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::OpaqueZip) => other.clone(),
        };
        let mapped = Self::new(ProofNode {
            trait_ref: self.trait_ref.map_types(replace),
            declared_trait_ref: self
                .declared_trait_ref
                .as_ref()
                .map(|declared| Box::new(declared.map_types(replace))),
            source,
            type_arguments: self.type_arguments.iter().map(replace).collect(),
            nested: self
                .nested
                .iter()
                .map(|proof| proof.mapped(replace, done))
                .collect(),
            supertraits: self
                .supertraits
                .iter()
                .map(|proof| proof.mapped(replace, done))
                .collect(),
            asserted: self
                .asserted
                .as_ref()
                .map(|asserted| Box::new(asserted.mapped(replace, done))),
            ..(**self).clone()
        });
        done.insert(self.place(), mapped.clone());
        mapped
    }
}
