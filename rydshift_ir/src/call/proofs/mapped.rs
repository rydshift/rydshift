//! A proof with the types it names replaced, each proof it shares mapped once.

use rustc_hash::FxHashMap;

use super::super::{Proof, ProofNode, ProofSource};
use crate::types::Type;

impl Proof {
    /// The proof with each type it names, and each its nested proofs name, as `replace` makes it.
    pub fn map_types(&self, replace: &impl Fn(&Type) -> Type) -> Self {
        self.mapped(replace, &mut FxHashMap::default())
    }

    /// `map_types` remembering what each proof it met became: a proof met again inside others is
    /// the same proof, so mapping it each time would grow with the power of how deep it nests.
    fn mapped(&self, replace: &impl Fn(&Type) -> Type, done: &mut FxHashMap<usize, Proof>) -> Self {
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
                constants,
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
                constants: constants.clone(),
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
            const_arguments: self.const_arguments.clone(),
            members: self.members.clone(),
            objects: self.objects.clone(),
            overflow: self.overflow,
            layouts: self.layouts,
            elements: self.elements.clone(),
            eq: self.eq,
            trusted: self.trusted,
            object_copy: self.object_copy.clone(),
            recurrence: self.recurrence,
        });
        done.insert(self.place(), mapped.clone());
        mapped
    }
}
