//! What a callable operand is rewritten to: the innermost of its borrows, a borrow the library is
//! lent, and the lines a callable of a type parameter is told it is called from.

use rustc_middle::ty;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Ty as IrTy;
use rydshift_ir::types::{Captures, Type};

use super::super::super::body::FnTrait;
use super::super::called::trait_site;
use super::super::pointers::pointer_function;

/// `argument`, a borrow of a callable or of another borrow of one, as the innermost borrow.
pub(super) fn reach_inner_borrow(argument: &mut Expression) {
    while let Type::Reference { pointee: outer, .. } = &argument.ty
        && let Type::Reference { mutable, pointee } = &**outer
    {
        let (mutable, inner, held) = (*mutable, (**outer).clone(), (**pointee).clone());
        let span = argument.span;
        let dereferenced = |operand: Expression, ty: Type| Expression {
            kind: ExpressionKind::Deref(Box::new(operand)),
            ty,
            span,
        };
        let borrow = std::mem::replace(argument, unit_at(span));
        *argument = Expression {
            kind: ExpressionKind::Borrow {
                mutable,
                place: Box::new(dereferenced(dereferenced(borrow, inner.clone()), held)),
            },
            ty: inner,
            span,
        };
    }
}

/// `argument`, a borrow of a callable the standard library calls, as the library is lent it: a
/// function pointer as the function it holds, and a `&mut` of any other as a shared borrow of it.
/// The library only calls it, and nothing else writes the place while it is borrowed.
pub(super) fn lend_called(argument: &mut Expression, mutability: ty::Mutability) {
    let pointer = matches!(&argument.ty, Type::Reference { pointee, .. }
        if matches!(**pointee, Type::Function { captures: Captures::Pointer, .. }));
    if !pointer && mutability == ty::Mutability::Not {
        return;
    }
    let span = argument.span;
    let borrow = std::mem::replace(argument, unit_at(span));
    let place = if let ExpressionKind::Borrow { place, .. } = borrow.kind {
        place
    } else if let Type::Reference { pointee, .. } = &borrow.ty {
        let held = (**pointee).clone();
        Box::new(Expression {
            kind: ExpressionKind::Deref(Box::new(borrow)),
            ty: held,
            span,
        })
    } else {
        // A borrow of a trait object is the object.
        Box::new(borrow)
    };
    let place = reborrowed_place(place);
    if pointer {
        *argument = pointer_function(Expression {
            ty: place.ty.clone(),
            kind: ExpressionKind::Copy {
                operand: place,
                bound_parts: Vec::new(),
            },
            span,
        });
        return;
    }
    *argument = Expression {
        ty: Type::Reference {
            mutable: false,
            pointee: IrTy::new(place.ty.clone()),
        },
        kind: ExpressionKind::Borrow {
            mutable: false,
            place,
        },
        span,
    };
}

/// `place`, or the place borrowed where it is what a borrow written there is dereferenced to.
fn reborrowed_place(mut place: Box<Expression>) -> Box<Expression> {
    loop {
        let Expression { kind, ty, span } = *place;
        let ExpressionKind::Deref(reference) = kind else {
            return Box::new(Expression { kind, ty, span });
        };
        let ExpressionKind::Borrow { place: inner, .. } = reference.kind else {
            return Box::new(Expression {
                kind: ExpressionKind::Deref(reference),
                ty,
                span,
            });
        };
        place = inner;
    }
}

/// What stands for an operand while it is made another.
pub(in crate::resolve::calls) const fn unit_at(span: SpanId) -> Expression {
    Expression {
        kind: ExpressionKind::Literal(Literal::Unit),
        ty: Type::Unit,
        span,
    }
}

/// `argument`, a callable of a type parameter the library calls from `caller` through `through`,
/// marked with the two lines, which one that tracks its caller is handed.
pub(super) fn located(argument: &mut Expression, caller: CallerLocation, through: FnTrait) {
    let span = argument.span;
    let ty = argument.ty.clone();
    let operand = std::mem::replace(argument, unit_at(span));
    *argument = Expression {
        kind: ExpressionKind::Coerce {
            kind: CoercionKind::Located {
                caller,
                trait_caller: trait_site(through),
            },
            operand: Box::new(operand),
        },
        ty,
        span,
    };
}
