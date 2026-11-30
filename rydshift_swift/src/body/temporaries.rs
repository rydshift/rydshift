//! Temporaries with drop glue, dropped as Rust drops them: when the scope they name ends, in the
//! reverse of the order they were made in, however it ends. Each is held in an optional declared
//! before the scope's code, which is a `do` whose `catch` drops those made so far as a panic
//! unwinds through it; a `return`, a `break` or a `continue` drops those of the scopes it leaves.
//! One a `let` extends to the rest of its block is owned by the scope of the `let` from where it
//! is made, as a local is. The operands of an expression a later one waits for are held the same
//! way while it is lowered, in a frame of their own (`operands.rs`).

mod cleanup;
mod opaque;
mod values;

use rydshift_ir::expression::{Expression, TemporaryScope};
use rydshift_ir::symbol::{LocalId, ScopeId, SpanId};
use rydshift_ir::types::Type;

use super::{Dest, Lowering};
use crate::drops::drop_each;
use crate::runtime::thrown::panic_type;
use crate::swift::throws::may_throw;
use crate::swift::{Catch, Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

use values::optional;
pub(super) use values::some;

/// What a held value is dropped as: a temporary, as the local it is, or an operand a later one
/// waits for, as a value of its type.
#[derive(Clone, Copy)]
enum HeldAs {
    Local(LocalId),
    Operand,
}

/// A value with glue, held in the optional named `name` while it holds its value, with the
/// declarations of the flags of the parts that move out of it.
#[derive(Clone)]
pub(super) struct Held {
    name: String,
    ty: Type,
    span: SpanId,
    held_as: HeldAs,
    flags: Vec<Statement>,
}

/// The temporaries with glue of one scope, and how deep the scopes that own locals were where
/// it opened, and whether a jump left it. A frame of no scope holds no temporaries, and stands
/// where one may, or holds operands.
pub(super) struct TemporaryScopeFrame {
    scope: Option<ScopeId>,
    depth: usize,
    held: Vec<Held>,
    left: bool,
}

impl<'ir> Lowering<'ir, '_> {
    /// Opens the frame of the temporaries that name `scope`.
    pub(super) fn open_temporaries(&mut self, scope: Option<ScopeId>) {
        self.temporaries.push(TemporaryScopeFrame {
            scope,
            depth: self.drops.len(),
            held: Vec::new(),
            left: false,
        });
    }

    /// Opens a frame that holds `operands` while a later operand is lowered: each the optional
    /// an operand is held in, of its type, made at its span.
    pub(super) fn open_operands(&mut self, operands: Vec<(String, Type, SpanId)>) {
        let held = operands
            .into_iter()
            .map(|(name, ty, span)| Held {
                name,
                ty,
                span,
                held_as: HeldAs::Operand,
                flags: Vec::new(),
            })
            .collect();
        self.temporaries.push(TemporaryScopeFrame {
            scope: None,
            depth: self.drops.len(),
            held,
            left: false,
        });
    }

    /// Closes the frame `open_operands` opened, and gives whether a jump left it.
    pub(super) fn close_operands(&mut self, span: SpanId) -> Option<bool> {
        Some(self.close_temporaries(span)?.left)
    }

    /// The optional `name` that holds an operand of `ty`, made at `span`, from `value`, its
    /// value.
    pub(super) fn operand_holder(
        &self,
        name: &str,
        ty: &Type,
        span: SpanId,
        value: SwiftExpression,
    ) -> Option<Statement> {
        let held = self.ty(ty, span)?;
        // Swift infers what it cannot name from the value.
        let value = if held.holds_opaque() {
            SwiftExpression::TypeName(SwiftType::named("Swift", &["Optional"]))
                .member("some")
                .call(vec![value])
        } else {
            some(value)
        };
        Some(Statement::Var {
            name: name.to_owned(),
            ty: Some(optional(held)),
            value: Some(value),
        })
    }

    /// The drop of the operand of `ty` the optional `name` holds, where it still holds it.
    pub(super) fn operand_drop(
        &mut self,
        name: &str,
        ty: &Type,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        self.held_drop(&Held {
            name: name.to_owned(),
            ty: ty.clone(),
            span,
            held_as: HeldAs::Operand,
            flags: Vec::new(),
        })
    }

    /// Closes the innermost frame of temporaries.
    pub(super) fn close_temporaries(&mut self, span: SpanId) -> Option<TemporaryScopeFrame> {
        let frame = self.temporaries.pop();
        if frame.is_none() {
            self.module.error(
                span,
                "rydshift: a scope's temporaries were lost while it was lowered",
            );
        }
        frame
    }

    /// The drops of what the innermost frame holds so far, the last made first.
    pub(super) fn innermost_drops(&mut self) -> Option<Vec<Vec<Statement>>> {
        let held: Vec<Held> = self
            .temporaries
            .last()
            .map(|frame| frame.held.clone())
            .unwrap_or_default();
        self.held_drops(&held)
    }

    /// The drops of what the innermost frame holds so far, where it is the frame of `scope`.
    pub(super) fn drops_of(&mut self, scope: ScopeId) -> Option<Vec<Vec<Statement>>> {
        if self
            .temporaries
            .last()
            .is_some_and(|frame| frame.scope == Some(scope))
        {
            return self.innermost_drops();
        }
        Some(Vec::new())
    }

    /// The drops of what `frame` holds, the last made first.
    pub(super) fn frame_drops(
        &mut self,
        frame: &TemporaryScopeFrame,
    ) -> Option<Vec<Vec<Statement>>> {
        self.held_drops(&frame.held)
    }

    fn held_drops(&mut self, held: &[Held]) -> Option<Vec<Vec<Statement>>> {
        held.iter()
            .rev()
            .map(|temporary| self.held_drop(temporary))
            .collect()
    }

    /// `body`, after the declarations of what `frame` holds, in a `do` whose `catch` runs
    /// `ended`, the drops of what it holds, as a panic unwinds through it.
    pub(super) fn guarded_by(
        &mut self,
        frame: &TemporaryScopeFrame,
        ended: &[Vec<Statement>],
        body: Vec<Statement>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        if frame.held.is_empty() {
            out.extend(body);
            return Some(());
        }
        for held in &frame.held {
            out.push(self.held_declaration(held)?);
            out.extend(held.flags.iter().cloned());
        }
        if !may_throw(&body) {
            out.extend(body);
            return Some(());
        }
        let unwound: Vec<Statement> = ended.iter().flatten().cloned().collect();
        let panic = self.fresh("panic");
        out.push(Statement::Do {
            label: None,
            body,
            catch: Some(Catch {
                name: panic.clone(),
                thrown: panic_type(),
                body: self.unwinding_catch(&panic, unwound),
            }),
        });
        Some(())
    }

    /// What `inner` lowers, whose temporaries that name `scope` are dropped once it is done.
    pub(super) fn within_scope(
        &mut self,
        scope: ScopeId,
        span: SpanId,
        out: &mut Vec<Statement>,
        inner: impl FnOnce(&mut Self, &mut Vec<Statement>) -> Option<()>,
    ) -> Option<()> {
        self.open_temporaries(Some(scope));
        let mut body = Vec::new();
        let flows = inner(self, &mut body);
        let frame = self.close_temporaries(span)?;
        let ended = self.frame_drops(&frame)?;
        self.guarded_by(&frame, &ended, body, out)?;
        if flows.is_some() {
            out.extend(drop_each(ended));
        }
        flows
    }

    /// `value`, whose temporaries that name `scope` are dropped once it is computed.
    pub(super) fn scoped(
        &mut self,
        scope: ScopeId,
        value: &'ir Expression,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        self.within_scope(scope, value.span, out, |lowering, body| {
            lowering.lower_into(value, dest, body)
        })
    }

    /// The temporary of `value` as `local`, which has glue, held until the scope it names ends,
    /// and read as the value it holds.
    pub(super) fn glue_temporary(
        &mut self,
        value: &'ir Expression,
        local: LocalId,
        scope: &TemporaryScope,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // Synthetic temporary locals occur only on `Temporary`, which move analysis unwraps.
        if self
            .body
            .local(local)
            .is_some_and(|declared| !declared.usage.moves.is_empty())
        {
            self.module.error(
                span,
                "rydshift: a synthetic temporary local was recorded as moving whole",
            );
            return None;
        }
        match scope {
            TemporaryScope::Scope(named) => self.scope_temporary(value, local, *named, span, out),
            TemporaryScope::Block => self.extended_temporary(value, local, span, out),
        }
    }

    /// Holds a temporary in its scope with flags for parts moved out of it.
    fn scope_temporary(
        &mut self,
        value: &'ir Expression,
        local: LocalId,
        named: ScopeId,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let position = self.named_scope_position(named, span)?;
        let made = self.value(value, out)?;
        let name = self.declare(local, span);
        self.hold_local_at(position, local, name.clone(), &value.ty, span)?;
        out.push(Statement::Assign {
            target: SwiftExpression::name(&name),
            value: some(made),
        });
        Some(SwiftExpression::Forced(Box::new(SwiftExpression::Name(
            name,
        ))))
    }

    /// Holds a `super let` local in its named temporary scope.
    pub(super) fn hold_scope_local(
        &mut self,
        local: LocalId,
        name: String,
        ty: &Type,
        named: ScopeId,
        span: SpanId,
    ) -> Option<()> {
        let position = self.named_scope_position(named, span)?;
        self.hold_local_at(position, local, name, ty, span)
    }

    fn named_scope_position(&self, named: ScopeId, span: SpanId) -> Option<usize> {
        let position = self
            .temporaries
            .iter()
            .rposition(|frame| frame.scope == Some(named));
        if position.is_none() {
            self.module.error(
                span,
                "rydshift: a temporary's named scope was not open while it was lowered",
            );
        }
        position
    }

    fn hold_local_at(
        &mut self,
        position: usize,
        local: LocalId,
        name: String,
        ty: &Type,
        span: SpanId,
    ) -> Option<()> {
        let mut flags = Vec::new();
        let parts = self.declare_part_flags(local, ty, span, &mut flags)?;
        self.part_flags.extend(parts);
        let Some(frame) = self.temporaries.get_mut(position) else {
            self.module.error(
                span,
                "rydshift: a temporary's scope closed while it was made",
            );
            return None;
        };
        frame.held.push(Held {
            name,
            ty: ty.clone(),
            span,
            held_as: HeldAs::Local(local),
            flags,
        });
        Some(())
    }

    /// A temporary a `let` extends to the rest of its block, which the scope of that `let` owns
    /// from where it is made.
    fn extended_temporary(
        &mut self,
        value: &'ir Expression,
        local: LocalId,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(scope) = self.letting.last().copied() else {
            self.module.error(
                span,
                "rydshift: a block-extended temporary was lowered outside a let initializer",
            );
            return None;
        };
        let made = self.value(value, out)?;
        let name = self.declare(local, span);
        let mut flags = Vec::new();
        let parts = self.declare_part_flags(local, &value.ty, span, &mut flags)?;
        self.part_flags.extend(parts);
        out.push(Statement::Assign {
            target: SwiftExpression::name(&name),
            value: some(made),
        });
        let held = Held {
            name: name.clone(),
            ty: value.ty.clone(),
            span,
            held_as: HeldAs::Local(local),
            flags,
        };
        let declared = self.held_declaration(&held)?;
        let dropped = self.held_drop(&held)?;
        let declarations = std::iter::once(declared)
            .chain(held.flags.iter().cloned())
            .collect();
        self.own_extended(scope, name.clone(), declarations, dropped, span)?;
        Some(SwiftExpression::Forced(Box::new(SwiftExpression::Name(
            name,
        ))))
    }

    /// The optional that holds `held`, which holds nothing until it is made.
    fn held_declaration(&self, held: &Held) -> Option<Statement> {
        Some(Statement::Var {
            name: held.name.clone(),
            ty: Some(optional(self.named_ty(&held.ty, held.span)?)),
            value: Some(SwiftExpression::Literal(Literal::Nil)),
        })
    }

    /// The drop of what `held` still holds, where it holds its value, which it then no longer
    /// does.
    fn held_drop(&mut self, held: &Held) -> Option<Vec<Statement>> {
        let binding = self.fresh("dropped");
        let read = SwiftExpression::name(&binding);
        let dropped = match held.held_as {
            HeldAs::Local(local) => self.local_drop(local, &held.ty, read, held.span)?,
            HeldAs::Operand => self.module.drop_value(&held.ty, read, held.span)?,
        };
        Some(vec![Statement::IfCase {
            case: "some".to_owned(),
            bindings: vec![Some(binding)],
            value: SwiftExpression::name(&held.name),
            then: std::iter::once(Statement::Assign {
                target: SwiftExpression::name(&held.name),
                value: SwiftExpression::Literal(Literal::Nil),
            })
            .chain(dropped)
            .collect(),
        }])
    }

    /// What a jump drops of the temporaries made in the scopes opened since `opened` were, that
    /// opened inside `level` scopes that own locals: the innermost first, each in the reverse of
    /// the order it was made in. Each such frame is noted as left.
    pub(super) fn temporaries_leaving(
        &mut self,
        opened: usize,
        level: usize,
    ) -> Option<Vec<Vec<Statement>>> {
        let mut leaving = Vec::new();
        for frame in self
            .temporaries
            .iter_mut()
            .skip(opened)
            .filter(|frame| frame.depth == level)
            .rev()
        {
            frame.left = true;
            leaving.extend(frame.held.iter().rev().cloned());
        }
        leaving
            .iter()
            .map(|temporary| self.held_drop(temporary))
            .collect()
    }
}

/// `body`, the code of a statement whose temporaries' drops a `do` guards, with each declaration
/// at its top that Swift is told the type of declared before it, and given its value where it
/// was: what follows the statement reads what it declares.
pub(super) fn hoisted(body: Vec<Statement>) -> (Vec<Statement>, Vec<Statement>) {
    let mut declarations = Vec::new();
    let mut statements = Vec::new();
    for statement in body {
        match statement {
            Statement::Let {
                name,
                ty: Some(ty),
                value,
            } => {
                declarations.push(Statement::Let {
                    name: name.clone(),
                    ty: Some(ty),
                    value: None,
                });
                statements.extend(value.map(|value| Statement::Assign {
                    target: SwiftExpression::Name(name),
                    value,
                }));
            }
            Statement::Var {
                name,
                ty: Some(ty),
                value,
            } => {
                declarations.push(Statement::Var {
                    name: name.clone(),
                    ty: Some(ty),
                    value: None,
                });
                statements.extend(value.map(|value| Statement::Assign {
                    target: SwiftExpression::Name(name),
                    value,
                }));
            }
            statement => statements.push(statement),
        }
    }
    (declarations, statements)
}
