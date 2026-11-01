//! `for` loops, by what they iterate: an array or a vector is Swift's own loop over its
//! elements, an integer range a loop over the integers it holds, and an iterator of the crate's
//! a loop over what its impl's `next` gives. One over values with a destructor owns them
//! (`owned.rs`).

mod owned;

use rydshift_ir::call::{CallItem, Proof, ProofSource, StdTraitMethodName, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{LocalId, SpanId, TargetId};
use rydshift_ir::types::Type;

use super::patterns::{Matched, tested};
use super::{Dest, Lowering, Target};
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, yielded};

/// A parameter or a loop's item bound: the name Swift binds it to, what the code it binds it for
/// begins with, and the locals with glue its pattern binds, with their Swift names.
pub(crate) struct BoundParam {
    pub(crate) name: String,
    pub(crate) statements: Vec<Statement>,
    pub(crate) bindings: Vec<(LocalId, String)>,
}

/// How a loop reaches each item of what it iterates.
enum Iterated<'ir> {
    /// Swift's own loop over the elements of an array, or of a vector's.
    Elements(SwiftExpression),
    /// The place of each element of a vector, borrowed mutably.
    Places(SwiftExpression),
    /// The integers from `start` up to `end`.
    Integers(Bounds<'ir>),
    /// What the `next` of the impl `proof` selects gives of the iterator in `place`.
    Next { proof: &'ir Proof, place: Place },
    /// What the `next` of an iterator of the runtime's gives.
    Stepped(SwiftExpression),
}

/// The bounds of an integer range, which the loop evaluates once, in order.
struct Bounds<'ir> {
    start: &'ir Expression,
    end: &'ir Expression,
}

/// Where an iterator of the crate's is, which its `next` changes.
enum Place {
    /// A variable of the loop's, holding the iterator it took.
    Owned(SwiftExpression),
    /// What the iterable borrows mutably.
    Borrowed(SwiftExpression),
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn for_loop(
        &mut self,
        id: TargetId,
        item: &'ir Param,
        iterable: &'ir Expression,
        body: &'ir Expression,
        iterator: Option<&'ir Proof>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let span = iterable.span;
        if self.module.has_glue(&item.ty, item.span)? || self.module.has_glue(&iterable.ty, span)? {
            return self.owned_loop(id, item, iterable, body, iterator, out);
        }
        let iterated = self.iterated(iterable, iterator, out)?;
        let label = self.label();
        self.targets.insert(
            id,
            Target {
                label: label.clone(),
                value: Dest::Discard,
                broken: false,
                depth: self.drop_depth(),
            },
        );
        let item_type = self.ty(&item.ty, item.span)?;
        match iterated {
            Iterated::Elements(sequence) => {
                let (name, mut statements) = self.param_binding(item)?;
                let _ = self.lower_into(body, &Dest::Discard, &mut statements);
                out.push(Statement::ForIn {
                    label: Some(label),
                    name,
                    ty: item_type,
                    sequence,
                    body: statements,
                });
            }
            Iterated::Places(vector) => {
                let index = self.fresh("index");
                let (name, mut statements) = self.param_binding(item)?;
                statements.insert(
                    0,
                    Statement::Let {
                        name: name.clone(),
                        ty: Some(item_type),
                        value: Some(
                            vector
                                .clone()
                                .member("place")
                                .call(vec![SwiftExpression::Name(index.clone())]),
                        ),
                    },
                );
                let _ = self.lower_into(body, &Dest::Discard, &mut statements);
                out.push(Statement::ForIn {
                    label: Some(label),
                    name: index,
                    ty: SwiftType::named("Swift", &["Int"]),
                    sequence: vector.member("elements").member("indices"),
                    body: statements,
                });
            }
            Iterated::Integers(bounds) => self.integer_loop(label, item, bounds, body, out)?,
            Iterated::Stepped(iterator) => {
                let (name, mut statements) = self.param_binding(item)?;
                let _ = self.lower_into(body, &Dest::Discard, &mut statements);
                out.push(Statement::WhileLet {
                    label: Some(label),
                    name,
                    ty: item_type,
                    value: iterator.member("next").call(Vec::new()).tried(),
                    body: statements,
                });
            }
            Iterated::Next { proof, place } => {
                let witness = self.witness(proof, span)?;
                let receiver = match place {
                    Place::Owned(variable) => {
                        self.mutable_variable(variable, &iterable.ty, span)?
                    }
                    Place::Borrowed(reference) => reference,
                };
                let (name, mut statements) = self.param_binding(item)?;
                let _ = self.lower_into(body, &Dest::Discard, &mut statements);
                out.push(Statement::WhileLet {
                    label: Some(label),
                    name,
                    ty: item_type,
                    value: witness.member("next").call(vec![receiver]).tried(),
                    body: statements,
                });
            }
        }
        self.targets.remove(&id);
        Some(())
    }

