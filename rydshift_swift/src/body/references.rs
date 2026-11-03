//! Mutable references: a `&mut` of a place is the runtime's `MutRef`, which reads and writes the
//! place by closures that capture the variable it is in. A shared reference is the value it
//! refers to, and a mutable one of an object of the runtime's that changes in place is the
//! object. A mutable one of a slice is the runtime's `MutSlice`, the place of its elements, and a
//! shared one an `ArraySlice` of them. What a box holds is its `value`, read and written through
//! the box.

use rydshift_ir::body::MoveSite;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, replaceable};

/// The reference `ty` is, mutable or not, with what it refers to.
fn reference(ty: &Type) -> Option<(bool, &Type)> {
    if let Type::Reference { mutable, pointee } = ty {
        Some((*mutable, pointee))
    } else {
        None
    }
}

/// Whether `ty` is a box, the runtime's object that holds its value at `value`.
fn boxed(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Box, _))
}

/// `expression` without a by-value read around it: a place is borrowed where it is.
pub(crate) fn without_copy(expression: &Expression) -> &Expression {
    if let ExpressionKind::Copy { operand, .. } = &expression.kind {
        without_copy(operand)
    } else {
        expression
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// Whether `ty` is a box of a function, which is the function's `Owning` and holds no `value`.
    fn boxed_function(&self, ty: &Type) -> bool {
        matches!(ty, Type::Std(StdType::Box, held)
            if held.first().is_some_and(|held| self.module.callable_signature(held).is_some()))
    }

    /// `&mut place`.
    pub(crate) fn mutable_borrow(
        &mut self,
        place: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let place = without_copy(place);
        // A borrow again of what a mutable reference refers to is the reference.
        if let ExpressionKind::Deref(inner) = &place.kind
            && reference(&inner.ty).is_some_and(|(mutable, _)| mutable)
        {
            if let Some(place) = self.inout_reference(inner, span) {
                return Some(place);
            }
            return self.value(inner, out);
        }
        if changed_in_place(&place.ty) {
            return self.value(place, out);
        }
        // A slice is lent mutably only through what lends it: a reference, an index or a deref.
        if let Type::Slice(_) = place.ty {
            return self
                .module
                .unsupported(Some(span), "a mutable borrow of this slice");
        }
        let target = self.place(place, out)?;
        self.place_reference(target, &place.ty, span)
    }

    /// The `&mut [T]` of what `lent`, a `&mut` of `borrowed`, refers to: the runtime's `MutSlice`
    /// of a vector's elements or of every element of an array, or the slice it is already.
    pub(crate) fn mutable_slice(
        &self,
        lent: SwiftExpression,
        borrowed: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let label = match borrowed {
            Type::Std(StdType::Vec, _) => "vector",
            Type::Array { .. } => "array",
            Type::Slice(_) => return Some(lent),
            Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => {
                return self
                    .module
                    .unsupported(Some(span), "a mutable slice of this type");
            }
        };
        Some(Runtime::MutSlice.value().call_labelled(label, lent))
    }

    /// The `MutRef` of the Swift place `target`, of `ty`: it reads and writes the place.
    pub(crate) fn place_reference(
        &mut self,
        target: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let ty = self.ty(ty, span)?;
        let written = self.fresh("written");
        Some(mut_ref(target, ty, written))
    }

    /// `*inner`, read.
    pub(crate) fn dereference(
        &mut self,
        inner: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match reference(&inner.ty) {
            Some((false, _)) => self.value(inner, out),
            // What a mutable slice refers to is read as a shared borrow of its elements.
            Some((true, Type::Slice(_))) => Some(self.value(inner, out)?.member("shared")),
            Some((true, pointee)) if changed_in_place(pointee) => self.value(inner, out),
            Some((true, _)) => match self.inout_reference(inner, span) {
                Some(place) => Some(place),
                None => Some(self.value(inner, out)?.member("value")),
            },
            None if self.boxed_function(&inner.ty) => self
                .module
                .unsupported(Some(span), "a function moved out of its box"),
            // What a box in a part of a local holds moves out as that part does.
            None if boxed(&inner.ty) => {
                let read = self.value(inner, out)?.member("value");
                self.mark_moved_parts(MoveSite::Evaluated(span), span, out)?;
                Some(read)
            }
            // A borrow of a trait object is the object, which a dereference of it is too.
            None if matches!(inner.ty, Type::TraitObject(_)) => self.value(inner, out),
            None => self.module.unsupported(Some(span), "this dereference"),
        }
    }

    /// The object an assignment to `target` writes the contents of, where `target` is what a
    /// `&mut` of a vector, a string or a box refers to: the reference is the object, which holds
    /// what is assigned in place of what it held. None where `target` is any other place.
    pub(crate) fn written_object(
        &mut self,
        target: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Deref(inner) = &target.kind else {
            return Some(None);
        };
        let Some((true, pointee)) = reference(&inner.ty) else {
            return Some(None);
        };
        if !changed_in_place(pointee) {
            return Some(None);
        }
        if !replaceable(pointee) {
            return self.module.unsupported(
                Some(span),
                "an assignment through this object of the standard library",
            );
        }
        Some(Some(self.value(inner, out)?))
    }

    /// What `inner` refers to through, made once: a place written after it is read, as `+=`
    /// writes, names it twice.
    fn referent(
        &mut self,
        inner: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let reference = self.value(inner, out)?;
        Some(if self.settled(&reference) {
            reference
        } else {
            self.spill(reference, out)
        })
    }

    /// The parameter declared the `inout` place itself that `inner` names, through any copy of it.
    fn inout_reference(&self, inner: &Expression, span: SpanId) -> Option<SwiftExpression> {
        if let ExpressionKind::Copy { operand, .. } = &inner.kind {
            return self.inout_reference(operand, span);
        }
        if let ExpressionKind::Local(local) = inner.kind {
            if let Some(place) = self.inout_alias(local) {
                return Some(place);
            }
            if self.inout_place(local) {
                return self.local(local, span).map(|name| self.local_read(name));
            }
        }
        None
    }

    /// The place `*inner` names, to be written.
    pub(crate) fn dereferenced_place(
        &mut self,
        inner: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match reference(&inner.ty) {
            // A mutable slice is the place of its elements.
            Some((true, Type::Slice(_))) => self.referent(inner, out),
            // A parameter declared the `inout` place is the place, which nothing rebinds.
            Some((true, pointee)) if !changed_in_place(pointee) => {
                match self.inout_reference(inner, span) {
                    Some(place) => Some(place),
                    None => Some(self.referent(inner, out)?.member("value")),
                }
            }
            Some((true, _)) => self.referent(inner, out),
            Some((false, _)) => {
                self.module
                    .error(span, "rydshift: a write through a shared reference");
                None
            }
            None if self.boxed_function(&inner.ty) => self
                .module
                .unsupported(Some(span), "a function moved out of its box"),
            None if boxed(&inner.ty) => Some(self.referent(inner, out)?.member("value")),
            None => self
                .module
                .unsupported(Some(span), "a write through this dereference"),
        }
    }
}

/// The `MutRef` of the Swift place `target`, of `ty`, through closures that read it and write it
/// with `written`.
pub(crate) fn mut_ref(target: SwiftExpression, ty: SwiftType, written: String) -> SwiftExpression {
    SwiftExpression::Call {
        callee: Box::new(Runtime::MutRef.value()),
        arguments: vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: ty.clone(),
                    body: vec![Statement::Return(Some(target.clone()))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(written.clone(), ty)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: vec![Statement::Assign {
                        target,
                        value: SwiftExpression::Name(written),
                    }],
                },
            },
        ],
    }
}
