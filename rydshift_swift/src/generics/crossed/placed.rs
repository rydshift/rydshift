//! A `&mut` of a vector, a deque or a box whose elements the callee holds otherwise than the
//! caller. A `&mut` of one is the object, so it crosses as a view of the original, each of whose
//! changes is made the original's too, in place, and which crosses back as the original (the
//! runtime's `placed`, `Placing.swift`): what the callee pushes to, clears or assigns an element
//! of is the caller's however long the borrow lives. Each object of the runtime's an element holds
//! crosses as a view of its own: a vector, a deque, a box, a map or a set, an object of a trait of
//! the crate's in a box, and each such object in a struct or an enum of the crate's, a tuple, an
//! array, an option or a result, which are made again around them; any other element is made the
//! other side's as it is read and made back as it is written.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Instantiation, Toward, is_placed_object};
use crate::body::Lowering;
use crate::body::expressions::tuple_field;
use crate::items::recast::Crossing;
use crate::runtime::Runtime;
use crate::swift::throws::{expression_throws, may_throw};
use crate::swift::{Expression as SwiftExpression, Statement};

/// What a view of `ty` is made of: the element of a vector, a deque or a box of anything but a
/// function or a trait object, which a `&mut` of it is the object of.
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

/// What no view is made of: a value in a place both sides reach that holds an object of the
/// runtime's inside a standard type made again around what it holds, which a copy would lose the
/// callee's changes of.
const PLACED: &str = "a value of a type that holds a closure, in a place generic code that takes the closure as a function reaches, which holds an object of the runtime's inside a standard type no view is written of";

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
        let there = self.placed_value_crossing(element, instantiation, toward, span)?;
        let back = self.placed_crossing(element, instantiation, toward.back(), span)?;
        Some(value.member("placed").call(vec![there, back]))
    }

    /// The closure that makes a value of `declared` in a place both sides reach the side `toward`
    /// holds: each object of the runtime's in it a view of its own, and any other value made the
    /// other side's.
    fn placed_value_crossing(
        &mut self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !holds_object(declared) || !self.module.held_otherwise(declared, instantiation) {
            return self.placed_crossing(declared, instantiation, toward, span);
        }
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        let name = self.fresh("element");
        let mut body = Vec::new();
        let made = self.placed_value(
            SwiftExpression::name(&name),
            declared,
            instantiation,
            toward,
            span,
            &mut body,
        )?;
        if may_throw(&body) || expression_throws(&made) {
            self.module.error(
                span,
                "rydshift: a crossing of a value a place's view holds that calls what it crosses",
            );
            return None;
        }
        body.push(Statement::Return(Some(made)));
        Some(SwiftExpression::Closure {
            params: vec![(name, from)],
            throws: None,
            output: to,
            body,
        })
    }

    /// `value`, of `declared`, in a place both sides reach, as the side `toward` holds it: each
    /// object of the runtime's in it a view of the other side's, and a value of Swift's that
    /// holds one made again around it.
    pub(super) fn placed_value(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !holds_object(declared) || !self.module.held_otherwise(declared, instantiation) {
            return self.crossed(value, declared, instantiation, toward, span, out);
        }
        match declared {
            Type::Std(StdType::Vec | StdType::VecDeque, parts)
                if let Some(element) = parts.first() =>
            {
                self.crossed_placed_object(value, element, instantiation, toward, span)
            }
            // A box of a callable is the function, which is called or replaced whole.
            Type::Std(StdType::Box, parts)
                if let Some(held) = parts.first()
                    && self.module.callable_signature(held).is_some() =>
            {
                self.crossed(value, declared, instantiation, toward, span, out)
            }
            // A box of a trait object holds the object crossed, which a change of the view's
            // object makes back the original it holds.
            Type::Std(StdType::Box, parts)
                if let Some(held @ Type::TraitObject(_)) = parts.first() =>
            {
                let there = self.placed_crossing(held, instantiation, toward, span)?;
                let back = self.placed_crossing(held, instantiation, toward.back(), span)?;
                Some(value.member("placed").call(vec![there, back]))
            }
            Type::Std(StdType::Box, parts) if let Some(held) = parts.first() => {
                self.crossed_placed_object(value, held, instantiation, toward, span)
            }
            // A map is a view whose values are views of their own, and whose keys, which nothing
            // changes in place, are made each way.
            Type::Std(StdType::HashMap | StdType::BTreeMap, parts)
                if let [key, held, ..] = parts.as_slice() =>
            {
                let mut crossings = Vec::new();
                if self.module.held_otherwise(key, instantiation) {
                    crossings.push(self.placed_crossing(key, instantiation, toward, span)?);
                    crossings.push(self.placed_crossing(
                        key,
                        instantiation,
                        toward.back(),
                        span,
                    )?);
                }
                crossings.push(self.placed_value_crossing(held, instantiation, toward, span)?);
                crossings.push(self.placed_crossing(held, instantiation, toward.back(), span)?);
                Some(value.member("placed").call(crossings))
            }
            Type::Std(StdType::HashSet | StdType::BTreeSet, parts)
                if let Some(element) = parts.first() =>
            {
                let there = self.placed_crossing(element, instantiation, toward, span)?;
                let back = self.placed_crossing(element, instantiation, toward.back(), span)?;
                Some(value.member("placed").call(vec![there, back]))
            }
            Type::Std(StdType::Option, parts) if let Some(held) = parts.first() => {
                let each = self.placed_value_crossing(held, instantiation, toward, span)?;
                Some(value.member("map").call(vec![each]))
            }
            Type::Std(StdType::Result, parts) if let [ok, err] = parts.as_slice() => {
                let oks = self.placed_value_crossing(ok, instantiation, toward, span)?;
                let errs = self.placed_value_crossing(err, instantiation, toward, span)?;
                let mapped = value.member("map").call(vec![oks]);
                Some(mapped.member("mapErr").call(vec![errs]))
            }
            Type::Array { element, .. } => {
                let each = self.placed_value_crossing(element, instantiation, toward, span)?;
                Some(value.member("map").call(vec![each]))
            }
            Type::Tuple(parts) => {
                let tuple = self.settle(value, out);
                let single = parts.len() == 1;
                let mut made = Vec::new();
                for (index, part) in parts.iter().enumerate() {
                    let field = tuple_field(tuple.clone(), index, single);
                    made.push(self.placed_value(field, part, instantiation, toward, span, out)?);
                }
                Some(if single {
                    Runtime::Tuple1.value().call(made)
                } else {
                    SwiftExpression::Tuple(made)
                })
            }
            Type::Adt(..) => self.crossed_struct(
                value,
                declared,
                (instantiation, Crossing::Placed),
                toward,
                span,
                out,
            ),
            // A counted pointer shares the original's counts, and a cell or a lock crosses as a
            // view of the original's value.
            Type::Std(StdType::Rc | StdType::Weak, _) => {
                self.crossed(value, declared, instantiation, toward, span, out)
            }
            Type::Std(..) if is_placed_object(declared) => {
                self.crossed(value, declared, instantiation, toward, span, out)
            }
            Type::Std(..) => self.module.unsupported(Some(span), PLACED),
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
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.crossed(value, declared, instantiation, toward, span, out),
        }
    }
}
