//! The arguments of a call of a function that takes some `&mut` `inout`: each such argument is the
//! place the borrow names, which Swift's access to it reaches through the call.

use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::LocalId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::references::without_copy;
use crate::items::inout::passed_directly;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

pub(crate) struct PassedArguments {
    pub(crate) values: Vec<SwiftExpression>,
    pub(crate) deferred: Vec<Deferred>,
}

/// A temporary a call is handed `inout` in place of a place it cannot name there: made just
/// before the call, and written back to the place on every exit from it, in the reverse order.
pub(crate) struct Deferred {
    /// What makes the temporary.
    pub(crate) made: Vec<Statement>,
    /// What writes it back.
    pub(crate) written: Vec<Statement>,
}

/// Whether `expression`, a `&mut` handed `inout`, names a place that reading has no effect on, so
/// it is named where the call is made, after the arguments before it: a local, a field of one, or
/// what a local reference refers to.
fn settled_place(expression: &Expression) -> bool {
    if let ExpressionKind::Scope { value, .. } = &expression.kind {
        return settled_place(value);
    }
    if let ExpressionKind::Borrow {
        mutable: true,
        place,
    } = &expression.kind
    {
        return settled_root(without_copy(place));
    }
    if let Some(place) = object_place(expression) {
        return settled_root(place);
    }
    matches!(expression.kind, ExpressionKind::Local(_))
}

/// The place of the trait object a `&mut dyn` reborrow names, which the IR writes as the object
/// itself: a borrow of a trait object is the object, and so is a dereference of one.
fn object_place(expression: &Expression) -> Option<&Expression> {
    let ExpressionKind::Coerce {
        kind: CoercionKind::Unsize,
        operand,
    } = &expression.kind
    else {
        return None;
    };
    if !matches!(operand.ty, Type::TraitObject(_)) {
        return None;
    }
    let mut place = &**operand;
    while let ExpressionKind::Deref(inner) = &place.kind
        && matches!(inner.ty, Type::TraitObject(_))
    {
        place = inner;
    }
    Some(place)
}

/// Whether the `&mut` `argument` is the object or slice view it refers to.
fn handed_directly(argument: &Expression) -> bool {
    matches!(&argument.ty, Type::Reference { pointee, .. } if passed_directly(pointee))
        || passed_directly(&argument.ty)
}

fn settled_root(place: &Expression) -> bool {
    if let ExpressionKind::Local(_) = place.kind {
        return true;
    }
    if let ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } =
        &place.kind
    {
        return settled_root(base);
    }
    if let ExpressionKind::Deref(inner) = &place.kind {
        return matches!(inner.kind, ExpressionKind::Local(_)) && reaches_place(&inner.ty);
    }
    false
}

/// Whether a dereference of a local of `ty` is a place the local reaches: what a mutable
/// reference refers to, or what a box holds.
fn reaches_place(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Reference { mutable: true, .. } | Type::Std(StdType::Box, _)
    )
}

/// The local at the root of a settled borrowed place. Two accesses rooted here may be dynamically
/// exclusive in Swift even though Rust proved their projected places disjoint.
fn local_root(expression: &Expression) -> Option<LocalId> {
    if let ExpressionKind::Scope { value, .. } = &expression.kind {
        return local_root(value);
    }
    if let Some(place) = object_place(expression) {
        return projected_root(place);
    }
    let ExpressionKind::Borrow {
        mutable: true,
        place,
    } = &expression.kind
    else {
        return None;
    };
    projected_root(without_copy(place))
}

