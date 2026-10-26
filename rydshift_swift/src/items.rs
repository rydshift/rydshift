//! The items of a module as Swift declarations.

use rydshift_ir::item::{Code, Function};

use crate::ModuleCodegen;
use crate::body::{Dest, Lowering};
use crate::runtime::panic_type;
use crate::swift::{Declaration, Expression, Function as SwiftFunction, Param, Statement};

impl<'ir> ModuleCodegen<'ir> {
    /// A function of the module, a static member of its namespace.
    pub(crate) fn function(&self, function: &'ir Function) -> Option<Declaration> {
        let span = self.symbol_span(function.symbol);
        if !function.generics.params.is_empty() || !function.generics.bounds.is_empty() {
            return self.unsupported(span, "a generic function");
        }
        let Code::Body { params, body } = &function.code else {
            return self.unsupported(span, "an island function");
        };
        let Some(name) = self
            .context
            .krate
            .symbols
            .get(function.symbol)
            .map(|symbol| symbol.name.clone())
        else {
            self.error_unplaced("rydshift: a function the symbol table does not name");
            return None;
        };
        let mut lowering = Lowering::new(self, body, function.symbol);
        let mut swift_params = Vec::new();
        let mut statements = Vec::new();
        for param in params {
            if param.pattern.is_some() {
                return self.unsupported(Some(param.span), "a parameter that is a pattern");
            }
            let ty = self.swift_type(&param.ty, Some(param.span))?;
            let bound = lowering.declare(param.local, param.span);
            // A parameter is a constant in Swift: one Rust changes is copied into a variable.
            if body
                .local(param.local)
                .is_some_and(|declared| declared.mutable)
            {
                let variable = lowering.redeclare(param.local, &bound);
                statements.push(Statement::Var {
                    name: variable,
                    ty: Some(ty.clone()),
                    value: Some(Expression::name(&bound)),
                });
            }
            swift_params.push(Param {
                label: None,
                name: bound,
                ty,
                inout: false,
            });
        }
        let output = self.swift_type(&function.output, span)?;
        // What follows the body's value never runs: it returns, or never ends.
        let _ = lowering.lower_into(&body.value, &Dest::Return, &mut statements);
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: Vec::new(),
            params: swift_params,
            throws: Some(panic_type()),
            output,
            body: statements,
        }))
    }
}
