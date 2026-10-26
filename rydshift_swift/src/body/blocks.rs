//! Blocks and their statements.

use rydshift_ir::body::{Block, Statement as IrStatement};
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::types::Type;

use super::{Dest, Lowering};
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// The statements of `block`, then its value where `dest` says.
    pub(crate) fn block(
        &mut self,
        block: &'ir Block,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for statement in &block.statements {
            self.statement(statement, out)?;
        }
        match &block.tail {
            Some(tail) => self.lower_into(tail, dest, out),
            None => self.deliver(SwiftExpression::Tuple(Vec::new()), &Type::Unit, dest, out),
        }
    }

    fn statement(&mut self, statement: &'ir IrStatement, out: &mut Vec<Statement>) -> Option<()> {
        match statement {
            IrStatement::Expression(expression) => self.lower_into(expression, &Dest::Discard, out),
            IrStatement::Let {
                pattern,
                initializer,
                otherwise,
            } => {
                if otherwise.is_some() {
                    let span = initializer.as_deref().map(|initializer| initializer.span);
                    return self.module.unsupported(span, "`let` with `else`");
                }
                self.binding(pattern, initializer.as_deref(), out)
            }
        }
    }

    /// `let pattern = initializer;`, for a pattern that names its whole value.
    fn binding(
        &mut self,
        pattern: &'ir Pattern,
        initializer: Option<&'ir Expression>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let Pattern::Binding { local, read } = pattern else {
            let span = initializer.map(|initializer| initializer.span);
            return self.module.unsupported(span, "this pattern in a `let`");
        };
        let Some(declared) = self.body.local(*local) else {
            self.module
                .error_unplaced("rydshift: a `let` of a local its body does not declare");
            return None;
        };
        let (span, mutable, ty) = (declared.span, declared.mutable, &declared.ty);
        match read {
            BindingRead::Move | BindingRead::Copy { .. } | BindingRead::Shared => {}
            BindingRead::Mutable => {
                return self
                    .module
                    .unsupported(Some(span), "a binding by mutable reference");
            }
        }
        let value = match initializer {
            Some(initializer) => Some(self.value(initializer, out)?),
            None => None,
        };
        let swift_type = self.ty(ty, span)?;
        let name = self.declare(*local, span);
        // A local declared without a value is a variable: Swift does not follow its one
        // assignment through a loop that breaks after it, as Rust does.
        out.push(if mutable || value.is_none() {
            Statement::Var {
                name,
                ty: Some(swift_type),
                value,
            }
        } else {
            Statement::Let {
                name,
                ty: Some(swift_type),
                value,
            }
        });
        Some(())
    }
}
