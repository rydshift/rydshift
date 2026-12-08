//! The object of the types a proof proves, which an argument for a type parameter of a callee's
//! nested types is written from.

use rydshift_ir::call::{Proof, ProofSource, Recurrence};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Impl;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::calls::instantiate::instantiate_type;
use super::super::substitutions::{substitute_trait_ref, substitute_trait_type};
use super::object::TypesArgument;
use super::resolve::NESTING;
use super::{TypeValue, TypesBase, TypesObject};

impl TsCodegen<'_, '_> {
    /// The object of the types of the bound `proof` proves: the interface of the impl it selects,
    /// or what the scope holds of the bound or the associated type it is reached from.
    pub(crate) fn proof_types_object(&self, proof: &Proof) -> Option<TypesObject> {
        if proof.recurrence == Recurrence::Enclosing {
            return self.types_object(&proof.trait_ref);
        }
        match &proof.source {
            ProofSource::Local(symbol) => {
                let implementation = self.index.implementation_of(*symbol)?;
                self.impl_types_object(implementation, &proof.type_arguments, &proof.nested)
            }
            ProofSource::EnclosingBound { index, .. } => {
                let bound = self.bounds.borrow().get(*index).cloned()?;
                let object = self.types_object(&bound)?;
                self.navigated(&object, &bound, &proof.trait_ref, NESTING)
            }
            ProofSource::AssociatedTypeBound {
                source,
                associated,
                bound_index,
                ..
            } => {
                let declaration = self.index.user_trait(source.trait_ref.trait_id)?;
                let declared = declaration
                    .associated_types
                    .iter()
                    .find(|declared| declared.id == *associated)?
                    .bounds
                    .get(*bound_index)?;
                let declared = substitute_trait_ref(declared, declaration, &source.trait_ref);
                let object =
                    match self.nested_index(&source.trait_ref, &declared.self_ty, &declared) {
                        Some(index) => self.proof_types_object(source)?.nested(index)?,
                        None => self.types_object(&declared)?,
                    };
                self.navigated(&object, &declared, &proof.trait_ref, NESTING)
            }
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::Platform
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::OpaqueZip => self.types_object(&proof.trait_ref),
        }
    }

    /// The object of the types `implementation` gives at `type_arguments`, whose bounds `nested`
    /// proves: its interface where its trait has nested pairs, and otherwise what it fixes each
    /// projection at.
    pub(crate) fn impl_types_object(
        &self,
        implementation: &Impl,
        type_arguments: &[Type],
        nested: &[Proof],
    ) -> Option<TypesObject> {
        let implemented = implementation.trait_ref.as_ref()?;
        let declaration = self.index.user_trait(implemented.trait_id)?;
        let types = self.trait_types(declaration);
        if !types.nested.is_empty() {
            return Some(TypesObject::Named {
                base: TypesBase::Impl {
                    symbol: implementation.symbol,
                    arguments: self.impl_interface_arguments(
                        implementation,
                        type_arguments,
                        nested,
                    )?,
                },
                path: Vec::new(),
            });
        }
        let instantiated =
            |ty: &Type| instantiate_type(ty, &implementation.generics, type_arguments);
        let projections = types
            .projections
            .iter()
            .map(|projection| {
                let at = substitute_trait_type(projection, declaration, implemented);
                let key = self.projection_key(&at);
                let given = implementation
                    .associated_types
                    .iter()
                    .find(|value| {
                        self.projection_key(&Type::Projection {
                            trait_ref: Box::new(implemented.clone()),
                            associated: value.id.clone(),
                        }) == key
                    })
                    .map(|value| value.ty.clone())
                    .or_else(|| {
                        implementation
                            .fixed
                            .iter()
                            .find(|equality| self.projection_key(&equality.projection) == key)
                            .map(|equality| equality.value.clone())
                    })
                    .unwrap_or(at);
                TypeValue::Type(instantiated(&given))
            })
            .collect();
        Some(TypesObject::Fields {
            projections,
            nested: Vec::new(),
        })
    }

    /// The arguments of the interface of `implementation` at `type_arguments`: its type
    /// arguments, then the object of the types of each of its bounds that has a parameter of its
    /// own (`interface_bounds`), from the proof of it among `nested` where one is there.
    fn impl_interface_arguments(
        &self,
        implementation: &Impl,
        type_arguments: &[Type],
        nested: &[Proof],
    ) -> Option<Vec<TypesArgument>> {
        let mut arguments: Vec<TypesArgument> = type_arguments
            .iter()
            .cloned()
            .map(TypesArgument::Type)
            .collect();
        for bound in self.interface_bounds(&implementation.generics.bounds) {
            let instantiated: TraitRef = bound
                .map_types(|ty| instantiate_type(ty, &implementation.generics, type_arguments));
            let object = nested
                .iter()
                .find(|proof| self.same_trait_ref(&proof.trait_ref, &instantiated))
                .and_then(|proof| self.proof_types_object(proof))
                .or_else(|| self.types_object(&instantiated))?;
            arguments.push(TypesArgument::Object(object));
        }
        Some(arguments)
    }
}
