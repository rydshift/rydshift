//! The type arguments a member of a local impl's record hands the impl's function.

use oxc_ast::ast::TSType;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::{Function, Impl};
use rydshift_ir::types::Type;

use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// The type arguments of the call of `function` the member of `implementation` makes, where
    /// `own_parameters` says the function has type parameters of its own.
    pub(super) fn member_type_arguments(
        &self,
        implementation: &Impl,
        function: &Function,
        own_parameters: bool,
    ) -> Vec<TSType<'a>> {
        // A method with type parameters of its own leaves them all to be inferred, and so
        // does one of an impl whose bounds name associated types, which it declares.
        let inferred = own_parameters
            || !self
                .bound_projections(None, &implementation.generics)
                .is_empty();
        let mut type_arguments: Vec<_> = implementation
            .generics
            .params
            .iter()
            .filter_map(|param| match param.kind {
                GenericParamKind::Type if !inferred => {
                    Some(self.compile_type(&Type::Parameter(param.id.clone())))
                }
                GenericParamKind::Type | GenericParamKind::Const(_) => None,
            })
            .collect();
        // Then a type for each associated type its signature names, which the function
        // declares after its own parameters, as the record names it.
        if !inferred {
            let parameter_types = function.parameter_types();
            type_arguments.extend(
                self.unresolved_projections(
                    Some(&implementation.generics),
                    &function.generics,
                    parameter_types
                        .iter()
                        .map(AsRef::as_ref)
                        .chain(std::iter::once(&function.output)),
                )
                .iter()
                .map(|projection| self.compile_type(projection)),
            );
        }
        type_arguments
    }
}
