//! Blocks and their statements.

use rydshift_ir::body::{Block, Statement as IrStatement};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::{LocalId, SpanId};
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
        self.statements(&block.statements, block.tail.as_deref(), dest, out)
    }

    /// `statements`, then `tail` where `dest` says. What a `let` binds that has drop glue is
    /// owned by what follows it.
    fn statements(
        &mut self,
        statements: &'ir [IrStatement],
        tail: Option<&'ir Expression>,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let Some((first, rest)) = statements.split_first() else {
            return match tail {
                Some(tail) => self.lower_into(tail, dest, out),
                None => self.deliver(SwiftExpression::Tuple(Vec::new()), &Type::Unit, dest, out),
            };
        };
        let Some(bound) = self.statement(first, out)? else {
            return self.statements(rest, tail, dest, out);
        };
        let span = bound.1;
        self.owning(vec![bound.0], span, out, |lowering, inner| {
            lowering.statements(rest, tail, dest, inner)
        })
    }

    /// `statement`, and the local a `let` of it binds with its Swift name, which what follows
    /// it owns.
    fn statement(
        &mut self,
        statement: &'ir IrStatement,
        out: &mut Vec<Statement>,
    ) -> Option<Option<((LocalId, String), SpanId)>> {
        match statement {
            // What the statement declares are its temporaries, which end with it as Rust's do. A
            // scope of their own also keeps Swift's type-checking of a long body linear.
            IrStatement::Expression(expression) => {
                let mut body = Vec::new();
                let reached = self.discarded(expression, &mut body);
                if body.iter().any(Statement::declares) {
                    out.push(Statement::Do {
                        label: None,
                        body,
                        catch: None,
                    });
                } else {
                    out.extend(body);
                }
                reached.map(|()| None)
            }
            IrStatement::Let {
                pattern,
                initializer,
                otherwise,
            } => match (pattern, initializer, otherwise) {
                (Pattern::Binding { .. }, _, None) => {
                    self.binding(pattern, initializer.as_deref(), out)
                }
                // `let _ = value;` of what has no glue only evaluates the value.
                (Pattern::Wildcard, Some(initializer), None)
                    if !self.module.has_glue(&initializer.ty, initializer.span)? =>
                {
                    self.lower_into(initializer, &Dest::Discard, out)?;
                    Some(None)
                }
                (_, Some(initializer), _) => {
                    self.destructure(pattern, initializer, otherwise.as_ref(), out)?;
                    Some(None)
                }
                // `let _: T;`, which a derive writes to check a type, does nothing.
                (Pattern::Wildcard, None, None) => Some(None),
                (_, None, _) => {
                    self.module
                        .error_unplaced("rydshift: a `let` of a pattern with no value to match");
                    None
                }
            },
        }
    }

    /// An expression evaluated for its effects: a value it gives with drop glue is dropped
    /// where the statement ends.
    fn discarded(&mut self, expression: &'ir Expression, out: &mut Vec<Statement>) -> Option<()> {
        if !self.module.has_glue(&expression.ty, expression.span)? {
            return self.lower_into(expression, &Dest::Discard, out);
        }
        // A statement's value is a temporary its scope drops when it has been computed, which
        // is all the scope computes.
        let expression = if let ExpressionKind::Scope { value: scoped, .. } = &expression.kind {
            if let ExpressionKind::Temporary { value, .. } = &scoped.kind {
                value
            } else {
                scoped
            }
        } else {
            expression
        };
        let value = self.value(expression, out)?;
        let ty = self.ty(&expression.ty, expression.span)?;
        let name = self.fresh("discarded");
        out.push(Statement::Let {
            name: name.clone(),
            ty: Some(ty),
            value: Some(value),
        });
        let dropped =
            self.module
                .drop_value(&expression.ty, SwiftExpression::Name(name), expression.span)?;
        out.extend(dropped);
        Some(())
    }

    /// `let pattern = initializer;`, for a pattern that is one binding of the whole value, and
    /// the local it binds where the value has drop glue.
    fn binding(
        &mut self,
        pattern: &'ir Pattern,
        initializer: Option<&'ir Expression>,
        out: &mut Vec<Statement>,
    ) -> Option<Option<((LocalId, String), SpanId)>> {
        let Pattern::Binding { local, read } = pattern else {
            self.module
                .error_unplaced("rydshift: a binding `let` of a pattern that is no binding");
            return None;
        };
        let Some(declared) = self.body.local(*local) else {
            self.module
                .error_unplaced("rydshift: a `let` of a local its body does not declare");
            return None;
        };
        let (span, ty) = (declared.span, &declared.ty);
        let mutable = self.variable(*local);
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
        let owns = self.module.has_glue(ty, span)?;
        if owns && value.is_none() {
            return self.module.unsupported(
                Some(span),
                "a local with a destructor declared without its value",
            );
        }
        // A local nothing names and nothing drops is its value evaluated, which Swift binds to
        // no name.
        if !owns && !self.mentioned(*local) {
            if let Some(value) = value {
                out.push(Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value,
                });
            }
            return Some(None);
        }
        let name = self.declare(*local, span);
        let owned = owns.then(|| ((*local, name.clone()), span));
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
        Some(owned)
    }
}
