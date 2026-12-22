//! The operands of an expression, evaluated in Rust's order. What one that owns a value with a
//! destructor holds is dropped where a later one panics or leaves early, the last made first and
//! ahead of the locals, as Rust drops the temporaries of an expression it leaves. Where a later
//! one may leave early, each such operand is held from there on in an optional, which a jump's
//! drop and a panic's empty, so neither drops it twice.

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::translation::Panics;
use rydshift_ir::types::Type;

use super::Lowering;
use crate::drops::drop_each;
use crate::runtime::thrown::panic_type;
use crate::swift::throws::{
    Counted, expression_throws, expression_throws_counted, may_throw, throws_counted,
};
use crate::swift::{Catch, Expression as SwiftExpression, Statement, Type as SwiftType};

/// How many expressions an operand nests one in another before it is held in a constant of its
/// own: Swift's parser takes no source nested more than 256 deep.
const NESTED: usize = 48;

/// The type an operand's value is spilled as.
enum Spilled<'ir> {
    /// Its Rust type's, or that of what it refers to where it is read for its value.
    Read(&'ir Type),
    /// That of the place a kept reference is handed as.
    Kept(SwiftType),
}

/// Where an operand that owns a value is: the name of the optional it would be held in, until a
/// later operand may leave early, and that optional from then on.
enum Holding {
    Unheld(String),
    Held(String),
}

impl Holding {
    fn name(&self) -> &str {
        match self {
            Holding::Unheld(name) | Holding::Held(name) => name,
        }
    }
}

/// Whether an operand may leave early through a jump that drops those before it.
#[derive(Clone, Copy)]
enum Exit {
    Ends,
    Leaves,
}

/// An operand that owns a value with a destructor: its place among the values, its type, its
/// span, and where it is.
struct OwningOperand<'ir> {
    position: usize,
    ty: &'ir Type,
    span: SpanId,
    holding: Holding,
    declaration: Option<usize>,
    cleanup: bool,
}

