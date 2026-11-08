//! A trait object an `Rc` holds, alone or in a `RefCell`. The coercion changes no count: the
//! runtime's `unsized` makes the object of the place the value is in, and its `Rc` shares the
//! source's counts, as its `RefCell` the source cell's borrows. The object drops the value once
//! the last `Rc` of either type is dropped, as Rust's vtable does.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::made::{Made, Pointer};
use super::standard::Principal;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// What an `Rc` coerced to one of a trait object holds.
pub(super) enum Counted<'ty> {
    /// `Rc<T>` as `Rc<dyn Trait>`.
    Value {
        concrete: &'ty Type,
        object: &'ty TraitObject,
    },
    /// `Rc<RefCell<T>>` as `Rc<RefCell<dyn Trait>>`.
    Cell {
        source: &'ty Type,
        concrete: &'ty Type,
        target: &'ty Type,
        object: &'ty TraitObject,
    },
}

/// What `source`, an `Rc`, holds, where `target` is one of a trait object or of a `RefCell` of
/// one.
pub(super) fn counted_of<'ty>(source: &'ty Type, target: &'ty Type) -> Option<Counted<'ty>> {
    let (Type::Std(StdType::Rc, held), Type::Std(StdType::Rc, targets)) = (source, target) else {
        return None;
    };
    let (Some(inner), Some(inner_target)) = (held.first(), targets.first()) else {
        return None;
    };
    if let (Type::Std(StdType::RefCell, cells), Type::Std(StdType::RefCell, objects)) =
        (inner, inner_target)
        && let (Some(concrete), Some(Type::TraitObject(object))) = (cells.first(), objects.first())
    {
        return Some(Counted::Cell {
            source: inner,
            concrete,
            target: inner_target,
            object,
        });
    }
    if let Type::TraitObject(object) = inner_target {
        return Some(Counted::Value {
            concrete: inner,
            object,
        });
    }
    None
}

impl Lowering<'_, '_> {
    /// `source`, an `Rc` of a value whose impl of `principal` `proof` selects, or of a `RefCell`
    /// of one, as the `Rc` of a trait object `counted` says. The object drops the value, of
    /// `owned`, where the last `Rc` of it does.
    pub(super) fn counted_object(
        &mut self,
        principal: Principal,
        source: SwiftExpression,
        proof: &Proof,
        counted: &Counted<'_>,
        owned: Option<&Type>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !principal.drops() {
            return self
                .module
                .unsupported(Some(span), "an `Rc` of a `dyn Debug`");
        }
        let (concrete, object) = match counted {
            Counted::Value { concrete, object }
            | Counted::Cell {
                concrete, object, ..
            } => (*concrete, *object),
        };
        let place = self.fresh("place");
        let read = SwiftExpression::Name(place.clone()).member("value");
        let held = if mutable_reference_is_object(concrete) {
            read.clone()
        } else {
            SwiftExpression::Name(place.clone())
        };
        let mut body = Vec::new();
        let glue = self.object_glue(owned, read, span)?;
        let glue = self.spill(glue, &mut body);
        let made = Made {
            concrete,
            pointer: Pointer::Mutable,
            held,
            layout: None,
            glue,
        };
        let made_object = self.made_object(principal, proof, &made, &object.associated, span)?;
        body.push(Statement::Return(Some(made_object)));
        let making = SwiftExpression::Closure {
            params: vec![(place, Runtime::MutRef.ty(vec![self.ty(concrete, span)?]))],
            throws: None,
            output: self.module.trait_object_type(object, Some(span))?,
            body,
        };
        match counted {
            Counted::Value { .. } => Some(source.member("unsized").call(vec![making])),
            Counted::Cell {
                source: cell,
                target,
                ..
            } => {
                let held_cell = self.fresh("cell");
                let unsized_cell = SwiftExpression::Name(held_cell.clone())
                    .member("value")
                    .member("unsized")
                    .call(vec![making]);
                let cell_making = SwiftExpression::Closure {
                    params: vec![(held_cell, Runtime::MutRef.ty(vec![self.ty(cell, span)?]))],
                    throws: None,
                    output: self.ty(target, span)?,
                    body: vec![Statement::Return(Some(unsized_cell))],
                };
                Some(source.member("unsized").call(vec![cell_making]))
            }
        }
    }
}
