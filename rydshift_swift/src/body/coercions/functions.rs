//! Function values as `dyn Fn…` objects behind a box or a reference, and behind whatever else
//! holds one (`items/objects/within/`).

use rydshift_ir::coercion::CallableVtable;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Ty, Type};

use crate::body::Lowering;
use crate::items::objects::upcast::function_behind;
use crate::items::objects::within::Unsizing;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// A box of, or a shared reference to, a function value as one of a `dyn Fn…`: the runtime's
    /// `Owning`, which a closure owning a value with glue is already, and a function or a closure
    /// that owns nothing is with nothing to drop. A box's value moves into the new box.
    pub(super) fn function_object(
        &mut self,
        operand: &'ir Expression,
        (trait_id, vtable): (StdTrait, CallableVtable),
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut value = self.value(operand, out)?;
        if !function_behind(ty) {
            let types = (&operand.ty, ty);
            return self.unsized_pointer(value, types, &Unsizing::Function(trait_id), span, out);
        }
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
            // A box of a function is its `Owning` already, which keeps the vtable it is made
            // with.
            (Type::Std(StdType::Box, _), Type::Std(StdType::Box, _))
            | (Type::Std(StdType::Pin, _), Type::Std(StdType::Pin, _)) => {
                return self.callable_vtable(value, (trait_id, vtable), span);
            }
            // So is a `dyn Fn…` a reference reaches, which a shared borrow of it is.
            (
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
            _ => {
                self.module.error(
                    span,
                    "rydshift: a function-object coercion outside a box, a reference or a pin of one",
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

    /// `owning`, an `Owning`, made a trait object of `trait_id` with the vtable of the type
    /// `vtable` names.
    fn callable_vtable(
        &self,
        owning: SwiftExpression,
        (trait_id, vtable): (StdTrait, CallableVtable),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let identity = match vtable {
            CallableVtable::Named(identity) => self.module.type_identity_witness(identity),
            CallableVtable::Handed(site) => self.module.handed_layout_kind(site, span)?,
        };
        Some(
            Runtime::RawPointers
                .value()
                .member("callableObject")
                .call(vec![
                    owning,
                    SwiftExpression::Metatype(identity),
                    SwiftExpression::Literal(Literal::String(format!("{trait_id:?}"))),
                ]),
        )
    }

    /// The `Owning` of a `dyn Fn…` of `held`, a function value of `source` behind what holds it: the
    /// function, which a tracked one is handed its locations by.
    pub(crate) fn placed_function(
        &mut self,
        held: SwiftExpression,
        source: &Type,
        trait_id: StdTrait,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let callable = if self.module.takes_locations(source) {
            // Through a `&mut`, which drops nothing of the function it reaches.
            let borrowed = Type::Reference {
                mutable: true,
                pointee: Ty::new(source.clone()),
            };
            self.trait_object_callable(held, &borrowed, trait_id, span, out)?
        } else {
            held
        };
        Some(if self.module.is_owning(source) {
            callable
        } else {
            crate::runtime::owning::owning_of(callable)
        })
    }
}
