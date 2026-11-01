//! A closure that owns a value with a destructor handed to the standard library by value: the
//! runtime's `Owning`, which the library calls through a closure of what it takes, and which is
//! dropped where Rust drops the closure: as the adapter that holds it drops, or once the method
//! it is handed to returns or panics.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Cloning, Type};

use crate::body::Lowering;
use crate::drops::drop_each;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// `values`, of `arguments`, each that is a closure owning a value with glue held in a
    /// constant of its own, made where Rust makes it, and replaced by a closure that calls it:
    /// the constants, in order. `function` is the iterator's method they are handed to, where
    /// they are handed to one.
    pub(crate) fn owned_closures(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        function: Option<IterFunction>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let mut held = Vec::new();
        for (position, argument) in arguments.iter().enumerate() {
            // An adapter keeps a remade closure as its `Owning`, so its `Clone` can rebuild it.
            if function.is_some_and(keeps_remade)
                && matches!(
                    &argument.ty,
                    Type::Function {
                        cloning: Cloning::Remakes,
                        ..
                    }
                )
            {
                continue;
            }
            if !self.module.is_owning(&argument.ty) {
                continue;
            }
            let Some((earlier, rest)) = values.split_at_mut_checked(position) else {
                self.module.error(
                    span,
                    "rydshift: a closure handed to the library without its value",
                );
                return None;
            };
            let Some(value) = rest.first_mut() else {
                self.module.error(
                    span,
                    "rydshift: a closure handed to the library without its value",
                );
                return None;
            };
            for before in earlier.iter_mut() {
                if !self.settled(before) {
                    *before = self.spill(before.clone(), out);
                }
            }
            let owning = self.spill(value.clone(), out);
            *value = self.owning_called(owning.clone(), &argument.ty, span)?;
            // One that owns nothing with glue, made again by its clone, has nothing to drop.
            if self.module.has_glue(&argument.ty, span)? {
                held.push(owning);
            }
        }
        Some(held)
    }

    /// A closure that calls `owning`, the runtime's `Owning` of a value of `ty`, with what it
    /// takes.
    fn owning_called(
        &mut self,
        owning: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let function = match ty {
            Type::Std(StdType::Box, held) => held.first(),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => Some(ty),
        };
        let Some((params, output)) =
            function.and_then(|function| self.module.callable_signature(function))
        else {
            self.module.error(
                span,
                "rydshift: a closure that owns a value without what it takes",
            );
            return None;
        };
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let handed = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panic_type()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(
                owning.member("call").call(handed).tried(),
            ))],
        })
    }

    /// `made`, of `output`, then the drop of each of `dropped` once it is made, and as it panics.
    pub(crate) fn dropping_after_made(
        &self,
        made: SwiftExpression,
        dropped: Vec<SwiftExpression>,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let drops = dropped
            .into_iter()
            .map(|value| {
                vec![Statement::Expression(
                    value.member("drop").call(Vec::new()).tried(),
                )]
            })
            .collect();
        let closure = |output: SwiftType, body: Vec<Statement>| SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panic_type()),
            output,
            body,
        };
        Some(
            Runtime::Panics
                .value()
                .member("withCleanup")
                .call(vec![
                    closure(self.ty(output, span)?, vec![Statement::Return(Some(made))]),
                    closure(SwiftType::unit(), drop_each(drops)),
                ])
                .tried(),
        )
    }
}

/// Whether `function` makes an iterator that keeps a closure in its remakable `Owning` form.
fn keeps_remade(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::Map
            | IterFunction::Filter
            | IterFunction::FilterMap
            | IterFunction::MapWhile
            | IterFunction::Inspect
            | IterFunction::SkipWhile
            | IterFunction::TakeWhile
            | IterFunction::Scan
            | IterFunction::FlatMap
            | IterFunction::FlatMapFused
            | IterFunction::Successors
            | IterFunction::FromFn
    )
}
