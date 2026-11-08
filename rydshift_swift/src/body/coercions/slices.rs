//! An array unsized to a slice behind pointers and cells: an `Rc` or a `Weak` keeps its
//! allocation's counts, a box moves, a borrow reaches the same value, and a `Cell` or a `RefCell`
//! of a slice is one whose elements, and borrows, are those of the cell of the array.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

impl Lowering<'_, '_> {
    /// `value`, of `source`, which holds an array where `target` holds a slice, as `target`.
    pub(super) fn slice_unsized(
        &mut self,
        value: SwiftExpression,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let (Type::Array { .. }, Type::Slice(_)) = (source, target) {
            return Some(SwiftExpression::Whole(Box::new(value)));
        }
        if let (
            Type::Reference {
                mutable,
                pointee: held,
            },
            Type::Reference { pointee: made, .. },
        ) = (source, target)
        {
            // A shared borrow is the value it borrows, and a `&mut` of an object of the runtime's,
            // a cell's, the object; any other `&mut` reads the place made of the one it reaches.
            if !*mutable || mutable_reference_is_object(held) {
                return self.slice_unsized(value, held, made, span);
            }
            let making = self.slice_making(held, made, false, span)?;
            return Some(
                SwiftExpression::TypeName(self.ty(target, span)?)
                    .member("unsized")
                    .call(vec![value, making]),
            );
        }
        let (Type::Std(kind, held), Type::Std(_, made)) = (source, target) else {
            return self.not_unsized(span);
        };
        let (Some(held), Some(made)) = (held.first(), made.first()) else {
            return self.not_unsized(span);
        };
        // A pin is what it pins.
        if matches!(kind, StdType::Pin) {
            return self.slice_unsized(value, held, made, span);
        }
        if matches!(
            kind,
            StdType::RefCell | StdType::Cell | StdType::Mutex | StdType::RwLock
        ) && matches!(held, Type::Array { .. })
        {
            return Some(value.member("sliced").call(Vec::new()));
        }
        if matches!(kind, StdType::Box) {
            let inner = self.slice_unsized(value.member("value"), held, made, span)?;
            return Some(SwiftExpression::TypeName(self.ty(target, span)?).call(vec![inner]));
        }
        if matches!(kind, StdType::Rc | StdType::Weak | StdType::RefCell) {
            let making = self.slice_making(held, made, true, span)?;
            return Some(value.member("unsized").call(vec![making]));
        }
        self.not_unsized(span)
    }

    /// Where an earlier step hands an unsizing to a slice behind what `unsized_to_slice` takes.
    fn not_unsized(&self, span: SpanId) -> Option<SwiftExpression> {
        self.module.error(
            span,
            "rydshift: an array unsized to a slice behind other than a pointer or a cell",
        );
        None
    }

    /// The closure that makes what `made` is of what `held` is: of the `MutRef` of its place where
    /// `placed`, and of the value otherwise.
    fn slice_making(
        &mut self,
        held: &Type,
        made: &Type,
        placed: bool,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let name = self.fresh("place");
        let reached = if placed {
            SwiftExpression::name(&name).member("value")
        } else {
            SwiftExpression::name(&name)
        };
        let inner = self.slice_unsized(reached, held, made, span)?;
        let taken = if placed {
            Runtime::MutRef.ty(vec![self.ty(held, span)?])
        } else {
            self.ty(held, span)?
        };
        Some(SwiftExpression::Closure {
            params: vec![(name, taken)],
            throws: None,
            output: self.ty(made, span)?,
            body: vec![Statement::Return(Some(inner))],
        })
    }
}

/// Whether `source` holds an array where `target` holds a slice, behind pointers and cells only,
/// each the same on both sides.
pub(super) fn unsized_to_slice(source: &Type, target: &Type) -> bool {
    match (source, target) {
        (Type::Array { .. }, Type::Slice(_)) => true,
        (
            Type::Reference {
                mutable: held_mutable,
                pointee: held,
            },
            Type::Reference {
                mutable: made_mutable,
                pointee: made,
            },
        ) => {
            // A `&mut` of an array as one of a slice is a window of it (`mutable_slice`).
            (*held_mutable || !*made_mutable)
                && !(*held_mutable && matches!(**held, Type::Array { .. }))
                && unsized_to_slice(held, made)
        }
        (Type::Std(held_kind, held), Type::Std(made_kind, made))
            if held_kind == made_kind
                && matches!(
                    held_kind,
                    StdType::Rc
                        | StdType::Weak
                        | StdType::RefCell
                        | StdType::Mutex
                        | StdType::RwLock
                        | StdType::Box
                        | StdType::Pin
                ) =>
        {
            matches!((held.first(), made.first()), (Some(held), Some(made)) if unsized_to_slice(held, made))
        }
        // A cell of an array is made one of a slice; a cell of anything else holds no array.
        (Type::Std(StdType::Cell, held), Type::Std(StdType::Cell, made)) => matches!(
            (held.first(), made.first()),
            (Some(Type::Array { .. }), Some(Type::Slice(_)))
        ),
        _ => false,
    }
}
