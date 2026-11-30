//! A closure that takes or gives a value of an opaque type, which nothing can name: a local
//! function, generic over each it takes.

use rydshift_ir::symbol::{LocalId, SpanId};

use crate::body::Lowering;
use crate::swift::{Expression, Function, Param, Statement, Type};

impl Lowering<'_, '_> {
    /// The local function `value`, what `local` is bound to, is, where it is a closure that takes
    /// or gives a value of an opaque type.
    pub(in crate::body) fn opaque_function(
        &mut self,
        local: LocalId,
        value: &Expression,
        span: SpanId,
    ) -> Option<Statement> {
        let Expression::Closure {
            params,
            throws,
            output,
            body,
        } = value
        else {
            return None;
        };
        if !output.holds_opaque() && !params.iter().any(|(_, ty)| ty.holds_opaque()) {
            return None;
        }
        let name = self.declare(local, span);
        // It is called by its name, as no constant of a generic function has a type.
        self.held.insert(name.clone());
        Some(Statement::Local(Function {
            name,
            is_static: false,
            generics: Vec::new(),
            params: params
                .iter()
                .map(|(name, ty)| Param {
                    label: None,
                    name: name.clone(),
                    ty: ty.clone(),
                    inout: false,
                    escaping: matches!(ty, Type::Function { .. }),
                })
                .collect(),
            throws: throws.clone(),
            output: output.clone(),
            requirements: Vec::new(),
            body: Some(body.clone()),
        }))
    }
}
