//! Blocks and their statements.

use rydshift_ir::body::{Block, Statement as IrStatement};
use rydshift_ir::expression::{Expression, ExpressionKind, TemporaryScope};
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::{LocalId, ScopeId};
use rydshift_ir::types::Type;

use super::temporaries::{hoisted, some};
use super::{Dest, Lowering};
use crate::drops::drop_each;
use crate::swift::throws::may_throw;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// What a statement binds with glue, with the Swift names that hold it, which what follows it
/// owns, and what that begins with: the drops of the temporaries of a `let`, which end with it.
struct Bound {
    locals: Vec<(LocalId, String)>,
    ending: Vec<Statement>,
}

impl Bound {
    fn of(locals: Vec<(LocalId, String)>) -> Bound {
        Bound {
            locals,
            ending: Vec::new(),
        }
    }
}

/// Whether `place` is a place of its own, which a borrow of it may be named as: a borrow of a value
/// made there holds it.
fn borrows_place(place: &Expression) -> bool {
    place.place_step().is_some()
        || matches!(
            place.kind,
            ExpressionKind::Static(_) | ExpressionKind::StaticMut(_)
        )
}

impl<'ir> Lowering<'ir, '_> {
    /// The statements of `block`, then its value where `dest` says.
    pub(crate) fn block(
        &mut self,
        block: &'ir Block,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        self.depth = self.depth.saturating_add(1);
        let lowered = self.statements(&block.statements, block.tail.as_deref(), dest, out);
        self.depth = self.depth.saturating_sub(1);
        lowered
    }

    /// `statements`, then `tail` where `dest` says. What a `let` binds that has drop glue is
    /// owned by what follows it, and what it extends to the rest of the block by its own scope,
    /// from where it is made.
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
        let before = self.extended.len();
        if let IrStatement::Let {
            initializer: Some(initializer),
            ..
        } = first
        {
            return self.own_scope(Vec::new(), initializer.span, out, |lowering, scoped| {
                lowering
                    .letting
                    .push(lowering.drops.len().saturating_sub(1));
                let bound = lowering.statement(first, scoped);
                lowering.letting.pop();
                lowering.after_statement(bound?, before, rest, tail, dest, scoped)
            });
        }
        let bound = self.statement(first, out)?;
        self.after_statement(bound, before, rest, tail, dest, out)
    }

    /// `rest` and `tail`, after a statement that bound `bound`, and that declared the locals of
    /// `self.extended` from `before` on.
    fn after_statement(
        &mut self,
        bound: Bound,
        before: usize,
        rest: &'ir [IrStatement],
        tail: Option<&'ir Expression>,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        // What a `super let` declared in a block of the statement is this block's from the
        // statement on, declared before what the statement binds; one of this block's own is the
        // block around it's.
        let declared: Vec<(usize, (LocalId, String))> = self.extended.drain(before..).collect();
        let (deeper, own): (Vec<_>, Vec<_>) = declared
            .into_iter()
            .partition(|(depth, _)| *depth > self.depth);
        self.extended.extend(own);
        let mut owned: Vec<(LocalId, String)> =
            deeper.into_iter().map(|(_, local)| local).collect();
        owned.extend(bound.locals);
        let Some((local, _)) = owned.first() else {
            out.extend(bound.ending);
            return self.statements(rest, tail, dest, out);
        };
        let Some(declared) = self.body.local(*local) else {
            self.module
                .error_unplaced("rydshift: a statement owns a local its body does not declare");
            return None;
        };
        let span = declared.span;
        let ending = bound.ending;
        self.owning(owned, span, out, |lowering, inner| {
            inner.extend(ending);
            lowering.statements(rest, tail, dest, inner)
        })
    }

    /// `statement`, and the locals with glue a `let` of it binds with their Swift names.
    fn statement(
        &mut self,
        statement: &'ir IrStatement,
        out: &mut Vec<Statement>,
    ) -> Option<Bound> {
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
                reached.map(|()| Bound::of(Vec::new()))
            }
            IrStatement::Let {
                pattern,
                initializer: Some(initializer),
                otherwise,
            } if let ExpressionKind::Scope { scope, value } = &initializer.kind => {
                self.scoped_let(*scope, pattern, value, otherwise.as_ref(), out)
            }
            IrStatement::Let {
                pattern,
                initializer,
                otherwise,
            } => self
                .let_statement(
                    pattern,
                    initializer.as_deref(),
                    otherwise.as_ref(),
                    None,
                    out,
                )
                .map(Bound::of),
        }
    }

    /// `let pattern = value;`, whose temporaries that name `scope` are dropped once it has bound
    /// what it binds: first thing in the scope that owns that.
    fn scoped_let(
        &mut self,
        scope: ScopeId,
        pattern: &'ir Pattern,
        value: &'ir Expression,
        otherwise: Option<&'ir Block>,
        out: &mut Vec<Statement>,
    ) -> Option<Bound> {
        self.open_temporaries(Some(scope));
        let mut body = Vec::new();
        let bound = self.let_statement(pattern, Some(value), otherwise, Some(scope), &mut body);
        let frame = self.close_temporaries(value.span)?;
        let ended = self.frame_drops(&frame)?;
        let unwinds = may_throw(&body) && !ended.is_empty();
        if unwinds
            && let Some(Statement::Let { name, ty, value } | Statement::Var { name, ty, value }) =
                body.last().cloned()
            && let Some(given) = value
            && let Some(ty) = ty.filter(SwiftType::holds_opaque)
        {
            self.opaque_let((name, ty, given), &frame, &ended, body, out)?;
            return Some(Bound {
                locals: bound?,
                ending: drop_each(ended),
            });
        }
        let body = if unwinds {
            let (declarations, body) = hoisted(body);
            out.extend(declarations);
            body
        } else {
            body
        };
        self.guarded_by(&frame, &ended, body, out)?;
        Some(Bound {
            locals: bound?,
            ending: drop_each(ended),
        })
    }

    /// `let pattern = initializer else { otherwise };`, whose temporaries name `scope`, and the
    /// locals with glue it binds.
    fn let_statement(
        &mut self,
        pattern: &'ir Pattern,
        initializer: Option<&'ir Expression>,
        otherwise: Option<&'ir Block>,
        scope: Option<ScopeId>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
        match (pattern, initializer, otherwise) {
            (
                Pattern::Binding {
                    read: BindingRead::Mutable,
                    ..
                },
                Some(initializer),
                None,
            ) => self.destructure(pattern, initializer, None, scope, out),
            (Pattern::Binding { local, read }, _, None) => {
                let bound = self.binding(*local, read, initializer, out)?;
                if let Some(initializer) = initializer {
                    self.keep_referent(*local, initializer, out);
                }
                Some(bound)
            }
            // `()` binds nothing, as `_` does.
            (Pattern::Wildcard, Some(initializer), None) => {
                self.ignored(initializer, out)?;
                Some(Vec::new())
            }
            (Pattern::Tuple(fields), Some(initializer), None) if fields.is_empty() => {
                self.ignored(initializer, out)?;
                Some(Vec::new())
            }
            (_, Some(initializer), _) => {
                self.destructure(pattern, initializer, otherwise, scope, out)
            }
            // `let (first, second);` declares each local it binds, given its value later;
            // `let _: T;`, which a derive writes to check a type, declares none.
            (_, None, None) => {
                let mut owned = Vec::new();
                for (local, read) in bound_locals(pattern) {
                    owned.extend(self.binding(local, read, None, out)?);
                }
                Some(owned)
            }
            (_, None, Some(_)) => {
                self.module
                    .error_unplaced("rydshift: a `let` of a pattern with no value to match");
                None
            }
        }
    }

    /// `let _ = initializer;`: a place is not read, and a temporary is dropped where its scope
    /// ends, as is a value a statement discards.
    fn ignored(&mut self, initializer: &'ir Expression, out: &mut Vec<Statement>) -> Option<()> {
        let held = if let ExpressionKind::Scope { value, .. } = &initializer.kind {
            value
        } else {
            initializer
        };
        if matches!(held.kind, ExpressionKind::Temporary { .. })
            && self.module.has_glue(&initializer.ty, initializer.span)?
        {
            return self.discarded(initializer, out);
        }
        self.lower_into(initializer, &Dest::Discard, out)
    }

    /// An expression evaluated for its effects: a value it gives with drop glue is dropped
    /// where the statement ends, before the temporaries made computing it.
    fn discarded(&mut self, expression: &'ir Expression, out: &mut Vec<Statement>) -> Option<()> {
        if !self.module.has_glue(&expression.ty, expression.span)? {
            return self.lower_into(expression, &Dest::Discard, out);
        }
        if let ExpressionKind::Scope { scope, value } = &expression.kind {
            return self.within_scope(*scope, expression.span, out, |lowering, body| {
                lowering.discarded(value, body)
            });
        }
        // The statement's value is the last temporary its scope holds, dropped once computed.
        let expression = if let ExpressionKind::Temporary { value, .. } = &expression.kind {
            value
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
    /// the local it binds where the value has drop glue, which what follows it owns.
    fn binding(
        &mut self,
        local: LocalId,
        read: &BindingRead,
        initializer: Option<&'ir Expression>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
        let Some(declared) = self.body.local(local) else {
            self.module
                .error_unplaced("rydshift: a `let` of a local its body does not declare");
            return None;
        };
        let (span, ty) = (declared.span, &declared.ty);
        let mutable = self.variable(local);
        match read {
            BindingRead::Move | BindingRead::Copy { .. } | BindingRead::Shared => {}
            BindingRead::Mutable => {
                self.module.error(
                    span,
                    "rydshift: a binding by mutable reference was not lowered as a pattern",
                );
                return None;
            }
        }
        if self.place_only.contains(&local)
            && let Some(initializer) = initializer
            && let ExpressionKind::Borrow {
                mutable: true,
                place,
            } = &initializer.kind
            && borrows_place(place)
        {
            let target = self.place(place, out)?;
            self.declare_inout_alias(local, target);
            return Some(Vec::new());
        }
        let value = match initializer {
            Some(initializer) => Some(self.value(initializer, out)?),
            None => None,
        };
        let owns = self.module.has_glue(ty, span)?;
        // One with glue declared without its value is an optional that holds nothing until it is
        // given one, which a flag of the scope that owns it says it holds.
        if owns && value.is_none() {
            let held = self.named_ty(ty, span)?;
            let name = self.declare(local, span);
            self.unset.insert(name.clone());
            out.push(Statement::Var {
                name: name.clone(),
                ty: Some(SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![held],
                }),
                value: Some(SwiftExpression::Literal(Literal::Nil)),
            });
            return Some(vec![(local, name)]);
        }
        if !owns
            && self.mentioned(local)
            && let Some(value) = &value
            && let Some(function) = self.opaque_function(local, value, span)
        {
            out.push(function);
            return Some(Vec::new());
        }
        // Swift infers an opaque type from the value that gives it, but a value declared before
        // it is made, or a closure made elsewhere whose parameter is of one, gives Swift nothing
        // to infer.
        let swift_type = if value.is_none() || matches!(ty, Type::Function { .. }) {
            self.named_ty(ty, span)?
        } else {
            self.ty(ty, span)?
        };
        // A local nothing names and nothing drops is its value evaluated, which Swift binds to
        // no name.
        if !owns && !self.mentioned(local) {
            let Some(value) = value else {
                return Some(Vec::new());
            };
            // A value of the platform's is released where Rust drops the local.
            if self.module.releases(ty) {
                let name = self.declare(local, span);
                self.released.insert(local);
                out.push(Statement::Let {
                    name: name.clone(),
                    ty: Some(swift_type),
                    value: Some(value),
                });
                return Some(vec![(local, name)]);
            }
            out.push(Statement::Assign {
                target: SwiftExpression::name("_"),
                value,
            });
            return Some(Vec::new());
        }
        let name = self.declare(local, span);
        let owned = match (owns, declared.extended) {
            (false, _) => Vec::new(),
            (true, None) => vec![(local, name.clone())],
            // `super let` is the standard library's alone (`pin!`), whose block ends in what it
            // makes of the local, which cannot panic: the local is the enclosing block's.
            (true, Some(TemporaryScope::Block)) => {
                self.extended.push((self.depth, (local, name.clone())));
                Vec::new()
            }
            (true, Some(TemporaryScope::Scope(scope))) => {
                self.hold_scope_local(local, name.clone(), ty, scope, span)?;
                self.unset.insert(name.clone());
                if let Some(value) = value {
                    out.push(Statement::Assign {
                        target: SwiftExpression::name(&name),
                        value: some(value),
                    });
                }
                return Some(Vec::new());
            }
        };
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

/// Each local `pattern` binds, with how it binds it, in the order the pattern writes them.
fn bound_locals(pattern: &Pattern) -> Vec<(LocalId, &BindingRead)> {
    match pattern {
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {
            Vec::new()
        }
        Pattern::Binding { local, read } => vec![(*local, read)],
        Pattern::BindingAt {
            local,
            read,
            pattern,
        } => std::iter::once((*local, read))
            .chain(bound_locals(pattern))
            .collect(),
        Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
            bound_locals(pattern)
        }
        // Every alternative binds the same locals.
        Pattern::Or { alternatives, .. } => {
            alternatives.first().map(bound_locals).unwrap_or_default()
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            fields
                .iter()
                .flat_map(|(_, field)| bound_locals(field))
                .collect()
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => prefix
            .iter()
            .chain(rest.iter().map(|rest| rest.pattern.as_ref()))
            .chain(suffix)
            .flat_map(bound_locals)
            .collect(),
    }
}
