//! The place a box of an iterator of the crate's lends to what steps it.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

impl Lowering<'_, '_> {
    /// The `&mut` of what `boxed`, a box of `held` of the type `ty`, holds: the object itself, or
    /// a `MutRef` of its place, made of the box once.
    pub(super) fn boxed_place(
        &self,
        boxed: SwiftExpression,
        ty: &Type,
        held: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if mutable_reference_is_object(held) {
            return Some(boxed.member("value"));
        }
        let held_type = self.module.swift_type(held, Some(span))?;
        let place = mut_ref(
            SwiftExpression::name("box").member("value"),
            held_type.clone(),
            "written".to_owned(),
        );
        Some(
            SwiftExpression::Closure {
                params: vec![("box".to_owned(), self.module.swift_type(ty, Some(span))?)],
                throws: None,
                output: Runtime::MutRef.ty(vec![held_type]),
                body: vec![Statement::Return(Some(place))],
            }
            .call(vec![boxed]),
        )
    }

    /// `value`, a receiver of `ty`, as what a bound's `next`, `next_back` or `size_hint` (`read`)
    /// is handed, and the type of the iterator it steps: a box forwards these to what it holds,
    /// whose place the first two step and the last reads; and `size_hint` takes a shared
    /// borrow, which is the iterator, unless it borrows a `&mut` of one, whose referent it reads.
    /// A borrow of a borrow is stepped as the innermost one is.
    pub(in crate::calls::iterators) fn unboxed_receiver<'ty>(
        &mut self,
        value: SwiftExpression,
        ty: &'ty Type,
        read: bool,
        span: SpanId,
    ) -> Option<(SwiftExpression, &'ty Type)> {
        let (mut held, innermost) = innermost_borrow(value, ty);
        let mut held_type = ty.peel_references();
        let mut boxed = false;
        while let Type::Std(StdType::Box, parts) = held_type
            && let Some(inner) = parts.first()
        {
            held_type = inner;
            held = held.member("value");
            boxed = true;
        }
        if boxed && !read && !mutable_reference_is_object(held_type) {
            held = self.place_reference(held, held_type, span)?;
        }
        if read
            && let Type::Reference {
                mutable: true,
                pointee,
            } = innermost
            && !mutable_reference_is_object(pointee)
        {
            held = held.member("value");
        }
        Some((held, held_type))
    }
}

/// `value`, of `ty`, through every borrow of another borrow: the innermost one, and its type.
pub(super) fn innermost_borrow(
    mut value: SwiftExpression,
    mut ty: &Type,
) -> (SwiftExpression, &Type) {
    while let Type::Reference { mutable, pointee } = ty
        && matches!(**pointee, Type::Reference { .. })
    {
        if *mutable && !mutable_reference_is_object(pointee) {
            value = value.member("value");
        }
        ty = pointee;
    }
    (value, ty)
}