impl<'ir> Lowering<'ir, '_> {
    /// The values of `operands`, in Rust's order: one whose evaluation needs statements has
    /// each before it held first, so those statements cannot change them.
    pub(crate) fn operands(
        &mut self,
        operands: impl Iterator<Item = &'ir Expression>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let mut values: Vec<SwiftExpression> = Vec::new();
        // The type of each value, which a value an async body holds across a suspension is
        // saved as.
        let mut types: Vec<(Spilled<'ir>, SpanId)> = Vec::new();
        let mut owned: Vec<OwningOperand<'ir>> = Vec::new();
        for operand in operands {
            let waiting = !owned.is_empty();
            if waiting {
                // A nested expression can panic before this operand's outer lowering knows that
                // it throws. Hold every owning predecessor before lowering it, so nested cleanup
                // names storage already declared outside that expression.
                self.hold_earlier(&mut values, &types, &mut owned, Exit::Leaves, out)?;
                self.open_operands(
                    owned
                        .iter()
                        .map(|earlier| {
                            (
                                earlier.holding.name().to_owned(),
                                earlier.ty.clone(),
                                earlier.span,
                            )
                        })
                        .collect(),
                );
            }
            // An addressed reference read for its value is of the type it refers to.
            let kept = self
                .kept_operands
                .iter()
                .any(|kept| std::ptr::eq(*kept, operand));
            let read: &'ir Type = match &operand.ty {
                Type::Reference {
                    mutable: false,
                    pointee,
                } if !kept
                    && self.module.held_reference(&operand.ty)
                    && self.holds_addressed(operand) =>
                {
                    pointee
                }
                _ => &operand.ty,
            };
            // A kept reference is handed as the `MutRef`, or the `MutSlice`, of its place.
            let spilled = match &operand.ty {
                Type::Reference { pointee, .. } if kept => {
                    Spilled::Kept(self.module.addressed_type(pointee, operand.span)?)
                }
                _ => Spilled::Read(read),
            };
            let mut needed = Vec::new();
            let mut value = match self.value(operand, &mut needed) {
                Some(nested) if nested.nests_past(NESTED) => {
                    Some(self.spill_as(nested, &spilled, operand.span, &mut needed)?)
                }
                value => value,
            };
            let exit = if waiting && self.close_operands(operand.span)? {
                Exit::Leaves
            } else {
                Exit::Ends
            };
            // A later operand that panics, in its statements or its value, drops what the ones
            // before it own as the panic unwinds, as Rust drops the temporaries of an expression
            // it leaves.
            let unwinds =
                waiting && (may_throw(&needed) || value.as_ref().is_some_and(expression_throws));
            let suspends = waiting && self.suspending && super::resume::suspends_in(&needed);
            let holding_exit = if suspends { Exit::Leaves } else { exit };
            // A program that aborts on a panic never unwinds one to the cleanup that empties
            // the holder.
            let counted = match self.module.context.krate.program.panics {
                Panics::Throw => Counted::Every,
                Panics::Abort | Panics::ImmediateAbort => Counted::ButPanics,
            };
            let cleans_up = unwinds
                && (throws_counted(&needed, counted)
                    || value
                        .as_ref()
                        .is_some_and(|value| expression_throws_counted(value, counted)));
            if cleans_up || matches!(holding_exit, Exit::Leaves) {
                for earlier in &mut owned {
                    earlier.cleanup = true;
                }
            }
            if !needed.is_empty() || unwinds || suspends {
                self.hold_earlier(&mut values, &types, &mut owned, holding_exit, out)?;
            }
            if unwinds || suspends {
                value = Some(self.unwinding_owned(value?, operand, needed, &values, &owned, out)?);
            } else {
                out.extend(needed);
            }
            // An operand of a trait object's type is a borrow of one, which the resolver makes
            // the object itself, and owns nothing; nor does a temporary place, which its
            // temporary scope drops.
            if !matches!(operand.ty, Type::TraitObject(_))
                && !matches!(operand.kind, ExpressionKind::Temporary { .. })
                && self.module.has_glue(&operand.ty, operand.span)?
            {
                let holder = self.fresh("operand");
                owned.push(OwningOperand {
                    position: values.len(),
                    ty: &operand.ty,
                    span: operand.span,
                    holding: Holding::Unheld(holder),
                    declaration: None,
                    cleanup: false,
                });
            }
            values.push(value?);
            types.push((spilled, operand.span));
        }
        self.constant_unused_holders(&owned, &mut values, out)?;
        Some(values)
    }

    /// `value`, an operand's, bound to a fresh constant of the type `spilled` says it has.
    fn spill_as(
        &mut self,
        value: SwiftExpression,
        spilled: &Spilled<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match spilled {
            Spilled::Read(ty) => self.spill_typed(value, ty, span, out),
            Spilled::Kept(ty) => {
                let name = self.fresh("value");
                self.held.insert(name.clone());
                out.push(Statement::Let {
                    name: name.clone(),
                    ty: Some(ty.clone()),
                    value: Some(value),
                });
                Some(SwiftExpression::Name(name))
            }
        }
    }

    /// Holds each of `values` before an operand that needs statements, in order: one that owns
    /// a value in its optional where the operand may leave early by `exit`, and leaves it there,
    /// and any other that could change in a constant of its own.
    fn hold_earlier(
        &mut self,
        values: &mut [SwiftExpression],
        types: &[(Spilled<'ir>, SpanId)],
        owned: &mut [OwningOperand<'ir>],
        exit: Exit,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for (position, earlier) in values.iter_mut().enumerate() {
            let entry = owned.iter_mut().find(|entry| entry.position == position);
            if let Some(entry) = entry
                && (matches!(exit, Exit::Leaves) || matches!(entry.holding, Holding::Held(_)))
            {
                if let Holding::Unheld(name) = &entry.holding {
                    let name = name.clone();
                    entry.declaration = Some(out.len());
                    out.push(self.operand_holder(&name, entry.ty, entry.span, earlier.clone())?);
                    *earlier =
                        SwiftExpression::Forced(Box::new(SwiftExpression::Name(name.clone())));
                    entry.holding = Holding::Held(name);
                }
            } else if !self.settled(earlier) {
                // The operand's Rust type avoids Swift's warnings for inferred optional unit.
                *earlier = match types.get(position) {
                    Some((spilled, span)) => self.spill_as(earlier.clone(), spilled, *span, out)?,
                    None => self.spill(earlier.clone(), out),
                };
            }
        }
        Some(())
    }

    /// Makes a holder immutable and unwraps its `Optional` where no later operand can leave or
    /// unwind through it.
    fn constant_unused_holders(
        &mut self,
        owned: &[OwningOperand<'ir>],
        values: &mut [SwiftExpression],
        out: &mut [Statement],
    ) -> Option<()> {
        for operand in owned.iter().filter(|operand| !operand.cleanup) {
            let Some(position) = operand.declaration else {
                continue;
            };
            let Some(Statement::Var { name, ty, value }) = out.get(position) else {
                self.module.error(
                    operand.span,
                    "rydshift: an operand holder declaration was lost while it was lowered",
                );
                return None;
            };
            let unwrapped = match (ty, value) {
                (
                    Some(SwiftType::Named { path, arguments }),
                    Some(SwiftExpression::Call {
                        callee,
                        arguments: call_args,
                    }),
                ) if path.as_slice() == ["Swift", "Optional"]
                    && arguments.len() == 1
                    && call_args.len() == 1
                    && is_optional_some(callee) =>
                {
                    match (arguments.first(), call_args.first()) {
                        (Some(inner_ty), Some(inner_arg)) if inner_arg.label.is_none() => {
                            Some((Some(inner_ty.clone()), Some(inner_arg.value.clone())))
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            let (new_ty, new_value, did_unwrap) = match unwrapped {
                Some((inner_ty, inner_value)) => (inner_ty, inner_value, true),
                None => (ty.clone(), value.clone(), false),
            };
            let constant = Statement::Let {
                name: name.clone(),
                ty: new_ty,
                value: new_value,
            };
            let holder_name = name.clone();
            let Some(statement) = out.get_mut(position) else {
                self.module.error(
                    operand.span,
                    "rydshift: an operand holder declaration was lost while it was lowered",
                );
                return None;
            };
            *statement = constant;
            if did_unwrap
                && let Some(slot) = values.get_mut(operand.position)
                && matches!(slot, SwiftExpression::Forced(inner) if matches!(inner.as_ref(), SwiftExpression::Name(slot_name) if *slot_name == holder_name))
            {
                *slot = SwiftExpression::Name(holder_name);
            }
        }
        Some(())
    }

    /// `value`, `operand`'s, which `needed` computes, held in a variable of its own: `needed` runs
    /// where a panic drops each of `owned`, the operands of `values` before it that own a value.
    fn unwinding_owned(
        &mut self,
        value: SwiftExpression,
        operand: &'ir Expression,
        mut needed: Vec<Statement>,
        values: &[SwiftExpression],
        owned: &[OwningOperand<'ir>],
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let name = self.fresh("value");
        out.push(Statement::Var {
            name: name.clone(),
            ty: Some(self.named_ty(&operand.ty, operand.span)?),
            value: None,
        });
        needed.push(Statement::Assign {
            target: SwiftExpression::Name(name.clone()),
            value,
        });
        let mut dropped = Vec::new();
        for earlier in owned.iter().rev() {
            let statements = match &earlier.holding {
                Holding::Held(holder) => self.operand_drop(holder, earlier.ty, earlier.span)?,
                Holding::Unheld(_) => {
                    let Some(read) = values.get(earlier.position) else {
                        self.module.error(
                            earlier.span,
                            "rydshift: an operand owned before it was held",
                        );
                        return None;
                    };
                    self.module
                        .drop_value(earlier.ty, read.clone(), earlier.span)?
                }
            };
            dropped.push(statements);
        }
        dropped.extend(self.current_held_drops()?);
        let panic = self.fresh("panic");
        out.push(Statement::Do {
            label: None,
            body: needed,
            catch: Some(Catch {
                name: panic.clone(),
                thrown: panic_type(),
                body: self.unwinding_catch(&panic, drop_each(dropped)),
            }),
        });
        Some(SwiftExpression::Name(name))
    }
}

/// Whether `callee` is `.some` or `Swift.Optional.some`, as `operand_holder` builds it.
fn is_optional_some(callee: &SwiftExpression) -> bool {
    match callee {
        SwiftExpression::Implicit(member) => member == "some",
        SwiftExpression::Member(base, member) if member == "some" => matches!(
            base.as_ref(),
            SwiftExpression::TypeName(SwiftType::Named { path, arguments })
                if path.as_slice() == ["Swift", "Optional"] && arguments.is_empty()
        ),
        _ => false,
    }
}
