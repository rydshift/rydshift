//! A family's value where the proof of its bound is of an impl of the crate's: the type the impl
//! gives it, and the interface of that type, at the proof's types.

use oxc_ast::ast::TSType;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::super::TsCodegen;
use super::super::calls::instantiate::instantiate_type;
use super::super::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// What `projection` is where `proof`, of its bound, is of an impl of the crate's: the value the
    /// impl gives its type, at the proof's types and the arguments `projection` gives the type's
    /// own parameters.
    pub(crate) fn proved_value(&self, proof: &Proof, projection: &Type) -> Option<Type> {
        let ProofSource::Local(symbol) = proof.source else {
            return None;
        };
        let Type::Projection { associated, .. } = projection else {
            return None;
        };
        let implementation = self.index.implementation_of(symbol)?;
        let value = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)?;
        let own: Vec<_> = value
            .own_params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| param.id.clone())
            .collect();
        let arguments = self.own_arguments(projection);
        // A type generic over types of its own named with no arguments stands for itself.
        if !own.is_empty() && arguments.is_empty() {
            return None;
        }
        let instantiated =
            instantiate_type(&value.ty, &implementation.generics, &proof.type_arguments);
        Some(instantiated.with_parameters(&|parameter| {
            own.iter()
                .position(|candidate| candidate == parameter)
                .and_then(|position| arguments.get(position))
                .cloned()
        }))
    }

    /// The interface of the value the impl `proof` proves gives `associated`, at the proof's
    /// types, where the proof is of an impl of the crate's.
    pub(crate) fn proved_lambda(
        &self,
        proof: &Proof,
        associated: &AssociatedTypeId,
        path: &[String],
    ) -> Option<TSType<'a>> {
        let ProofSource::Local(symbol) = proof.source else {
            return None;
        };
        let implementation = self.index.implementation_of(symbol)?;
        let value = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)?;
        let name = self.lambda_name(implementation, associated)?;
        // A type of the value, which an impl of a bound of the type gives, or of that in turn,
        // after its name and the name of each type on the way.
        let name = std::iter::once(name)
            .chain(path.iter().cloned())
            .collect::<Vec<_>>()
            .join("_");
        let name = self.lambda_reference(symbol, name);
        let mut arguments: Vec<TSType<'a>> = proof
            .type_arguments
            .iter()
            .map(|ty| self.compile_type(ty))
            .collect();
        for projection in self.lambda_projections(value) {
            let instantiated =
                instantiate_type(&projection, &implementation.generics, &proof.type_arguments);
            let argument = if self.is_family(&projection) {
                let key = self.projection_key(&instantiated);
                self.family_argument(&key, &proof.nested)
                    .unwrap_or_else(|| self.runtime_type(RuntimeType::TypeLambda))
            } else {
                self.compile_type(&instantiated)
            };
            arguments.push(argument);
        }
        Some(self.js.ty_ref(&name, arguments))
    }
}
