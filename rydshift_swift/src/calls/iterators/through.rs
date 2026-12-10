//! Closures handed to the library in place of `&mut` references to closures, which call
//! through the reference as Rust's `FnMut` of `&mut F` calls `F`.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::owning::made_of_closure;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// `values`, the arguments of `function`, each a closure that calls through the reference
    /// where its argument is a `&mut` of a closure: the runtime calls what it is handed, as Rust's
    /// `FnMut` of `&mut F` calls `F`. A receiver is what is stepped, no closure the library calls,
    /// though a value of the program's may be both; only what makes an iterator of a closure
    /// takes no receiver.
    pub(crate) fn called_through(
        &mut self,
        function: IterFunction,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for (position, (value, argument)) in values.iter_mut().zip(arguments).enumerate() {
            if position == 0 && !made_of_closure(function) {
                continue;
            }
            let Type::Reference {
                mutable: true,
                pointee,
            } = &argument.ty
            else {
                continue;
            };
            // A closure, or a type parameter generic code takes as a function type.
            let (params, output) = match &**pointee {
                Type::Function { params, output, .. } => (params.clone(), (**output).clone()),
                Type::Parameter(param) => {
                    let erased = self.module.erased.borrow();
                    let Some(erased) = erased.iter().find(|erased| erased.param == *param) else {
                        continue;
                    };
                    (erased.params.clone(), erased.output.clone())
                }
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::TraitObject(_)
                | Type::Host(_) => continue,
            };
            // The reference is made where Rust makes it, before the call.
            let reference = if self.settled(value) {
                value.clone()
            } else {
                self.spill(value.clone(), out)
            };
            let mut taken = Vec::new();
            for param in &params {
                taken.push((self.fresh("argument"), self.ty(param, span)?));
            }
            // One that takes the locations a call hands is handed on those the library hands.
            if self.module.takes_locations(pointee) {
                taken.push((self.fresh("caller"), Runtime::Location.ty(Vec::new())));
                taken.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
            }
            let handed = taken
                .iter()
                .map(|(name, _)| SwiftExpression::Name(name.clone()))
                .collect();
            *value = SwiftExpression::Closure {
                params: taken,
                throws: Some(panics()),
                output: self.ty(&output, span)?,
                body: vec![Statement::Return(Some(
                    if self.module.is_owning(pointee) {
                        reference.member("value").member("call")
                    } else {
                        reference.member("value")
                    }
                    .call(handed)
                    .tried(),
                ))],
            };
        }
        Some(())
    }
}