fn projected_root(place: &Expression) -> Option<LocalId> {
    match &place.kind {
        ExpressionKind::Local(local) => Some(*local),
        ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } => {
            projected_root(base)
        }
        ExpressionKind::Deref(inner) if reaches_place(&inner.ty) => {
            if let ExpressionKind::Local(local) = &inner.kind {
                Some(*local)
            } else {
                None
            }
        }
        ExpressionKind::Literal(_)
        | ExpressionKind::Item(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Unary { .. }
        | ExpressionKind::Cast(_)
        | ExpressionKind::Coerce { .. }
        | ExpressionKind::Copy { .. }
        | ExpressionKind::Binary { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(_)
        | ExpressionKind::Try { .. }
        | ExpressionKind::Scope { .. }
        | ExpressionKind::Temporary { .. }
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. }
        | ExpressionKind::For { .. }
        | ExpressionKind::Loop { .. }
        | ExpressionKind::Labelled { .. }
        | ExpressionKind::Break { .. }
        | ExpressionKind::Continue { .. }
        | ExpressionKind::Block(_)
        | ExpressionKind::Assign { .. }
        | ExpressionKind::AssignOp { .. }
        | ExpressionKind::Return(_)
        | ExpressionKind::Borrow { .. }
        | ExpressionKind::Deref(_)
        | ExpressionKind::Tuple(_)
        | ExpressionKind::Array(_)
        | ExpressionKind::Repeat { .. }
        | ExpressionKind::Adt { .. }
        | ExpressionKind::StdAdt { .. }
        | ExpressionKind::Range { .. }
        | ExpressionKind::Index { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::FormatArguments { .. }
        | ExpressionKind::IntegerCrossing { .. } => None,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The values of `arguments` of a call of a function that takes its parameter at each
    /// position `passed` names `inout`: the place a settled one names, and for any other the
    /// place its reference reaches, held where the argument is evaluated, so every argument is
    /// evaluated in Rust's order.
    pub(crate) fn passed_arguments(
        &mut self,
        passed: &[bool],
        generic_slices: &[bool],
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<PassedArguments> {
        let mut roots = std::collections::BTreeSet::new();
        let choices: Vec<(bool, bool)> = arguments
            .iter()
            .zip(passed)
            .map(|(argument, passed)| {
                if !*passed || !settled_place(argument) || handed_directly(argument) {
                    return (false, false);
                }
                let direct = local_root(argument).is_none_or(|root| roots.insert(root));
                (direct, !direct)
            })
            .collect();
        let (named, deferred): (Vec<bool>, Vec<bool>) = choices.into_iter().unzip();
        let evaluated = self.operands(
            arguments
                .iter()
                .zip(&named)
                .filter(|(_, named)| !**named)
                .map(|(argument, _)| argument),
            out,
        )?;
        let mut evaluated = evaluated.into_iter();
        let mut values = Vec::with_capacity(arguments.len());
        let mut writebacks = Vec::new();
        for (position, (argument, (passed, named))) in
            arguments.iter().zip(passed.iter().zip(&named)).enumerate()
        {
            if *named {
                let place = self.named_place(argument, span, out)?;
                values.push(SwiftExpression::InOut(Box::new(place)));
                continue;
            }
            let Some(value) = evaluated.next() else {
                self.module
                    .error(span, "rydshift: a call with fewer values than arguments");
                return None;
            };
            if *passed {
                if handed_directly(argument) {
                    if generic_slices.get(position) == Some(&true)
                        && matches!(&argument.ty, Type::Reference { pointee, .. } if matches!(&**pointee, Type::Slice(_)))
                    {
                        let place = self.fresh("inout_slice");
                        out.push(Statement::Let {
                            name: place.clone(),
                            ty: None,
                            value: Some(value.member("genericPlace")),
                        });
                        values.push(SwiftExpression::InOut(Box::new(
                            SwiftExpression::Name(place).member("value"),
                        )));
                        continue;
                    }
                    // The object or view is the value handed, from a variable `inout` takes: the
                    // function changes it in place and never rebinds it.
                    let held = self.fresh("inout");
                    self.passed_objects.insert(held.clone());
                    out.push(Statement::Var {
                        name: held.clone(),
                        ty: None,
                        value: Some(value),
                    });
                    values.push(SwiftExpression::InOut(Box::new(SwiftExpression::Name(
                        held,
                    ))));
                    continue;
                }
                let held = self.spill(value, out);
                if deferred.get(position) == Some(&true) {
                    let temporary = self.fresh("inout");
                    writebacks.push(Deferred {
                        made: vec![Statement::Var {
                            name: temporary.clone(),
                            ty: None,
                            value: Some(held.clone().member("value")),
                        }],
                        written: vec![Statement::Assign {
                            target: held.member("value"),
                            value: SwiftExpression::name(&temporary),
                        }],
                    });
                    values.push(SwiftExpression::InOut(Box::new(SwiftExpression::Name(
                        temporary,
                    ))));
                } else {
                    values.push(SwiftExpression::InOut(Box::new(held.member("value"))));
                }
            } else {
                values.push(value);
            }
        }
        Some(PassedArguments {
            values,
            deferred: writebacks,
        })
    }

    /// Put a call handed temporaries `inout` in a `do` whose temporaries are written back on
    /// every exit.
    pub(crate) fn finish_passed(
        &mut self,
        deferred: Vec<Deferred>,
        called: SwiftExpression,
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if deferred.is_empty() {
            return Some(called);
        }
        let mut body = Vec::new();
        for temporary in deferred {
            body.extend(temporary.made);
            body.push(Statement::Defer(temporary.written));
        }
        let result = if *output == Type::Unit {
            body.push(Statement::Expression(called));
            SwiftExpression::Tuple(Vec::new())
        } else {
            let result = self.fresh("inout_result");
            out.push(Statement::Var {
                name: result.clone(),
                ty: Some(self.ty(output, span)?),
                value: None,
            });
            body.push(Statement::Assign {
                target: SwiftExpression::Name(result.clone()),
                value: called,
            });
            SwiftExpression::Name(result)
        };
        out.push(Statement::Do {
            label: None,
            body,
            catch: None,
        });
        Some(result)
    }

    /// The Swift place a settled `&mut` argument names.
    fn named_place(
        &mut self,
        argument: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let ExpressionKind::Scope { value, .. } = &argument.kind {
            return self.named_place(value, span, out);
        }
        if let Some(place) = object_place(argument) {
            if let ExpressionKind::Deref(inner) = &place.kind {
                return self.dereferenced_place(inner, span, out);
            }
            return self.place(place, out);
        }
        let ExpressionKind::Borrow { place, .. } = &argument.kind else {
            // A local reference handed on: the place it reaches.
            if let ExpressionKind::Local(local) = argument.kind {
                if let Some(place) = self.inout_alias(local) {
                    return Some(place);
                }
                if self.inout_place(local) {
                    return Some(self.local_read(self.local(local, span)?));
                }
            }
            if matches!(&argument.ty, Type::Reference { mutable: true, pointee }
                if mutable_reference_is_object(pointee))
            {
                return self.value(argument, out);
            }
            return Some(self.value(argument, out)?.member("value"));
        };
        let place = without_copy(place);
        if let ExpressionKind::Deref(inner) = &place.kind {
            return self.dereferenced_place(inner, span, out);
        }
        self.place(place, out)
    }
}
