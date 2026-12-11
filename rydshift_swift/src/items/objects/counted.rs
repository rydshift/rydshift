//! A trait object an `Rc` holds, alone or in a cell or a lock, and one a box holds in a cell or a
//! lock. The coercion changes no count: the runtime's `unsized` makes the object of the place the
//! value is in, and its `Rc` shares the source's counts, as its cell the source cell's borrows
//! and its lock the source lock's state and poison flag. The object drops the value once the last
//! `Rc` of either type, or the box, is dropped, as Rust's vtable does.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::made::{Made, ObjectImpl, Pointer, unpinned};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// What an `Rc` or a box coerced to one of a trait object holds. A `Weak`, and a `Ref` or a
/// `RefMut` of a `RefCell`, is made a view of as an `Rc` is.
pub(super) enum Counted<'ty> {
    /// `Rc<T>` as `Rc<dyn Trait>`.
    Value {
        concrete: &'ty Type,
        object: &'ty TraitObject,
    },
    /// `Rc<RefCell<T>>` as `Rc<RefCell<dyn Trait>>`, or of a `Mutex` or an `RwLock`, or a box of
    /// one of them, as `holder` says.
    Cell {
        holder: CellHolder,
        source: &'ty Type,
        concrete: &'ty Type,
        target: &'ty Type,
        object: &'ty TraitObject,
    },
}

/// What holds a cell or a lock of a trait object.
#[derive(Clone, Copy)]
pub(super) enum CellHolder {
    /// A shared pointer, or a borrow of a `RefCell`, whose own `unsized` makes a view of it.
    Counted,
    Boxed,
}

/// What a `ManuallyDrop` or an `UnsafeCell` holds, which Swift holds as it is: the glue of the
/// type, none for a `ManuallyDrop`, says what drops it.
pub(super) fn undropped(ty: &Type) -> &Type {
    let mut current = ty;
    while let Type::Std(StdType::ManuallyDrop | StdType::UnsafeCell, held) = current
        && let Some(inner) = held.first()
    {
        current = inner;
    }
    current
}

/// What `cell` and `object`, a cell or a lock of one type each, hold, where `object` holds a
/// trait object: each has an `unsized` that makes a view of the same cell or lock.
fn celled<'ty>(cell: &'ty Type, object: &'ty Type) -> Option<(&'ty Type, &'ty TraitObject)> {
    let (Type::Std(cell_type, cells), Type::Std(object_type, objects)) = (cell, object) else {
        return None;
    };
    if cell_type != object_type
        || !matches!(
            cell_type,
            StdType::Cell | StdType::RefCell | StdType::Mutex | StdType::RwLock
        )
    {
        return None;
    }
    let (Some(concrete), Type::TraitObject(object)) =
        (cells.first().map(undropped), undropped(objects.first()?))
    else {
        return None;
    };
    Some((concrete, object))
}

/// What `source`, an `Rc` or a box, holds, where `target` is one of a trait object, or of a cell
/// or a lock of one.
pub(super) fn counted_of<'ty>(source: &'ty Type, target: &'ty Type) -> Option<Counted<'ty>> {
    let (holder, held, targets) =
        if let (Type::Std(pointer, held), Type::Std(target_pointer, targets)) =
            (unpinned(source), unpinned(target))
            && pointer == target_pointer
            && matches!(
                pointer,
                StdType::Rc | StdType::Weak | StdType::Ref | StdType::RefMut
            )
        {
            (CellHolder::Counted, held, targets)
        } else if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, targets)) =
            (unpinned(source), unpinned(target))
        {
            (CellHolder::Boxed, held, targets)
        } else {
            return None;
        };
    let (Some(inner), Some(inner_target)) = (held.first(), targets.first()) else {
        return None;
    };
    if let Some((concrete, object)) = celled(inner, inner_target) {
        return Some(Counted::Cell {
            holder,
            source: inner,
            concrete,
            target: inner_target,
            object,
        });
    }
    if let (CellHolder::Counted, Type::TraitObject(object)) = (holder, undropped(inner_target)) {
        return Some(Counted::Value {
            concrete: undropped(inner),
            object,
        });
    }
    None
}

impl Lowering<'_, '_> {
    /// `source`, an `Rc` of a value whose impl `implementation` is, or an `Rc` or a box of a cell
    /// or a lock of one, as the pointer of a trait object `counted` says. The object drops the
    /// value, of `owned`, where the last `Rc` of it, or the box, does.
    pub(super) fn counted_object(
        &mut self,
        implementation: ObjectImpl<'_>,
        source: SwiftExpression,
        counted: &Counted<'_>,
        owned: Option<&Type>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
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
            layout: implementation.layout,
            glue,
            address: None,
        };
        let made_object = self.made_object(
            implementation.principal,
            implementation.proof,
            &made,
            object,
            span,
            &mut body,
        )?;
        body.push(Statement::Return(Some(made_object)));
        let making = SwiftExpression::Closure {
            params: vec![(place, Runtime::MutRef.ty(vec![self.ty(concrete, span)?]))],
            throws: None,
            output: self.module.trait_object_type(object, Some(span))?,
            body,
        };
        self.counted_view(source, counted, making, span)
    }

    /// The view of `source` that `counted` says, of the trait object `making` makes of the place
    /// of its value: the `Rc`'s, the cell's or the lock's own `unsized`, and a box of a cell or a
    /// lock as a box of the view of the cell or lock it holds.
    pub(super) fn counted_view(
        &mut self,
        source: SwiftExpression,
        counted: &Counted<'_>,
        making: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match counted {
            Counted::Value { .. } => Some(source.member("unsized").call(vec![making])),
            Counted::Cell {
                holder: CellHolder::Boxed,
                ..
            } => {
                let cell = source.member("value").member("unsized").call(vec![making]);
                Some(Runtime::Box.value().call(vec![cell]))
            }
            Counted::Cell {
                holder: CellHolder::Counted,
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
