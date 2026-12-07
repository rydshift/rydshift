//! The type arguments of a call of an impl's record factory that declares the associated types
//! its bounds name.

use oxc_ast::ast::TSType;
use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SymbolId;

use super::super::super::TsCodegen;
use super::super::super::runtime::types::RuntimeType;
use super::super::instantiate::instantiate_type;

impl<'a> TsCodegen<'_, 'a> {
    /// The type arguments of the factory of the impl `symbol` where `bound` proves it: the impl's
    /// own, then each associated type the factory declares, as the impls of its bounds give it.
    /// None where one is a type those proofs do not show, which the call leaves to inference.
    pub(super) fn factory_type_arguments(
        &self,
        symbol: SymbolId,
        bound: &Proof,
    ) -> Option<Vec<TSType<'a>>> {
        let implementation = self.index.implementation_of(symbol)?;
        let associated: Option<Vec<TSType<'a>>> = self
            .factory_projection_keys(implementation)
            .iter()
            .map(|projection| {
                let key = self.projection_key(&instantiate_type(
                    projection,
                    &implementation.generics,
                    &bound.type_arguments,
                ));
                if self.is_family(projection) {
                    return Some(
                        self.family_argument(&key, &bound.nested)
                            .unwrap_or_else(|| self.runtime_type(RuntimeType::TypeLambda)),
                    );
                }
                self.proved_argument(&key, &bound.nested)
                    .map(|value| self.generic_argument_type(&value))
            })
            .collect();
        Some(
            bound
                .type_arguments
                .iter()
                .map(|ty| self.compile_type(ty))
                .chain(associated?)
                .collect(),
        )
    }
}
