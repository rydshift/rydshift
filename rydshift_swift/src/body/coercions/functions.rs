//! Function values as `dyn Fn…` objects behind a box, a reference, an `Rc`, a `Weak`, or an `Rc`
//! of a `RefCell`.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Ty, Type};

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// A box of, or a shared reference to, a function value as one of a `dyn Fn…`: the runtime's
    /// `Owning`, which a closure owning a value with glue is already, and a function or a closure
    /// that owns nothing is with nothing to drop. A box's value moves into the new box.
    pub(super) fn function_object(
        &mut self,
        operand: &'ir Expression,
        trait_id: StdTrait,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut value = self.value(operand, out)?;
        let located = self.module.takes_locations(&operand.ty);
        // A `&mut` of a function is its place, which the object reads the function from.
        let place = matches!(
            (&operand.ty, ty),
            (
                Type::Reference { mutable: true, .. },
                Type::Reference { mutable: true, .. }
            )
        );
        if located && !place {
            value = self.trait_object_callable(value, &operand.ty, trait_id, span, out)?;
        }
        let (held, function) = match (&operand.ty, ty) {
            // A box of a function is its `Owning` already, and so is a `dyn Fn…` a reference
            // reaches, which a shared borrow of it is.
            (Type::Std(StdType::Box, _), Type::Std(StdType::Box, _))
            | (Type::Std(StdType::Pin, _), Type::Std(StdType::Pin, _))
            | (
                Type::Function {
                    captures: Captures::Unknown,
                    ..
                },
                Type::Reference { mutable: false, .. },
            ) => return Some(value),
            (
                Type::Reference {
                    mutable: false,
                    pointee,
                },
                Type::Reference { mutable: false, .. },
            ) => (Some(&**pointee), value),
            // A `&mut` of a function is its place, which the reference reads as an `Owning`.
            (
                Type::Reference {
                    mutable: true,
                    pointee,
                },
                Type::Reference {
                    mutable: true,
                    pointee: target,
                },
            ) => {
                if self.module.is_owning(pointee) {
                    if located {
                        return self.trait_object_callable(value, &operand.ty, trait_id, span, out);
                    }
                    return Some(value);
                }
                let held = self.fresh("function");
                let source = self.ty(pointee, span)?;
                let mut body = Vec::new();
                let mut read = SwiftExpression::Name(held.clone());
                if located {
                    read = self.trait_object_callable(read, pointee, trait_id, span, &mut body)?;
                }
                body.push(Statement::Return(Some(crate::runtime::owning::owning_of(
                    read,
                ))));
                return Some(Runtime::MutRef.value().member("unsized").call(vec![
                    value,
                    SwiftExpression::Closure {
                        params: vec![(held, source)],
                        throws: None,
                        output: self.ty(target, span)?,
                        body,
                    },
                ]));
            }
            (
                Type::Std(kind @ (StdType::Rc | StdType::Weak), sources),
                Type::Std(target_kind, targets),
            ) if kind == target_kind
                && let (Some(source), Some(target)) = (sources.first(), targets.first()) =>
            {
                // An `Rc` of a `RefCell` keeps the cell's borrows as well as the allocation's counts.
                if *kind == StdType::Rc
                    && let (
                        Type::Std(StdType::RefCell, cells),
                        Type::Std(StdType::RefCell, objects),
                    ) = (source, target)
                    && let (Some(concrete), Some(object)) = (cells.first(), objects.first())
                {
                    let making = self.function_object_making(concrete, object, trait_id, span)?;
                    let cell = self.fresh("cell");
                    let cell_making = SwiftExpression::Closure {
                        params: vec![(
                            cell.clone(),
                            Runtime::MutRef.ty(vec![self.ty(source, span)?]),
                        )],
                        throws: None,
                        output: self.ty(target, span)?,
                        body: vec![Statement::Return(Some(
                            SwiftExpression::name(&cell)
                                .member("value")
                                .member("unsized")
                                .call(vec![making]),
                        ))],
                    };
                    return Some(value.member("unsized").call(vec![cell_making]));
                }
                let making = self.function_object_making(source, target, trait_id, span)?;
                return Some(value.member("unsized").call(vec![making]));
            }
            _ => {
                self.module.error(
                    span,
                    "rydshift: a function-object coercion reached Swift lowering outside its box, reference, shared pointer or pinned-box representation",
                );
                return None;
            }
        };
        let owning = held.is_some_and(|held| self.module.is_owning(held));
        let object = if owning {
            function
        } else {
            crate::runtime::owning::owning_of(function)
        };
        Some(object)
    }

    /// What makes the `Owning` of a `dyn Fn…` of `target` of a `&mut` of the place a function
    /// value of `source` is in: the function, which a tracked one is handed its locations by.
    fn function_object_making(
        &mut self,
        source: &Type,
        target: &Type,
        trait_id: StdTrait,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let place = self.fresh("place");
        let held = SwiftExpression::Name(place.clone()).member("value");
        let mut body = Vec::new();
        let callable = if self.module.takes_locations(source) {
            // Through the `&mut`, which drops nothing of the function it reaches.
            let borrowed = Type::Reference {
                mutable: true,
                pointee: Ty::new(source.clone()),
            };
            self.trait_object_callable(held, &borrowed, trait_id, span, &mut body)?
        } else {
            held
        };
        let object = if self.module.is_owning(source) {
            callable
        } else {
            crate::runtime::owning::owning_of(callable)
        };
        body.push(Statement::Return(Some(object)));
        Some(SwiftExpression::Closure {
            params: vec![(place, Runtime::MutRef.ty(vec![self.ty(source, span)?]))],
            throws: None,
            output: self.ty(target, span)?,
            body,
        })
    }
}
