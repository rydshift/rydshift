//! A `&mut` of a vector, a deque or a box whose elements the callee holds otherwise than the
//! caller. A `&mut` of one is the object, so it crosses as a view of the original, each of whose
//! changes is made the original's too, in place, and which crosses back as the original (the
//! runtime's `placed`, `Placing.swift`): what the callee pushes to, clears or assigns an element
//! of is the caller's however long the borrow lives. A vector, a deque or a box an element is
//! crosses as a view of its own; any other element is made the other side's as it is read and
//! made back as it is written, so one that holds an object of the runtime's otherwise, which a
//! made value would copy, crosses in no shape written yet.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// What a view of `ty` is made of: the element of a vector, a deque or a box of anything but a
/// function, which a `&mut` of it is the object of.
pub(super) fn placed_element(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Std(StdType::Vec | StdType::VecDeque, parts) => parts.first(),
        Type::Std(StdType::Box, parts) => parts
            .first()
            .filter(|held| !matches!(held, Type::Function { .. } | Type::TraitObject(_))),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Reference { .. }
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::TraitObject(_)
        | Type::Host(_) => None,
    }
}

/// Whether a value of `ty` made the other side's holds an object of the runtime's of its own,
/// which changes made to it through the view would leave the original's without.
fn holds_object(ty: &Type) -> bool {
    let holds = std::cell::Cell::new(false);
    ty.replaced(&|part| {
        // An option is a value of Swift's, made again around what it holds.
        let value = matches!(part, Type::Std(StdType::Option, _));
        if !value && matches!(part, Type::Adt(..) | Type::Std(..) | Type::TraitObject(_)) {
            holds.set(true);
        }
        None
    });
    holds.get()
}

impl Lowering<'_, '_> {
    /// `value`, the vector, deque or box of `element` a `&mut` is, as a view of it the side
    /// `toward` holds.
    pub(super) fn crossed_placed_object(
        &mut self,
        value: SwiftExpression,
        element: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let there = self.placed_element_crossing(element, instantiation, toward, span)?;
        let back = self.placed_crossing(element, instantiation, toward.back(), span)?;
        Some(value.member("placed").call(vec![there, back]))
    }

    /// The closure that makes an element of a view toward `toward`: a view of its own of a
    /// vector, a deque or a box, and any other element made the other side's.
    fn placed_element_crossing(
        &mut self,
        element: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(inner) = placed_element(element) else {
            if holds_object(element) && self.module.held_otherwise(element, instantiation) {
                return self.module.unsupported(Some(span), CROSSING);
            }
            return self.placed_crossing(element, instantiation, toward, span);
        };
        let (from, to) = self.sides(element, instantiation, toward, span)?;
        let name = self.fresh("element");
        let made = self.crossed_placed_object(
            SwiftExpression::name(&name),
            inner,
            instantiation,
            toward,
            span,
        )?;
        Some(SwiftExpression::Closure {
            params: vec![(name, from)],
            throws: None,
            output: to,
            body: vec![Statement::Return(Some(made))],
        })
    }
}
