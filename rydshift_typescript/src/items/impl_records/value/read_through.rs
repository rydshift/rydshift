//! The callables the standard library hands a method of the program's impl of one of its traits,
//! which it calls with values where the method's callable takes addressed references.

use oxc_ast::ast::TSType;
use rydshift_ir::item::{Function, Impl};
use rydshift_ir::types::Type;

use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// The positions a callable of type `ty`, a parameter of the method `function` of
    /// `implementation`, is called at with the `Ref`s of what the standard library's reads as
    /// values, and the type it is of as both the member and
    /// the method write it. `None` where it takes none.
    pub(super) fn read_through(
        &self,
        ty: &Type,
        implementation: &Impl,
        function: &Function,
    ) -> Option<(Vec<usize>, TSType<'a>)> {
        let callable = match ty {
            Type::Function { .. } => ty.clone(),
            _ => {
                self.callable_bound_type(ty, Some(&implementation.generics), &function.generics)?
            }
        };
        let Type::Function { params, .. } = &callable else {
            return None;
        };
        let valued: Vec<usize> = params
            .iter()
            .enumerate()
            .filter(|(_, param)| self.addressed_reference(param))
            .map(|(position, _)| position)
            .collect();
        // It is the callable the method takes and the member's own, whose drop the member hands on.
        (!valued.is_empty()).then(|| {
            let written = self
                .js
                .ty_intersection(vec![self.compile_type(ty), self.compile_type(&callable)]);
            (valued, written)
        })
    }
}
