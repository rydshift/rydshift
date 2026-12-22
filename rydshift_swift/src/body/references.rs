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
use crate::types::mutable_reference_is_object;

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
    /// What callable `ty` boxes, where the box is the callable's `Owning` and holds no `value`.
    fn boxed_function<'ty>(&self, ty: &'ty Type) -> Option<&'ty Type> {
        let Type::Std(StdType::Box, held) = ty else {
            return None;
        };
        held.first()
            .filter(|held| self.module.callable_signature(held).is_some())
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
        if mutable_reference_is_object(&place.ty) {
            return self.value(place, out);
        }
        // A boxed slice owns the storage its mutable view writes back to.
        if let Type::Slice(_) = place.ty {
            if let ExpressionKind::Deref(inner) = &place.kind
                && boxed(&inner.ty)
            {
                let owned = self.value(inner, out)?;
                return Some(Runtime::MutSlice.value().call_labelled("boxed", owned));
            }
            // Any other is held by value where Swift names it, as the last field of an unsized
            // struct is, and its elements are lent through that place.
            let target = self.place(place, out)?;
            let reference = self.place_reference(target, &place.ty, span)?;
            return Some(Runtime::MutSlice.value().call_labelled("slice", reference));
        }
        // A shared slice a local keeps as its `MutSlice` is lent as the elements it reads, and a
        // part of them written back narrows the same window.
        if let Type::Reference {
            mutable: false,
            pointee,
        } = &place.ty
            && let Type::Slice(element) = pointee.as_ref()
            && self.holds_addressed(place)
        {
            let target = self.place(place, out)?;
            let kept = Runtime::MutSlice.ty(vec![self.ty(element, span)?]);
            let written = self.fresh("written");
            return Some(
                Runtime::MutSlice
                    .value()
                    .member("reslicing")
                    .call(vec![mut_ref(target, kept, written)]),
            );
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
            Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Slice(_))) => {
                "boxed"
            }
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
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => {
                self.module.error(
                    span,
                    "rydshift: mutable slice lowering received a type other than a vector, array or slice",
                );
                return None;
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

    /// The `MutRef` of a runtime object whose state can be replaced in place. Its setter keeps
    /// the identity Rust borrowed while installing all state from the written object.
    pub(crate) fn object_reference(
        &mut self,
        target: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let ty = self.ty(ty, span)?;
        let written = self.fresh("written");
        Some(object_mut_ref(target, ty, written))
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
            Some((true, pointee)) if mutable_reference_is_object(pointee) => self.value(inner, out),
            Some((true, _)) => match self.inout_reference(inner, span) {
                Some(place) => Some(place),
                None => Some(self.value(inner, out)?.member("value")),
            },
            None if let Some(function) = self.boxed_function(&inner.ty) => {
                let boxed = self.value(inner, out)?;
                Some(if self.module.is_owning(function) {
                    boxed
                } else if crate::types::is_pointer(function) {
                    let boxed = self.spill(boxed, out);
                    crate::runtime::owning::pointer_of_owning(&boxed)
                } else {
                    boxed.member("function")
                })
            }
            // What a box in a part of a local holds moves out as that part does.
            None if boxed(&inner.ty) => {
                let read = self.value(inner, out)?.member("value");
                self.mark_moved_parts(MoveSite::Evaluated(span), span, out)?;
                Some(read)
            }
            // A borrow of a trait object is the object, which a dereference of it is too.
            None if matches!(inner.ty, Type::TraitObject(_)) => self.value(inner, out),
            None => {
                self.module.error(
                    span,
                    "rydshift: built-in dereference lowering received neither a reference, box nor trait object",
                );
                None
            }
        }
    }

    /// The object an assignment to `target` writes the contents of, where `target` is what a
    /// `&mut` of a vector, a string or a box refers to: the reference is the object, which holds
    /// what is assigned in place of what it held. None where `target` is any other place.
    pub(crate) fn written_object(
        &mut self,
        target: &'ir Expression,
        _span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let ExpressionKind::Deref(inner) = &target.kind else {
            return Some(None);
        };
        let Some((true, pointee)) = reference(&inner.ty) else {
            return Some(None);
        };
        if !mutable_reference_is_object(pointee) {
            return Some(None);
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
    pub(super) fn inout_reference(
        &self,
        inner: &Expression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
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
            Some((true, Type::Slice(_))) => match self.inout_reference(inner, span) {
                Some(place) => Some(place),
                None => self.referent(inner, out),
            },
            // A parameter declared the `inout` place is the place, which nothing rebinds.
            Some((true, pointee)) if !mutable_reference_is_object(pointee) => {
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
            None if let Some(function) = self.boxed_function(&inner.ty) => {
                let boxed = self.referent(inner, out)?;
                Some(if self.module.is_owning(function) {
                    boxed
                } else if crate::types::is_pointer(function) {
                    self.owning_pointer_place(boxed, function, span, out)?
                } else {
                    boxed.member("function")
                })
            }
            None if boxed(&inner.ty) => Some(self.referent(inner, out)?.member("value")),
            None => {
                self.module.error(
                    span,
                    "rydshift: built-in dereference assignment received neither a reference nor box",
                );
                None
            }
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

/// The `MutRef` of an object whose complete state is replaced without changing its identity, by
/// another object.
fn object_mut_ref(target: SwiftExpression, ty: SwiftType, written: String) -> SwiftExpression {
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
                    // What changed the object in place writes back the object itself, which it
                    // holds already.
                    body: vec![Statement::If {
                        condition: SwiftExpression::Binary {
                            operator: "!==",
                            lhs: Box::new(SwiftExpression::name(&written)),
                            rhs: Box::new(target.clone()),
                        },
                        then: vec![Statement::Assign {
                            target: SwiftExpression::name("_"),
                            value: target
                                .member("replace")
                                .call_labelled("with", SwiftExpression::name(&written)),
                        }],
                        otherwise: None,
                    }],
                },
            },
        ],
    }
}

impl Lowering<'_, '_> {
    /// The place of the function pointer of `pointer` that `owning`, the `Owning` a box or an
    /// assertion of one is, holds.
    pub(crate) fn owning_pointer_place(
        &mut self,
        owning: SwiftExpression,
        pointer: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let owning = self.spill(owning, out);
        let pointer = self.ty(pointer, span)?;
        Some(crate::runtime::owning::pointer_place_of_owning(
            &owning, pointer,
        ))
    }
}