    /// How the loop reaches the items of `iterable`, whose value is held where it must be.
    fn iterated(
        &mut self,
        iterable: &'ir Expression,
        iterator: Option<&'ir Proof>,
        out: &mut Vec<Statement>,
    ) -> Option<Iterated<'ir>> {
        let span = iterable.span;
        if let Some(proof) = iterator {
            // An iterator is its own `IntoIterator`: the loop takes the iterator itself.
            let taken = into_iterator_argument(iterable).unwrap_or(iterable);
            return self.crate_iterator(proof, taken, out);
        }
        match (&iterable.kind, &iterable.ty) {
            (ExpressionKind::Range { start, end }, Type::Std(StdType::Range, arguments))
                if matches!(arguments.first(), Some(Type::Int(_))) =>
            {
                Some(Iterated::Integers(Bounds { start, end }))
            }
            (_, Type::Array { .. } | Type::Std(StdType::Vec, _)) => {
                let value = self.value(iterable, out)?;
                Some(Iterated::Elements(elements(value, &iterable.ty)))
            }
            (
                _,
                Type::Reference {
                    mutable: false,
                    pointee,
                },
            ) if matches!(
                **pointee,
                Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
            ) =>
            {
                let value = self.value(iterable, out)?;
                Some(Iterated::Elements(elements(value, pointee)))
            }
            (
                _,
                Type::Reference {
                    mutable: true,
                    pointee,
                },
            ) if matches!(&**pointee, Type::Std(StdType::Vec, arguments)
                if arguments.first().is_some_and(changed_in_place)) =>
            {
                // A `&mut` of an object that changes in place is the object.
                let value = self.value(iterable, out)?;
                Some(Iterated::Elements(value.member("elements")))
            }
            (
                _,
                Type::Reference {
                    mutable: true,
                    pointee,
                },
            ) if matches!(**pointee, Type::Std(StdType::Vec, _)) => {
                let value = self.value(iterable, out)?;
                let vector = self.spill(value, out);
                Some(Iterated::Places(vector))
            }
            // An iterator of the runtime's, an option's, a collection's, a channel's receiver's,
            // the places of an array a `&mut` lends, and what an iterator of the crate's gives
            // through an adapter, are stepped by the runtime.
            (_, ty)
                if yielded(ty.peel_references()).is_some()
                    || CollectionKind::of(ty).is_some()
                    || matches!(ty.peel_references(), Type::Std(StdType::Receiver, _))
                    || matches!(ty.peel_references(), Type::Std(StdType::Option, _))
                    || matches!(ty, Type::Reference { mutable: true, pointee }
                        if matches!(**pointee, Type::Array { .. })) =>
            {
                let value = self.value(iterable, out)?;
                let iterator = self.iterator_of(value, ty, &[], span)?;
                Some(Iterated::Stepped(self.spill(iterator, out)))
            }
            _ => self
                .module
                .unsupported(Some(span), "a `for` loop over this iterable"),
        }
    }

    /// The loop over the iterator of the crate's `taken`, which `proof` says how to step.
    fn crate_iterator(
        &mut self,
        proof: &'ir Proof,
        taken: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<Iterated<'ir>> {
        let span = taken.span;
        match (&proof.source, &taken.ty) {
            (ProofSource::Local(_), Type::Adt(..))
            | (ProofSource::EnclosingBound { .. }, Type::Parameter(_))
            // What the `into_iter` of an `IntoIterator` a bound hands in makes is stepped by the
            // impl of `Iterator` its witness names.
            | (ProofSource::AssociatedTypeBound { .. }, Type::Projection { .. }) => {
                let value = self.value(taken, out)?;
                let name = self.fresh("iterator");
                let ty = self.ty(&taken.ty, span)?;
                out.push(Statement::Var {
                    name: name.clone(),
                    ty: Some(ty),
                    value: Some(value),
                });
                Some(Iterated::Next {
                    proof,
                    place: Place::Owned(SwiftExpression::Name(name)),
                })
            }
            // `&mut I` steps the `I` it borrows, by the impl of `I` the proof holds.
            (
                ProofSource::Standard,
                Type::Reference {
                    mutable: true,
                    pointee,
                },
            ) if matches!(**pointee, Type::Adt(..)) => {
                let Some(inner) = proof
                    .nested
                    .first()
                    .filter(|inner| matches!(inner.source, ProofSource::Local(_)))
                else {
                    return self
                        .module
                        .unsupported(Some(span), "a `for` loop over this iterator");
                };
                let reference = self.value(taken, out)?;
                Some(Iterated::Next {
                    proof: inner,
                    place: Place::Borrowed(reference),
                })
            }
            _ => self
                .module
                .unsupported(Some(span), "a `for` loop over this iterator"),
        }
    }

    /// `for item in start..end`: each integer from `start` up to `end`, as the runtime's
    /// `Integer` steps through them.
    fn integer_loop(
        &mut self,
        label: String,
        item: &'ir Param,
        bounds: Bounds<'ir>,
        body: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let item_type = self.ty(&item.ty, item.span)?;
        let start = self.value(bounds.start, out)?;
        let start = self.spill(start, out);
        let end = self.value(bounds.end, out)?;
        let end = self.spill(end, out);
        let next = self.fresh("next");
        let integers = |member: &str, arguments: Vec<SwiftExpression>| {
            SwiftExpression::TypeName(Runtime::Integer.ty(vec![item_type.clone()]))
                .member(member)
                .call(arguments)
        };
        out.push(Statement::Var {
            name: next.clone(),
            ty: Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![item_type.clone()],
            }),
            value: Some(integers("rangeStart", vec![start, end.clone()])),
        });
        let (bound, mut statements) = self.param_binding(item)?;
        // The loop reads its item to step past it, which Swift cannot do of `_`.
        let name = if bound == "_" {
            self.fresh("item")
        } else {
            bound
        };
        statements.insert(
            0,
            assign(
                &next,
                integers("rangeNext", vec![SwiftExpression::Name(name.clone()), end]),
            ),
        );
        let _ = self.lower_into(body, &Dest::Discard, &mut statements);
        out.push(Statement::WhileLet {
            label: Some(label),
            name,
            ty: item_type,
            value: SwiftExpression::Name(next),
            body: statements,
        });
        Some(())
    }

    /// The name a loop or a closure binds `item` to, and what its body begins with: a variable
    /// of it where Rust changes it, and the locals its pattern binds.
    pub(super) fn param_binding(&mut self, item: &'ir Param) -> Option<(String, Vec<Statement>)> {
        let bound = self.bound_param(item)?;
        if !bound.bindings.is_empty() {
            return self.module.unsupported(
                Some(item.span),
                "a pattern of a loop's item or a closure's parameter that binds a value with a destructor",
            );
        }
        Some((bound.name, bound.statements))
    }

    /// `param_binding`, and the locals with glue its pattern binds with their Swift names, which
    /// the code it binds them for owns inside what owns the parameter.
    pub(crate) fn bound_param(&mut self, item: &'ir Param) -> Option<BoundParam> {
        let mut statements = Vec::new();
        let mut owned = Vec::new();
        let bound = self.declare(item.local, item.span);
        if self.variable(item.local) {
            let ty = self.ty(&item.ty, item.span)?;
            let variable = self.redeclare(item.local, &bound);
            statements.push(Statement::Var {
                name: variable,
                ty: Some(ty),
                value: Some(SwiftExpression::Name(bound.clone())),
            });
        }
        if let Some(pattern) = &item.pattern {
            let place = SwiftExpression::Name(self.local(item.local, item.span)?);
            let mut matched = Matched::default();
            self.pattern(pattern, place, &item.ty, item.span, &mut matched)?;
            if matched.refutable() {
                self.module.error(
                    item.span,
                    "rydshift: the pattern of a `for` loop's item may not match",
                );
                return None;
            }
            tested(&mut matched, &[], &mut statements);
            owned = self.bind(matched, item.span, &mut statements)?;
        }
        Some(BoundParam {
            name: bound,
            statements,
            bindings: owned,
        })
    }

    /// A `&mut` of the iterator in `variable`, of `ty`, for its `next`.
    fn mutable_variable(
        &mut self,
        variable: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if changed_in_place(ty) {
            return Some(variable);
        }
        self.place_reference(variable, ty, span)
    }
}

/// The argument of `IntoIterator::into_iter` that `iterable` calls, where it is that call and the
/// argument is the iterator it makes, as an iterator's own `into_iter` makes it.
fn into_iterator_argument(iterable: &Expression) -> Option<&Expression> {
    let ExpressionKind::Call { call, arguments } = &iterable.kind else {
        return None;
    };
    let CallItem::TraitMethod {
        method: TraitMethodId::Std(method),
        ..
    } = &call.item
    else {
        return None;
    };
    if method.trait_id != StdTrait::IntoIterator
        || method.method != StdTraitMethodName::IntoIterator
    {
        return None;
    }
    match arguments.as_slice() {
        [argument] if argument.ty == iterable.ty => Some(argument),
        _ => None,
    }
}

/// The elements of `value`, an array or a vector.
fn elements(value: SwiftExpression, ty: &Type) -> SwiftExpression {
    if let Type::Std(StdType::Vec, _) = ty {
        value.member("elements")
    } else {
        value
    }
}

fn assign(variable: &str, value: SwiftExpression) -> Statement {
    Statement::Assign {
        target: SwiftExpression::Name(variable.to_owned()),
        value,
    }
}
