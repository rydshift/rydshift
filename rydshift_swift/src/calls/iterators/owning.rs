//! A closure that owns a value with a destructor handed to the standard library by value: the
//! runtime's `Owning`, which the library calls through a closure of what it takes, and which is
//! dropped where Rust drops the closure: as the adapter that holds it drops, once the method
//! it is handed to returns or panics, or, for one called by value, as that call ends.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Cloning, Type};

use crate::body::Lowering;
use crate::drops::drop_each;
use crate::runtime::{Runtime, panics};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// How the library calls a closure it is handed.
#[derive(Clone, Copy)]
pub(crate) enum Called {
    /// By reference, as often as it calls it: what the closure owns is dropped once the library
    /// lets go of it.
    ByReference,
    /// By value, once at most: what its body leaves of what it owns is dropped as that call ends,
    /// and the whole of it as the method returns where it is never called.
    ByValue,
}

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
        called: Called,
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
            *value = self.owning_called(owning.clone(), &argument.ty, called, span)?;
            // One that owns nothing with glue, made again by its clone, has nothing to drop.
            if self.module.has_glue(&argument.ty, span)? {
                held.push(owning);
            }
        }
        Some(held)
    }

    /// A closure that calls `owning`, the runtime's `Owning` of a value of `ty`, with what it
    /// takes, and drops it as the call ends where it is `called` by value.
    fn owning_called(
        &mut self,
        owning: SwiftExpression,
        ty: &Type,
        called: Called,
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
        let output = self.ty(&output, span)?;
        let made = owning.clone().member("call").call(handed).tried();
        let made = match called {
            Called::ByReference => made,
            Called::ByValue => cleaned_up(made, output.clone(), vec![owning]),
        };
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output,
            body: vec![Statement::Return(Some(made))],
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
        Some(cleaned_up(made, self.ty(output, span)?, dropped))
    }

    /// `made`, followed by any owning closures the standard-library call has finished with.
    pub(crate) fn dropping_owned_after_made(
        &self,
        made: SwiftExpression,
        owned: Vec<SwiftExpression>,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if owned.is_empty() {
            Some(made)
        } else {
            self.dropping_after_made(made, owned, output, span)
        }
    }
}

/// `made`, of `output`, then the drop of each of `dropped`, the runtime's `Owning`s, once it is
/// made, and as it panics.
fn cleaned_up(
    made: SwiftExpression,
    output: SwiftType,
    dropped: Vec<SwiftExpression>,
) -> SwiftExpression {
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
        throws: Some(panics()),
        output,
        body,
    };
    Runtime::Panics
        .value()
        .member("withCleanup")
        .call(vec![
            closure(output, vec![Statement::Return(Some(made))]),
            closure(SwiftType::unit(), drop_each(drops)),
        ])
        .tried()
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
